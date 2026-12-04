//! Captura de mandos con `gilrs` (XInput/DInput en Windows, evdev en Linux,
//! IOKit/Game Controller en macOS).

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use gilrs::ev::{Axis as GAxis, Button as GButton, EventType};
use gilrs::{Event, Gilrs};

use crate::i18n::Language;
use crate::input::{Axis, InputState, Source, VirtualButton, AXIS_MAX};

const DEADZONE: f32 = 0.12;

/// Disposición de los botones de cara del mando.
///
/// Microsoft (Xbox): A abajo, B derecha, X izquierda, Y arriba.
/// Nintendo (Switch): B abajo, A derecha, Y izquierda, X arriba.
/// Nintendo clásico: igual que Switch en los botones de cara, pero con
/// Select/Start y L/R en vez de -/+ y mandos modernos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Layout {
    Microsoft = 0,
    Nintendo = 1,
    Classic = 2,
}

impl Layout {
    pub fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Nintendo,
            2 => Self::Classic,
            _ => Self::Microsoft,
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Self::Microsoft, _) => "Microsoft (Xbox)",
            (Self::Nintendo, _) => "Nintendo (Switch)",
            (Self::Classic, Language::Es) => "Nintendo clásico",
            (Self::Classic, Language::En) => "Nintendo Classic",
        }
    }
}

fn txt<'a>(lang: Language, es: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::Es => es,
        Language::En => en,
    }
}

/// Botón del mando que se corresponde con un botón de la 3DS, según la
/// disposición elegida. Se muestra en la GUI para que no haya dudas.
pub fn gamepad_name(button: VirtualButton, layout: Layout, lang: Language) -> Option<&'static str> {
    let classic_nintendo = matches!(layout, Layout::Nintendo | Layout::Classic);
    Some(match button {
        VirtualButton::A => {
            if classic_nintendo {
                txt(lang, "A (der.)", "A (right)")
            } else {
                txt(lang, "A (abajo)", "A (bottom)")
            }
        }
        VirtualButton::B => {
            if classic_nintendo {
                txt(lang, "B (abajo)", "B (bottom)")
            } else {
                txt(lang, "B (der.)", "B (right)")
            }
        }
        VirtualButton::X => {
            if classic_nintendo {
                txt(lang, "X (arriba)", "X (top)")
            } else {
                txt(lang, "X (izq.)", "X (left)")
            }
        }
        VirtualButton::Y => {
            if classic_nintendo {
                txt(lang, "Y (izq.)", "Y (left)")
            } else {
                txt(lang, "Y (arriba)", "Y (top)")
            }
        }
        VirtualButton::L | VirtualButton::R => {
            if layout == Layout::Microsoft {
                if button == VirtualButton::L {
                    "LB"
                } else {
                    "RB"
                }
            } else if button == VirtualButton::L {
                "L"
            } else {
                "R"
            }
        }
        VirtualButton::ZL | VirtualButton::ZR => match layout {
            Layout::Microsoft => {
                if button == VirtualButton::ZL {
                    "LT"
                } else {
                    "RT"
                }
            }
            _ => {
                if button == VirtualButton::ZL {
                    "ZL"
                } else {
                    "ZR"
                }
            }
        },
        VirtualButton::Select => match layout {
            Layout::Microsoft => "Back",
            Layout::Nintendo => "-",
            Layout::Classic => "Select",
        },
        VirtualButton::Start => match layout {
            Layout::Microsoft => "Start",
            Layout::Nintendo => "+",
            Layout::Classic => "Start",
        },
        VirtualButton::Home => match layout {
            Layout::Microsoft => "Guide",
            _ => "Home",
        },
        VirtualButton::Right | VirtualButton::Left | VirtualButton::Up | VirtualButton::Down => {
            "D-pad"
        }
        VirtualButton::PowerLong => "R3",
        VirtualButton::Power => return None,
    })
}

/// Texto completo del mapeado, para la ayuda de la GUI y el CLI.
pub fn mapping_text(layout: Layout, lang: Language) -> String {
    let name = |button| gamepad_name(button, layout, lang).unwrap_or("-");
    let pad = txt(lang, "Mando: ", "Controller: ");
    format!(
        "{}{}\n\
         3DS A .......... {}\n\
         3DS B .......... {}\n\
         3DS X .......... {}\n\
         3DS Y .......... {}\n\
         3DS L / R ...... {} / {}\n\
         3DS ZL / ZR .... {} / {}\n\
         3DS Select/Start {} / {}\n\
         3DS HOME ....... {} ({})\n\
         {} .. {}\n\
         {} ........ {}\n\
         {} .......... {}\n\
         {} ..... {}\n\
         {} ........ {}",
        pad,
        layout.label(lang),
        name(VirtualButton::A),
        name(VirtualButton::B),
        name(VirtualButton::X),
        name(VirtualButton::Y),
        name(VirtualButton::L),
        name(VirtualButton::R),
        name(VirtualButton::ZL),
        name(VirtualButton::ZR),
        name(VirtualButton::Select),
        name(VirtualButton::Start),
        name(VirtualButton::Home),
        txt(lang, "C/Z o Select+Start", "C/Z or Select+Start"),
        txt(lang, "POWER (largo)", "POWER (long)"),
        name(VirtualButton::PowerLong),
        txt(lang, "Toque", "Touch"),
        txt(lang, "L3 (pulsar stick izq.)", "L3 (press left stick)"),
        txt(lang, "Cruceta", "D-pad"),
        name(VirtualButton::Right),
        txt(lang, "Circle pad", "Circle pad"),
        txt(lang, "stick izquierdo", "left stick"),
        txt(lang, "C-stick", "C-stick"),
        txt(lang, "stick derecho", "right stick"),
    )
}

fn map_button(button: GButton, layout: Layout) -> Option<VirtualButton> {
    let classic_nintendo = matches!(layout, Layout::Nintendo | Layout::Classic);
    Some(match button {
        GButton::South => {
            if classic_nintendo {
                VirtualButton::B
            } else {
                VirtualButton::A
            }
        }
        GButton::East => {
            if classic_nintendo {
                VirtualButton::A
            } else {
                VirtualButton::B
            }
        }
        GButton::West => {
            if classic_nintendo {
                VirtualButton::Y
            } else {
                VirtualButton::X
            }
        }
        GButton::North => {
            if classic_nintendo {
                VirtualButton::X
            } else {
                VirtualButton::Y
            }
        }
        GButton::DPadRight => VirtualButton::Right,
        GButton::DPadLeft => VirtualButton::Left,
        GButton::DPadUp => VirtualButton::Up,
        GButton::DPadDown => VirtualButton::Down,
        GButton::RightTrigger => VirtualButton::R,
        GButton::LeftTrigger => VirtualButton::L,
        GButton::RightTrigger2 => VirtualButton::ZR,
        GButton::LeftTrigger2 => VirtualButton::ZL,
        GButton::Start => VirtualButton::Start,
        GButton::Select => VirtualButton::Select,
        // El botón HOME de mandos tipo Xbox no existe para Windows (XInput/WGI
        // no lo expone). C y Z son botones extra de algunos mandos: los usamos
        // como alternativa. También vale Select+Start a la vez.
        GButton::Mode | GButton::C | GButton::Z => VirtualButton::Home,
        GButton::RightThumb => VirtualButton::PowerLong,
        _ => return None,
    })
}

/// Aplica zona muerta y devuelve -1000..=1000.
fn axis_value(value: f32) -> i16 {
    let magnitude = value.abs();
    if magnitude <= DEADZONE {
        return 0;
    }
    let scaled = (magnitude - DEADZONE) / (1.0 - DEADZONE);
    (value.signum() * scaled * AXIS_MAX as f32).round() as i16
}

fn map_axis(axis: GAxis, raw: f32) -> Option<(Axis, i16)> {
    let value = axis_value(raw);
    // gilrs ya entrega el eje Y con el mismo criterio en todos los backends
    // (WGI niega el valor nativo y XInput usa el suyo). No hay que invertirlo
    // otra vez: hacerlo dejaba el circle pad al revés solo en XInput.
    let y = value;
    match axis {
        GAxis::LeftStickX => Some((Axis::CpadX, value)),
        GAxis::LeftStickY => Some((Axis::CpadY, y)),
        GAxis::RightStickX => Some((Axis::CstickX, value)),
        GAxis::RightStickY => Some((Axis::CstickY, y)),
        _ => None,
    }
}

fn clear(state: &InputState) {
    for button in VirtualButton::ALL {
        state.set_button(Source::Gamepad, button, false);
    }
    for axis in [Axis::CpadX, Axis::CpadY, Axis::CstickX, Axis::CstickY] {
        state.set_axis(Source::Gamepad, axis, 0);
    }
    state.set_touch(false);
}

/// Lanza el hilo de sondeo con la disposición de Microsoft (Xbox).
pub fn spawn(state: Arc<InputState>, stop: Arc<AtomicBool>) {
    spawn_with_layout(
        state,
        stop,
        Arc::new(AtomicU8::new(Layout::Microsoft as u8)),
    );
}

/// Lanza el hilo de sondeo. La disposición se lee en cada evento, así se puede
/// cambiar desde la GUI sin reiniciar el programa.
pub fn spawn_with_layout(
    state: Arc<InputState>,
    stop: Arc<AtomicBool>,
    layout_value: Arc<AtomicU8>,
) {
    let _ = thread::Builder::new()
        .name("ir3ds-gamepad".into())
        .spawn(move || {
            let mut gilrs = match Gilrs::new() {
                Ok(gilrs) => gilrs,
                Err(err) => {
                    eprintln!("[aviso] No se pudo iniciar gilrs: {err}");
                    return;
                }
            };

            // Para el HOME alternativo: botones extra y combinación Select+Start.
            let mut mode_down = false;
            let mut extra_c_down = false;
            let mut extra_z_down = false;
            let mut select_down = false;
            let mut start_down = false;

            while !stop.load(Ordering::Relaxed) {
                let layout = Layout::from_u8(layout_value.load(Ordering::Relaxed));
                while let Some(Event { event, .. }) = gilrs.next_event() {
                    match event {
                        EventType::ButtonPressed(button, _) => {
                            match button {
                                GButton::Mode => mode_down = true,
                                GButton::C => extra_c_down = true,
                                GButton::Z => extra_z_down = true,
                                GButton::Select => select_down = true,
                                GButton::Start => start_down = true,
                                _ => {}
                            }
                            if button == GButton::LeftThumb {
                                state.toggle_touch();
                            }
                            if let Some(button) = map_button(button, layout) {
                                state.set_button(Source::Gamepad, button, true);
                            }
                        }
                        EventType::ButtonReleased(button, _) => {
                            match button {
                                GButton::Mode => mode_down = false,
                                GButton::C => extra_c_down = false,
                                GButton::Z => extra_z_down = false,
                                GButton::Select => select_down = false,
                                GButton::Start => start_down = false,
                                _ => {}
                            }
                            if let Some(button) = map_button(button, layout) {
                                state.set_button(Source::Gamepad, button, false);
                            }
                        }
                        EventType::AxisChanged(axis, value, _) => {
                            if let Some((axis, value)) = map_axis(axis, value) {
                                state.set_axis(Source::Gamepad, axis, value);
                            }
                        }
                        EventType::Disconnected => {
                            clear(&state);
                            mode_down = false;
                            extra_c_down = false;
                            extra_z_down = false;
                            select_down = false;
                            start_down = false;
                            continue;
                        }
                        _ => {}
                    }
                    let home =
                        mode_down || extra_c_down || extra_z_down || (select_down && start_down);
                    state.set_button(Source::Gamepad, VirtualButton::Home, home);
                }
                thread::sleep(Duration::from_millis(1));
            }
            clear(&state);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_swap_face_buttons() {
        assert_eq!(
            map_button(GButton::South, Layout::Microsoft),
            Some(VirtualButton::A)
        );
        assert_eq!(
            map_button(GButton::East, Layout::Microsoft),
            Some(VirtualButton::B)
        );
        for layout in [Layout::Nintendo, Layout::Classic] {
            assert_eq!(map_button(GButton::South, layout), Some(VirtualButton::B));
            assert_eq!(map_button(GButton::East, layout), Some(VirtualButton::A));
            assert_eq!(map_button(GButton::North, layout), Some(VirtualButton::X));
            assert_eq!(map_button(GButton::West, layout), Some(VirtualButton::Y));
        }
    }

    #[test]
    fn shoulders_are_the_same_in_all_layouts() {
        for layout in [Layout::Microsoft, Layout::Nintendo, Layout::Classic] {
            assert_eq!(
                map_button(GButton::LeftTrigger, layout),
                Some(VirtualButton::L)
            );
            assert_eq!(
                map_button(GButton::RightTrigger2, layout),
                Some(VirtualButton::ZR)
            );
        }
    }

    #[test]
    fn home_accepts_mode_and_extra_buttons() {
        for button in [GButton::Mode, GButton::C, GButton::Z] {
            assert_eq!(
                map_button(button, Layout::Microsoft),
                Some(VirtualButton::Home)
            );
        }
    }

    #[test]
    fn stick_y_keeps_the_value_sign() {
        // Regresión v0.2.1: con XInput se invertía el eje Y una vez de más y el
        // circle pad iba al revés. El valor del evento ya viene normalizado.
        let (axis, up) = map_axis(GAxis::LeftStickY, 0.8).expect("eje Y");
        assert_eq!(axis, Axis::CpadY);
        assert!(up > 0, "empujar arriba debe dar un valor positivo");

        let (_, down) = map_axis(GAxis::LeftStickY, -0.8).expect("eje Y");
        assert!(down < 0, "empujar abajo debe dar un valor negativo");

        let (_, cstick_up) = map_axis(GAxis::RightStickY, 0.8).expect("eje C");
        assert!(cstick_up > 0, "el C-stick debe seguir la misma dirección");
    }

    #[test]
    fn labels_match_the_selected_layout_and_language() {
        assert_eq!(
            gamepad_name(VirtualButton::A, Layout::Microsoft, Language::Es),
            Some("A (abajo)")
        );
        assert_eq!(
            gamepad_name(VirtualButton::A, Layout::Classic, Language::En),
            Some("A (right)")
        );
        assert_eq!(
            gamepad_name(VirtualButton::Select, Layout::Classic, Language::Es),
            Some("Select")
        );
    }
}
