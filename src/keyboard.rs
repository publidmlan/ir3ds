//! Captura global de teclado mediante `rdev` (Win32, X11 y macOS CGEventTap).

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rdev::{listen, EventType, Key};

use crate::input::{Axis, InputState, Source, VirtualButton, AXIS_MAX};

/// Mapeo de teclado por defecto. Las letras son posiciones físicas (QWERTY).
pub fn key_button(key: Key) -> Option<VirtualButton> {
    Some(match key {
        Key::KeyZ => VirtualButton::A,
        Key::KeyX => VirtualButton::B,
        Key::KeyC => VirtualButton::X,
        Key::KeyV => VirtualButton::Y,
        Key::ShiftLeft => VirtualButton::Select,
        Key::Return => VirtualButton::Start,
        Key::UpArrow => VirtualButton::Up,
        Key::DownArrow => VirtualButton::Down,
        Key::LeftArrow => VirtualButton::Left,
        Key::RightArrow => VirtualButton::Right,
        Key::KeyQ => VirtualButton::L,
        Key::KeyE => VirtualButton::R,
        Key::KeyR => VirtualButton::ZL,
        Key::KeyT => VirtualButton::ZR,
        Key::KeyH => VirtualButton::Home,
        Key::KeyP => VirtualButton::Power,
        Key::KeyO => VirtualButton::PowerLong,
        _ => return None,
    })
}

/// Direcciones de los analógicos emulados con el teclado.
fn key_axis(key: Key) -> Option<(Axis, i16)> {
    Some(match key {
        Key::KeyD => (Axis::CpadX, AXIS_MAX),
        Key::KeyA => (Axis::CpadX, -AXIS_MAX),
        Key::KeyW => (Axis::CpadY, AXIS_MAX),
        Key::KeyS => (Axis::CpadY, -AXIS_MAX),
        Key::KeyL => (Axis::CstickX, AXIS_MAX),
        Key::KeyJ => (Axis::CstickX, -AXIS_MAX),
        Key::KeyI => (Axis::CstickY, AXIS_MAX),
        Key::KeyK => (Axis::CstickY, -AXIS_MAX),
        _ => return None,
    })
}

pub fn default_map() -> &'static str {
    "TECLADO (posiciones físicas)\n\
     \x20 Circle pad ...... W A S D\n\
     \x20 C-stick ......... I J K L\n\
     \x20 D-pad ........... flechas\n\
     \x20 A B X Y ......... Z X C V\n\
     \x20 L R ZL ZR ....... Q E R T\n\
     \x20 Select / Start .. ShiftIzq / Enter\n\
     \x20 Touch (on/off) .. Espacio\n\
     \x20 Home/Power/POWER+ H / P / O"
}

/// Recalcula los ejes a partir de las teclas que siguen pulsadas, para que
/// soltar una dirección no anule la otra cuando se mantienen dos a la vez.
fn refresh_axes(state: &InputState, held: &HashSet<Key>) {
    let mut axes = [0i16; 4];
    for key in held {
        if let Some((axis, value)) = key_axis(*key) {
            let index = match axis {
                Axis::CpadX => 0,
                Axis::CpadY => 1,
                Axis::CstickX => 2,
                Axis::CstickY => 3,
            };
            axes[index] = value;
        }
    }
    state.set_axis(Source::Keyboard, Axis::CpadX, axes[0]);
    state.set_axis(Source::Keyboard, Axis::CpadY, axes[1]);
    state.set_axis(Source::Keyboard, Axis::CstickX, axes[2]);
    state.set_axis(Source::Keyboard, Axis::CstickY, axes[3]);
}

/// Lanza el hilo de escucha. `rdev::listen` bloquea, por eso va en su propio hilo.
/// Si `active` es false, los eventos se ignoran y se libera el teclado; así se
/// puede activar/desactivar la captura global desde la GUI sin reiniciar.
fn listen_with_gate(
    state: Arc<InputState>,
    active: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
) {
    let _ = std::thread::Builder::new()
        .name("ir3ds-keyboard".into())
        .spawn(move || {
            let mut held = HashSet::new();
            let mut was_active = false;
            if let Err(err) = listen(move |event| {
                let is_active = active.load(Ordering::Relaxed);
                if is_active != was_active {
                    was_active = is_active;
                    if !is_active {
                        held.clear();
                        state.clear_source(Source::Keyboard);
                    }
                }
                if !is_active {
                    return;
                }
                match event.event_type {
                    EventType::KeyPress(key) => {
                        held.insert(key);
                        if key == Key::Space {
                            state.toggle_touch();
                        }
                        if let Some(button) = key_button(key) {
                            state.set_button(Source::Keyboard, button, true);
                        }
                        refresh_axes(&state, &held);
                    }
                    EventType::KeyRelease(key) => {
                        held.remove(&key);
                        if let Some(button) = key_button(key) {
                            state.set_button(Source::Keyboard, button, false);
                        }
                        refresh_axes(&state, &held);
                    }
                    _ => {}
                }
            }) {
                let message = format!("{err:?}");
                if let Ok(mut slot) = error.lock() {
                    *slot = Some(message.clone());
                }
                eprintln!(
                    "[aviso] Captura de teclado no disponible: {message}. \
                     En Linux X11 hace falta libx11; en macOS hay que dar permiso de Accesibilidad."
                );
            }
        });
}

/// Captura global permanente (la usa el CLI).
pub fn spawn(state: Arc<InputState>) {
    listen_with_gate(
        state,
        Arc::new(AtomicBool::new(true)),
        Arc::new(Mutex::new(None)),
    );
}

/// Captura global que solo actúa mientras `active` esté a true (la usa la GUI).
/// Si falla, escribe el motivo en `error` para poder mostrarlo en la ventana.
pub fn spawn_gated(
    state: Arc<InputState>,
    active: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
) {
    listen_with_gate(state, active, error);
}
