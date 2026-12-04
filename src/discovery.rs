//! Comprobación previa y descubrimiento rápido de la 3DS en la red local.
//!
//! Luma no responde a los datagramas de Input Redirection: no hay handshake.
//! Por eso la comprobación usa una sonda UDP: si el sistema devuelve
//! "puerto cerrado" descartamos el destino; si no hay respuesta, lo tratamos
//! como disponible. Como UDP sin respuesta no prueba que el puerto esté
//! abierto, el buscador exige además que ARP identifique el equipo como
//! Nintendo. Así no aparecen móviles, routers ni PCs de la LAN.

use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::protocol::InputFrame;

const PROBE_TIMEOUT: Duration = Duration::from_millis(120);
const MAX_THREADS: usize = 48;

/// Prefijos MAC asignados por IEEE a Nintendo (incluye 3DS, Wii U y Switch).
/// El buscador solo muestra equipos con uno de estos prefijos.
const NINTENDO_OUIS: &[&str] = &[
    "00:09:BF", "00:16:56", "00:17:AB", "00:19:1D", "00:19:FD", "00:1A:E9", "00:1B:7A", "00:1B:EA",
    "00:1C:BE", "00:1D:BC", "00:1E:35", "00:1E:A9", "00:1F:32", "00:1F:C5", "00:21:47", "00:21:BD",
    "00:22:4C", "00:22:AA", "00:22:D7", "00:23:31", "00:23:CC", "00:24:1E", "00:24:44", "00:24:F3",
    "00:25:A0", "00:26:59", "00:27:09", "04:03:D6", "08:F7:8C", "18:2A:7B", "1C:45:86", "20:0B:CF",
    "20:1C:3A", "28:CF:51", "2C:10:C1", "30:89:EC", "34:2F:BD", "34:AF:2C", "38:70:35", "38:C6:CE",
    "3C:A9:AB", "40:44:F7", "40:D2:8A", "40:F4:07", "48:31:77", "48:A5:E7", "48:F1:EB", "4C:30:6A",
    "50:23:6D", "58:2F:40", "58:B0:3E", "58:BD:A3", "5C:0C:E6", "5C:52:1E", "60:1A:C7", "60:6B:FF",
    "64:B5:C6", "70:2C:09", "70:48:F7", "70:F0:88", "74:84:69", "74:F9:CA", "78:20:A5", "78:81:8C",
    "78:A2:A0", "7C:BB:8A", "80:D2:E5", "84:C0:65", "8C:56:C5", "8C:CD:E8", "90:45:28", "94:58:CB",
    "94:8E:6D", "98:41:5C", "98:B6:E9", "98:E2:55", "98:E8:FA", "9C:E6:35", "A4:38:CC", "A4:5C:27",
    "A4:C0:E1", "A4:C1:E8", "AC:FA:E4", "B8:68:70", "B8:78:26", "B8:8A:EC", "B8:AE:6E", "BC:74:4B",
    "BC:89:A6", "BC:9E:BB", "BC:CE:25", "C0:A4:CF", "C8:48:05", "C8:91:43", "CC:5B:31", "CC:9E:00",
    "CC:FB:65", "D0:55:09", "D4:F0:57", "D8:6B:83", "D8:6B:F7", "DC:68:EB", "DC:CD:18", "E0:0C:7F",
    "E0:E7:51", "E0:EF:BF", "E0:F6:B5", "E8:4E:CE", "E8:A0:CD", "E8:DA:20", "EC:C4:0D",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Probe {
    /// No hubo rechazo: el puerto puede estar abierto.
    Open,
    /// El sistema dio "puerto cerrado" / "host inalcanzable".
    Closed,
    /// No se pudo comprobar; no lo usamos para descartar.
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub ip: Ipv4Addr,
    pub mac: Option<String>,
    pub nintendo: bool,
}

#[derive(Clone, Debug)]
pub struct ScanResult {
    pub candidates: Vec<Candidate>,
}

/// IP local usada para calcular la subred `/24` del rastreo. Conectar un UDP
/// no envía nada: solo le pregunta al sistema qué salida usaría.
pub fn local_ipv4() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

fn probe(addr: SocketAddr) -> Probe {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(_) => return Probe::Unknown,
    };
    if socket.set_read_timeout(Some(PROBE_TIMEOUT)).is_err() {
        return Probe::Unknown;
    }
    if socket.connect(addr).is_err() {
        return Probe::Closed;
    }
    // Un paquete neutro no pulsa ningún botón de la 3DS.
    if socket.send(&InputFrame::idle().encode()).is_err() {
        return Probe::Closed;
    }
    let mut buf = [0u8; 64];
    match socket.recv(&mut buf) {
        Ok(_) => Probe::Open,
        Err(err) => match err.kind() {
            ErrorKind::ConnectionRefused
            | ErrorKind::ConnectionReset
            | ErrorKind::HostUnreachable
            | ErrorKind::NetworkUnreachable => Probe::Closed,
            ErrorKind::TimedOut | ErrorKind::WouldBlock => Probe::Open,
            _ => Probe::Unknown,
        },
    }
}

/// Comprueba un destino antes de empezar a enviar paquetes de verdad.
pub fn check_target(host: &str, port: u16) -> Result<(), String> {
    let host = host.trim();
    if host.is_empty() {
        return Err("falta la IP de la 3DS".into());
    }
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|err| format!("{host}: {err}"))?
        .collect();
    let addr = addrs
        .iter()
        .find(|addr| addr.ip().is_ipv4())
        .copied()
        .or_else(|| addrs.first().copied())
        .ok_or_else(|| format!("{host}: no se pudo resolver la IP"))?;

    match probe(addr) {
        Probe::Closed => return Err(format!("{addr}: el puerto está cerrado o no responde")),
        Probe::Open | Probe::Unknown => {}
    }

    // Si está en nuestra subred, pedimos a ARP que confirme que el equipo está
    // encendido. La sonda UDP ya ha disparado la resolución ARP.
    if let IpAddr::V4(ip) = addr.ip() {
        if local_ipv4().map(|local| same_subnet(local, ip)) == Some(true) {
            thread::sleep(Duration::from_millis(60));
            let arp = arp_table();
            if !arp.is_empty() && !arp.contains_key(&ip) {
                return Err(format!("{ip}: no aparece en la red local"));
            }
        }
    }
    Ok(())
}

/// Rastrea la subred local `/24` y devuelve las IPs con el puerto disponible.
pub fn scan(port: u16) -> Result<ScanResult, String> {
    let local = local_ipv4().ok_or_else(|| "no se pudo detectar tu red local".to_string())?;
    let base = u32::from(local) & 0xFFFF_FF00;
    let ips: Vec<Ipv4Addr> = (1..=254u32)
        .map(|host| Ipv4Addr::from(base | host))
        .filter(|ip| *ip != local)
        .collect();

    let open = Arc::new(Mutex::new(Vec::new()));
    for chunk in ips.chunks(MAX_THREADS) {
        let round: Vec<_> = chunk
            .iter()
            .map(|ip| {
                let ip = *ip;
                let open = open.clone();
                let addr = SocketAddr::new(IpAddr::V4(ip), port);
                thread::spawn(move || {
                    if probe(addr) == Probe::Open {
                        if let Ok(mut list) = open.lock() {
                            list.push(ip);
                        }
                    }
                })
            })
            .collect();
        for handle in round {
            let _ = handle.join();
        }
    }

    let arp = arp_table();
    let mut candidates: Vec<Candidate> = match open.lock() {
        Ok(list) => list.clone(),
        Err(_) => Vec::new(),
    }
    .into_iter()
    .filter(|ip| arp.get(ip).is_some_and(|mac| is_nintendo_mac(mac)))
    .map(|ip| Candidate {
        mac: arp.get(&ip).cloned(),
        nintendo: true,
        ip,
    })
    .collect();

    candidates.sort_by_key(|candidate| u32::from(candidate.ip));

    Ok(ScanResult { candidates })
}

fn same_subnet(a: Ipv4Addr, b: Ipv4Addr) -> bool {
    (u32::from(a) & 0xFFFF_FF00) == (u32::from(b) & 0xFFFF_FF00)
}

fn parse_mac(token: &str) -> Option<String> {
    let token = token.trim_matches(|c: char| !c.is_ascii_hexdigit() && c != ':' && c != '-');
    let parts: Vec<&str> = token.split([':', '-']).collect();
    if parts.len() != 6 {
        return None;
    }
    let mut bytes = [0u8; 6];
    for (slot, part) in bytes.iter_mut().zip(parts) {
        if part.is_empty() || part.len() > 2 {
            return None;
        }
        *slot = u8::from_str_radix(part, 16).ok()?;
    }
    Some(
        bytes
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect::<Vec<_>>()
            .join(":"),
    )
}

fn parse_arp_line(line: &str) -> Option<(Ipv4Addr, String)> {
    let mut ip = None;
    let mut mac = None;
    for token in line.split_whitespace() {
        let clean =
            token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != ':' && c != '-');
        if let Ok(candidate) = clean.parse::<Ipv4Addr>() {
            ip = Some(candidate);
        }
        if let Some(candidate) = parse_mac(clean) {
            mac = Some(candidate);
        }
    }
    ip.zip(mac)
}

fn arp_table() -> HashMap<Ipv4Addr, String> {
    let mut table = HashMap::new();
    for (program, args) in [("arp", vec!["-a"]), ("ip", vec!["neigh", "show"])] {
        if let Ok(output) = Command::new(program).args(args).output() {
            if !output.status.success() {
                continue;
            }
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if let Some((ip, mac)) = parse_arp_line(line) {
                    table.insert(ip, mac);
                }
            }
        }
    }
    table
}

fn is_nintendo_mac(mac: &str) -> bool {
    let prefix = &mac[..8.min(mac.len())];
    NINTENDO_OUIS.contains(&prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mac_in_both_formats() {
        assert_eq!(
            parse_mac("00-1F-32-AA-BB-CC"),
            Some("00:1F:32:AA:BB:CC".into())
        );
        assert_eq!(
            parse_mac("0:1f:32:aa:bb:cc"),
            Some("00:1F:32:AA:BB:CC".into())
        );
    }

    #[test]
    fn parses_arp_lines() {
        assert_eq!(
            parse_arp_line("192.168.1.50 00-1f-32-aa-bb-cc dinámico"),
            Some(("192.168.1.50".parse().unwrap(), "00:1F:32:AA:BB:CC".into()))
        );
        assert_eq!(
            parse_arp_line("? (192.168.1.51) at 00:1f:32:aa:bb:cd on en0"),
            Some(("192.168.1.51".parse().unwrap(), "00:1F:32:AA:BB:CD".into()))
        );
    }

    #[test]
    fn recognizes_nintendo_oui() {
        assert!(is_nintendo_mac("00:1F:32:AA:BB:CC"));
        assert!(!is_nintendo_mac("DC:A6:32:AA:BB:CC"));
    }

    #[test]
    fn subnet_is_24_bits() {
        let a: Ipv4Addr = "192.168.1.20".parse().unwrap();
        let b: Ipv4Addr = "192.168.1.50".parse().unwrap();
        let c: Ipv4Addr = "192.168.2.50".parse().unwrap();
        assert!(same_subnet(a, b));
        assert!(!same_subnet(a, c));
    }
}
