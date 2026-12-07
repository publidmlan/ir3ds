//! Estado de entrada compartido entre la GUI/CLI, el mando y el emisor.
//!
//! Solo se usan atómicos: no hay locks en la ruta de envío de paquetes.

use std::sync::atomic::{AtomicBool, AtomicI16, AtomicU32, Ordering};

use crate::protocol::{cpad_raw, cstick_raw, Button, InputFrame};

/// Botones lógicos del cliente. Los primeros 12 coinciden con los bits HID de la 3DS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum VirtualButton {
    A = 0,
    B = 1,
    Select = 2,
    Start = 3,
    Right = 4,
    Left = 5,
    Up = 6,
    Down = 7,
    R = 8,
    L = 9,
    X = 10,
    Y = 11,
    ZL = 12,
    ZR = 13,
    Home = 14,
    Power = 15,
    PowerLong = 16,
}

impl VirtualButton {
    pub const ALL: [Self; 17] = [
        Self::A,
        Self::B,
        Self::Select,
        Self::Start,
        Self::Right,
        Self::Left,
        Self::Up,
        Self::Down,
        Self::R,
        Self::L,
        Self::X,
        Self::Y,
        Self::ZL,
        Self::ZR,
        Self::Home,
        Self::Power,
        Self::PowerLong,
    ];

    #[inline]
    pub const fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// Origen de una entrada. Se mantienen máscaras separadas para que soltar una
/// tecla no "borre" el mismo botón si sigue pulsado en el mando (y viceversa).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Keyboard = 0,
    Gamepad = 1,
    /// Botones y sticks pulsados con el ratón dentro de la ventana GUI.
    Gui = 2,
}

const SOURCE_COUNT: usize = 3;

impl Source {
    const fn index(self) -> usize {
        self as usize
    }
}

/// Eje analógico que puede ser movido por teclado, mando o ratón.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    CpadX,
    CpadY,
    CstickX,
    CstickY,
}

impl Axis {
    const fn component(self) -> usize {
        match self {
            Self::CpadX | Self::CstickX => 0,
            Self::CpadY | Self::CstickY => 1,
        }
    }
}

/// Valor máximo almacenado para un analógico totalmente deflectado.
pub const AXIS_MAX: i16 = 1000;

pub struct InputState {
    buttons: [AtomicU32; SOURCE_COUNT],
    /// [origen][componente]: -1000..=1000.
    cpad: [[AtomicI16; 2]; SOURCE_COUNT],
    cstick: [[AtomicI16; 2]; SOURCE_COUNT],
    touch_active: AtomicBool,
    /// (x << 16) | y, en píxeles de la pantalla de la 3DS.
    touch_pos: AtomicU32,
}

impl InputState {
    pub fn new(touch_pos: (u16, u16)) -> Self {
        Self {
            buttons: std::array::from_fn(|_| AtomicU32::new(0)),
            cpad: std::array::from_fn(|_| std::array::from_fn(|_| AtomicI16::new(0))),
            cstick: std::array::from_fn(|_| std::array::from_fn(|_| AtomicI16::new(0))),
            touch_active: AtomicBool::new(false),
            touch_pos: AtomicU32::new(Self::pack_touch(touch_pos)),
        }
    }

    #[inline]
    fn pack_touch((x, y): (u16, u16)) -> u32 {
        ((x as u32) << 16) | y as u32
    }

    #[inline]
    pub fn set_button(&self, source: Source, button: VirtualButton, pressed: bool) {
        let slot = &self.buttons[source.index()];
        if pressed {
            slot.fetch_or(button.bit(), Ordering::Relaxed);
        } else {
            slot.fetch_and(!button.bit(), Ordering::Relaxed);
        }
    }

    /// Reemplaza todos los botones de un origen de una sola vez. Evita la
    /// ventana en la que el emisor podría leer un estado a medio reconstruir.
    #[inline]
    pub fn set_source_mask(&self, source: Source, mask: u32) {
        self.buttons[source.index()].store(mask, Ordering::Relaxed);
    }

    /// Actualiza solo un grupo de bits de un origen, de forma atómica.
    #[inline]
    pub fn set_masked_buttons(&self, source: Source, bits: u32, pressed_mask: u32) {
        let slot = &self.buttons[source.index()];
        let mut current = slot.load(Ordering::Relaxed);
        loop {
            let next = (current & !bits) | (pressed_mask & bits);
            match slot.compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => break,
                Err(actual) => current = actual,
            }
        }
    }

    #[inline]
    pub fn set_axis(&self, source: Source, axis: Axis, value: i16) {
        let value = value.clamp(-AXIS_MAX, AXIS_MAX);
        match axis {
            Axis::CpadX | Axis::CpadY => {
                self.cpad[source.index()][axis.component()].store(value, Ordering::Relaxed);
            }
            Axis::CstickX | Axis::CstickY => {
                self.cstick[source.index()][axis.component()].store(value, Ordering::Relaxed);
            }
        }
    }

    /// Limpia todos los botones y ejes de un origen (útil al perder el foco o
    /// desconectar un mando).
    pub fn clear_source(&self, source: Source) {
        self.buttons[source.index()].store(0, Ordering::Relaxed);
        for axis in [Axis::CpadX, Axis::CpadY, Axis::CstickX, Axis::CstickY] {
            self.set_axis(source, axis, 0);
        }
    }

    /// Valor que se está enviando realmente en un eje (-1000..=1000), con la
    /// misma prioridad (mando > GUI > teclado) y la misma inversión que `snapshot`.
    pub fn effective_axis(&self, axis: Axis, invert_gamepad_y: bool) -> i16 {
        let axes = match axis {
            Axis::CpadX | Axis::CpadY => &self.cpad,
            Axis::CstickX | Axis::CstickY => &self.cstick,
        };
        for source in [Source::Gamepad, Source::Gui, Source::Keyboard] {
            let raw = axes[source.index()][axis.component()].load(Ordering::Relaxed);
            if raw != 0 {
                return if invert_gamepad_y && source == Source::Gamepad && axis.component() == 1 {
                    -raw
                } else {
                    raw
                };
            }
        }
        0
    }

    #[inline]
    pub fn toggle_touch(&self) -> bool {
        !self.touch_active.fetch_xor(true, Ordering::Relaxed)
    }

    #[inline]
    pub fn set_touch(&self, active: bool) {
        self.touch_active.store(active, Ordering::Relaxed);
    }

    #[inline]
    pub fn touch_active(&self) -> bool {
        self.touch_active.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn set_touch_pos(&self, pos: (u16, u16)) {
        self.touch_pos
            .store(Self::pack_touch(pos), Ordering::Relaxed);
    }

    /// Máscara combinada de botones pulsados (para el estado de la GUI).
    pub fn button_mask(&self) -> u32 {
        (0..SOURCE_COUNT).fold(0, |acc, i| acc | self.buttons[i].load(Ordering::Relaxed))
    }

    /// Construye el frame que se va a codificar. Prioridad de ejes:
    /// mando > GUI > teclado.
    pub fn snapshot(&self, invert_gamepad_y: bool) -> InputFrame {
        let mask = self.button_mask();

        let mut hid = 0u16;
        for button in Button::ALL {
            if mask & button.bit() != 0 {
                hid |= button.bit() as u16;
            }
        }

        let pick = |axis: Axis| -> f32 {
            self.effective_axis(axis, invert_gamepad_y) as f32 / AXIS_MAX as f32
        };

        let touch = if self.touch_active.load(Ordering::Relaxed) {
            let packed = self.touch_pos.load(Ordering::Relaxed);
            Some(((packed >> 16) as u16, packed as u16))
        } else {
            None
        };

        InputFrame {
            hid,
            touch,
            cpad: cpad_raw(pick(Axis::CpadX), pick(Axis::CpadY)),
            cstick: cstick_raw(pick(Axis::CstickX), pick(Axis::CstickY)),
            zl: mask & VirtualButton::ZL.bit() != 0,
            zr: mask & VirtualButton::ZR.bit() != 0,
            home: mask & VirtualButton::Home.bit() != 0,
            power: mask & VirtualButton::Power.bit() != 0,
            power_long: mask & VirtualButton::PowerLong.bit() != 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_sources_do_not_erase_each_other() {
        let state = InputState::new((160, 120));
        state.set_button(Source::Keyboard, VirtualButton::A, true);
        state.set_button(Source::Gamepad, VirtualButton::A, true);
        state.set_button(Source::Keyboard, VirtualButton::A, false);
        assert_ne!(state.button_mask() & VirtualButton::A.bit(), 0);
        state.set_button(Source::Gamepad, VirtualButton::A, false);
        assert_eq!(state.button_mask(), 0);
    }

    #[test]
    fn gamepad_overrides_keyboard_axis() {
        let state = InputState::new((160, 120));
        state.set_axis(Source::Keyboard, Axis::CpadX, AXIS_MAX);
        state.set_axis(Source::Gamepad, Axis::CpadX, -AXIS_MAX);
        let frame = state.snapshot(false);
        assert_eq!(frame.cpad.0, 0x230); // 0x800 - 0x5D0
    }

    #[test]
    fn gui_axis_has_priority_over_keyboard() {
        let state = InputState::new((160, 120));
        state.set_axis(Source::Keyboard, Axis::CpadX, -AXIS_MAX);
        state.set_axis(Source::Gui, Axis::CpadX, AXIS_MAX);
        assert_eq!(state.snapshot(false).cpad.0, 0xDD0);
    }

    #[test]
    fn effective_axis_applies_inversion_only_to_gamepad() {
        let state = InputState::new((160, 120));
        state.set_axis(Source::Gamepad, Axis::CpadY, AXIS_MAX);
        state.set_axis(Source::Gui, Axis::CstickY, AXIS_MAX);
        assert_eq!(state.effective_axis(Axis::CpadY, false), AXIS_MAX);
        assert_eq!(state.effective_axis(Axis::CpadY, true), -AXIS_MAX);
        assert_eq!(state.effective_axis(Axis::CstickY, true), AXIS_MAX);
    }

    #[test]
    fn clear_source_only_resets_its_own_inputs() {
        let state = InputState::new((160, 120));
        state.set_button(Source::Gui, VirtualButton::A, true);
        state.set_button(Source::Keyboard, VirtualButton::B, true);
        state.clear_source(Source::Gui);
        assert_eq!(state.button_mask(), VirtualButton::B.bit());
    }
}
