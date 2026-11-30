use std::net::UdpSocket;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use clap::Parser;

use ir3ds::gamepad::Layout;
use ir3ds::i18n::Language;
use ir3ds::input::InputState;
use ir3ds::protocol::{PORT, TOUCH_HEIGHT, TOUCH_WIDTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum LayoutArg {
    Microsoft,
    Nintendo,
    Classic,
}

impl LayoutArg {
    fn layout(self) -> Layout {
        match self {
            Self::Microsoft => Layout::Microsoft,
            Self::Nintendo => Layout::Nintendo,
            Self::Classic => Layout::Classic,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum LangArg {
    Es,
    En,
}

impl LangArg {
    fn language(self) -> Language {
        match self {
            Self::Es => Language::Es,
            Self::En => Language::En,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "ir3ds-cli",
    version,
    about = "Cliente de Input Redirection para 3DS/Luma3DS (UDP, 20 bytes, mult plataforma) · Por dmlan"
)]
struct Args {
    /// IP o nombre de host de la consola
    #[arg(short, long)]
    ip: Option<String>,

    /// Puerto UDP de la 3DS
    #[arg(short, long, default_value_t = PORT)]
    port: u16,

    /// Paquetes por segundo (Luma sondea cada 10 ms)
    #[arg(short, long, default_value_t = 250, value_parser = clap::value_parser!(u32).range(1..=1000))]
    rate: u32,

    /// Desactiva la captura global de teclado
    #[arg(long)]
    no_keyboard: bool,

    /// Desactiva la captura de mandos
    #[arg(long)]
    no_gamepad: bool,

    /// X del punto táctil cuando se activa el touch (0..320)
    #[arg(long, default_value_t = 160)]
    touch_x: u16,

    /// Y del punto táctil cuando se activa el touch (0..240)
    #[arg(long, default_value_t = 120)]
    touch_y: u16,

    /// Invierte el eje Y de los sticks del mando
    #[arg(long)]
    invert_y: bool,

    /// Disposición del mando: microsoft, nintendo o classic
    #[arg(long, value_enum, default_value_t = LayoutArg::Microsoft)]
    layout: LayoutArg,

    /// Alias antiguo de --layout nintendo
    #[arg(long, hide = true)]
    nintendo: bool,

    /// Idioma de los mensajes: es o en
    #[arg(long, value_enum, default_value_t = LangArg::Es)]
    lang: LangArg,

    /// No muestra la línea de estado
    #[arg(long)]
    quiet: bool,

    /// Imprime por stdout los paquetes cuando cambian
    #[arg(long)]
    print_packets: bool,

    /// Sale automáticamente tras N segundos (útil para pruebas)
    #[arg(long, value_name = "SEG")]
    duration: Option<u64>,

    /// Muestra el mapeado de controles y sale
    #[arg(long)]
    dump_map: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let lang = args.lang.language();
    let layout = if args.nintendo {
        Layout::Nintendo
    } else {
        args.layout.layout()
    };

    if args.dump_map {
        println!(
            "{}\n{}",
            ir3ds::keyboard::default_map(),
            ir3ds::gamepad::mapping_text(layout, lang)
        );
        return ExitCode::SUCCESS;
    }

    let Some(ip) = args.ip.clone() else {
        if lang == Language::Es {
            eprintln!("Falta la IP de la 3DS. Ejemplo: ir3ds --ip 192.168.1.50");
        } else {
            eprintln!("Missing 3DS IP. Example: ir3ds --ip 192.168.1.50");
        }
        return ExitCode::from(2);
    };

    let touch = (
        args.touch_x.min(TOUCH_WIDTH),
        args.touch_y.min(TOUCH_HEIGHT),
    );
    let target = format!("{ip}:{}", args.port);

    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(err) => {
            eprintln!("[error] {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = socket.connect((ip.as_str(), args.port)) {
        eprintln!("[error] {target}: {err}");
        return ExitCode::FAILURE;
    }

    let state = Arc::new(InputState::new(touch));
    let stop = Arc::new(AtomicBool::new(false));

    if let Err(err) = {
        let stop = stop.clone();
        ctrlc::set_handler(move || stop.store(true, Ordering::SeqCst))
    } {
        eprintln!("[aviso] Ctrl+C: {err}");
    }

    if !args.no_keyboard {
        ir3ds::keyboard::spawn(state.clone());
    }
    if !args.no_gamepad {
        ir3ds::gamepad::spawn_with_layout(
            state.clone(),
            stop.clone(),
            Arc::new(AtomicU8::new(layout as u8)),
        );
    }
    let (stats, sender) = ir3ds::sender::spawn(
        socket,
        state.clone(),
        args.rate,
        args.invert_y,
        args.print_packets,
        stop.clone(),
    );

    if !args.quiet {
        if lang == Language::Es {
            println!("Enviando a {target} a {} Hz. Ctrl+C para salir.", args.rate);
        } else {
            println!("Sending to {target} at {} Hz. Ctrl+C to quit.", args.rate);
        }
    }

    let start = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        if !args.quiet {
            ir3ds::tui::draw(&state, &stats, &target, args.rate, args.invert_y);
        }
        if let Some(seconds) = args.duration {
            if start.elapsed() >= Duration::from_secs(seconds) {
                stop.store(true, Ordering::Relaxed);
                break;
            }
        }
        thread::sleep(Duration::from_millis(200));
    }

    let _ = sender.join();
    if !args.quiet {
        ir3ds::tui::finish();
        if lang == Language::Es {
            println!(
                "Fin: {} paquetes enviados, {} errores.",
                stats.packets(),
                stats.errors()
            );
        } else {
            println!(
                "Done: {} packets sent, {} errors.",
                stats.packets(),
                stats.errors()
            );
        }
    }
    ExitCode::SUCCESS
}
