//! Emisor UDP: un único socket conectado y un hilo que envía a frecuencia fija.

use std::io::{self, Write};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::input::InputState;
use crate::protocol::InputFrame;

#[derive(Clone, Default)]
pub struct Stats {
    pub packets: Arc<AtomicU64>,
    pub errors: Arc<AtomicU64>,
}

impl Stats {
    #[inline]
    pub fn packets(&self) -> u64 {
        self.packets.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn errors(&self) -> u64 {
        self.errors.load(Ordering::Relaxed)
    }
}

/// Envía el estado actual cada `1/rate` segundos. Al terminar envía un frame
/// neutro para que la 3DS no se quede con botones pulsados.
pub fn spawn(
    socket: UdpSocket,
    state: Arc<InputState>,
    rate: u32,
    invert_gamepad_y: bool,
    print_packets: bool,
    stop: Arc<AtomicBool>,
) -> (Stats, JoinHandle<()>) {
    let stats = Stats::default();
    let period = Duration::from_nanos(1_000_000_000 / rate as u64);
    let mut next = Instant::now();

    let thread_stats = stats.clone();
    let handle = thread::Builder::new()
        .name("ir3ds-sender".into())
        .spawn(move || {
            let mut last_packet: Option<[u8; 20]> = None;
            while !stop.load(Ordering::Relaxed) {
                let packet = state.snapshot(invert_gamepad_y).encode();
                match socket.send(&packet) {
                    Ok(_) => {
                        thread_stats.packets.fetch_add(1, Ordering::Relaxed);
                        if print_packets && last_packet != Some(packet) {
                            let hex: String = packet.iter().map(|b| format!("{b:02X} ")).collect();
                            println!("[UDP] {hex}");
                            let _ = io::stdout().flush();
                        }
                        last_packet = Some(packet);
                    }
                    Err(err) => {
                        thread_stats.errors.fetch_add(1, Ordering::Relaxed);
                        if thread_stats.errors() == 1 {
                            eprintln!("[error] Enviando UDP: {err}");
                        }
                    }
                }

                next += period;
                let now = Instant::now();
                if next > now {
                    thread::sleep(next - now);
                } else {
                    // Si el sistema se retrasó, no acumulamos paquetes atrasados.
                    next = now;
                }
            }

            let _ = socket.send(&InputFrame::idle().encode());
        })
        .expect("No se pudo lanzar el hilo emisor");

    (stats, handle)
}
