//! Línea de estado minimalista: se redibuja sobre la misma línea con `\r`.

use std::io::{self, Write};

use crate::input::{InputState, VirtualButton};
use crate::sender::Stats;

const NAMES: [&str; 17] = [
    "A", "B", "Sel", "Start", ">", "<", "^", "v", "R", "L", "X", "Y", "ZL", "ZR", "Home", "Pwr",
    "Pwr+",
];

pub fn draw(state: &InputState, stats: &Stats, target: &str, rate: u32, invert_y: bool) {
    let frame = state.snapshot(invert_y);
    let mask = state.button_mask();
    let pressed: Vec<&str> = VirtualButton::ALL
        .iter()
        .filter(|button| mask & button.bit() != 0)
        .map(|button| NAMES[*button as usize])
        .collect();

    let touch = match frame.touch {
        Some((x, y)) => format!("touch({x},{y})"),
        None => "touch:--".into(),
    };
    let line = format!(
        "ir3ds -> {target} | {rate} Hz | pkt {} err {} | [{}] | CP({},{}) CS({},{}) {touch} | Ctrl+C salir",
        stats.packets(),
        stats.errors(),
        pressed.join(" "),
        frame.cpad.0,
        frame.cpad.1,
        frame.cstick.0,
        frame.cstick.1,
    );

    let mut stdout = io::stdout();
    let _ = write!(stdout, "\r{line:<100}");
    let _ = stdout.flush();
}

pub fn finish() {
    println!();
}
