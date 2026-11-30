//! Traducción de las teclas de la ventana de egui al estado de entrada.
//!
//! A diferencia del CLI (que captura el teclado globalmente), aquí solo se
//! procesan las teclas cuando la ventana tiene el foco. Eso evita permisos
//! especiales en macOS y funciona también en Wayland.

use eframe::egui::{Context, Key};

use crate::input::{Axis, InputState, Source, VirtualButton, AXIS_MAX};

pub fn key_button(key: Key) -> Option<VirtualButton> {
    Some(match key {
        Key::Z => VirtualButton::A,
        Key::X => VirtualButton::B,
        Key::C => VirtualButton::X,
        Key::V => VirtualButton::Y,
        Key::Enter => VirtualButton::Start,
        Key::ArrowUp => VirtualButton::Up,
        Key::ArrowDown => VirtualButton::Down,
        Key::ArrowLeft => VirtualButton::Left,
        Key::ArrowRight => VirtualButton::Right,
        Key::Q => VirtualButton::L,
        Key::E => VirtualButton::R,
        Key::R => VirtualButton::ZL,
        Key::T => VirtualButton::ZR,
        Key::H => VirtualButton::Home,
        Key::P => VirtualButton::Power,
        Key::O => VirtualButton::PowerLong,
        _ => return None,
    })
}

/// Direcciones de los analógicos emulados con el teclado.
fn key_axis(key: Key) -> Option<(Axis, i16)> {
    Some(match key {
        Key::D => (Axis::CpadX, AXIS_MAX),
        Key::A => (Axis::CpadX, -AXIS_MAX),
        Key::W => (Axis::CpadY, AXIS_MAX),
        Key::S => (Axis::CpadY, -AXIS_MAX),
        Key::L => (Axis::CstickX, AXIS_MAX),
        Key::J => (Axis::CstickX, -AXIS_MAX),
        Key::I => (Axis::CstickY, AXIS_MAX),
        Key::K => (Axis::CstickY, -AXIS_MAX),
        _ => return None,
    })
}

/// Actualiza el origen `Keyboard` con el estado actual de las teclas.
/// `text_field_focused` evita que escribir la IP dispare botones.
pub fn update(state: &InputState, ctx: &Context, enabled: bool, text_field_focused: bool) {
    state.clear_source(Source::Keyboard);
    if !enabled || text_field_focused {
        return;
    }

    ctx.input(|input| {
        if !input.focused {
            state.clear_source(Source::Keyboard);
            return;
        }
        let mut pressed = if input.modifiers.shift {
            VirtualButton::Select.bit()
        } else {
            0
        };
        let mut axes = [0i16; 4];
        for key in &input.keys_down {
            if let Some(button) = key_button(*key) {
                pressed |= button.bit();
            }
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
        for button in VirtualButton::ALL {
            state.set_button(Source::Keyboard, button, pressed & button.bit() != 0);
        }

        state.set_axis(Source::Keyboard, Axis::CpadX, axes[0]);
        state.set_axis(Source::Keyboard, Axis::CpadY, axes[1]);
        state.set_axis(Source::Keyboard, Axis::CstickX, axes[2]);
        state.set_axis(Source::Keyboard, Axis::CstickY, axes[3]);

        if input.key_pressed(Key::Space) {
            state.toggle_touch();
        }
    });
}
