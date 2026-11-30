//! Codificación del paquete UDP de Input Redirection de Luma3DS.
//!
//! Referencia: `sysmodules/rosalina/source/input_redirection.c` de Luma3DS.
//! El cliente envía 20 bytes en little-endian al puerto 4950 de la consola:
//!
//! | Offset | Tamaño | Contenido                                            |
//! |--------|--------|------------------------------------------------------|
//! | 0      | u32    | Botones HID (activos a 0; 0x0FFF = ninguno pulsado)  |
//! | 4      | u32    | Pantalla táctil (x e y de 12 bits, flag de "no touch")|
//! | 8      | u32    | Circle pad (x e y de 12 bits, centro 0x7FF)           |
//! | 12     | u32    | IR: C-stick (x e y de 8 bits) + ZL/ZR                 |
//! | 16     | u32    | Botones especiales: HOME, POWER, POWER-long          |

/// Puerto UDP en el que Rosalina escucha el Input Redirection.
pub const PORT: u16 = 4950;
/// Tamaño exacto del datagrama esperado por Luma.
pub const PACKET_SIZE: usize = 20;
/// Datagrama completo enviado a la consola.
pub type Packet = [u8; PACKET_SIZE];

/// Resolución de la pantalla táctil de la 3DS.
pub const TOUCH_WIDTH: u16 = 320;
pub const TOUCH_HEIGHT: u16 = 240;

/// Valor neutro del circle pad: (x << 12) | y con x = y = 0x7FF.
pub const CPAD_NEUTRAL: (u16, u16) = (0x7FF, 0x7FF);
/// Valor neutro del C-stick y de los bits fijos del byte IR.
pub const CSTICK_NEUTRAL: (u8, u8) = (0x80, 0x80);
const CSTICK_IDLE_WORD: u32 = 0x8080_0081;
const NO_TOUCH_WORD: u32 = 0x0200_0000;

/// Botones HID de la 3DS. El bit está a 0 cuando el botón está pulsado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Button {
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
}

impl Button {
    pub const ALL: [Self; 12] = [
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
    ];

    #[inline]
    pub const fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// Estado lógico de una entrada, antes de convertirlo a bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputFrame {
    /// Máscara de botones HID pulsados (bit 0 = A, bit 11 = Y).
    pub hid: u16,
    /// Posición táctil en píxeles de la pantalla (0..320, 0..240).
    pub touch: Option<(u16, u16)>,
    /// Circle pad en valores raw de 12 bits (x, y).
    pub cpad: (u16, u16),
    /// C-stick en valores raw de 8 bits (x, y).
    pub cstick: (u8, u8),
    pub zl: bool,
    pub zr: bool,
    pub home: bool,
    pub power: bool,
    pub power_long: bool,
}

impl Default for InputFrame {
    fn default() -> Self {
        Self::idle()
    }
}

impl InputFrame {
    /// Estado neutro que se envía al cerrar para no dejar botones "pegados".
    pub const fn idle() -> Self {
        Self {
            hid: 0,
            touch: None,
            cpad: CPAD_NEUTRAL,
            cstick: CSTICK_NEUTRAL,
            zl: false,
            zr: false,
            home: false,
            power: false,
            power_long: false,
        }
    }

    /// Codifica el estado en los 20 bytes little-endian que espera Luma.
    pub fn encode(&self) -> [u8; PACKET_SIZE] {
        // HID: los botones se pulsan poniendo su bit a 0.
        let buttons = 0x0FFFu32 & !(self.hid as u32);

        // Touch: bit 24 = contacto, bit 25 = "sin contacto" (valor por defecto).
        let touch_word = match self.touch {
            Some((x, y)) => {
                let x = scale_touch(x, TOUCH_WIDTH);
                let y = scale_touch(y, TOUCH_HEIGHT);
                (1 << 24) | (y << 12) | x
            }
            None => NO_TOUCH_WORD,
        };

        // Circle pad: dos campos de 12 bits empaquetados como (y << 12) | x.
        let cpad_word = ((self.cpad.1 as u32 & 0xFFF) << 12) | (self.cpad.0 as u32 & 0xFFF);

        // IR: ZR = bit 1, ZL = bit 2 del byte de botones; 0x81 son bits fijos.
        let ir_buttons = ((self.zr as u32) << 1) | ((self.zl as u32) << 2);
        let cstick_word = if self.cstick == CSTICK_NEUTRAL && !self.zl && !self.zr {
            CSTICK_IDLE_WORD
        } else {
            ((self.cstick.1 as u32) << 24)
                | ((self.cstick.0 as u32) << 16)
                | (ir_buttons << 8)
                | 0x81
        };

        // Botones especiales: HOME, POWER y mantener POWER pulsado.
        let special =
            (self.home as u32) | ((self.power as u32) << 1) | ((self.power_long as u32) << 2);

        let mut out = [0u8; PACKET_SIZE];
        out[0..4].copy_from_slice(&buttons.to_le_bytes());
        out[4..8].copy_from_slice(&touch_word.to_le_bytes());
        out[8..12].copy_from_slice(&cpad_word.to_le_bytes());
        out[12..16].copy_from_slice(&cstick_word.to_le_bytes());
        out[16..20].copy_from_slice(&special.to_le_bytes());
        out
    }
}

/// Convierte coordenadas de pantalla a los 12 bits que usa la 3DS.
#[inline]
fn scale_touch(value: u16, max: u16) -> u32 {
    (value.min(max) as u32 * 0xFFF) / max as u32
}

/// Convierte un stick digital (-1, 0, 1) o analógico (-1.0..=1.0) a raw de 12 bits.
/// `0x5D0` es el recorrido usado por los clientes de referencia.
#[inline]
pub fn cpad_raw(vx: f32, vy: f32) -> (u16, u16) {
    if vx == 0.0 && vy == 0.0 {
        return CPAD_NEUTRAL;
    }
    let to_raw = |v: f32| -> u16 {
        (2048.0f32 + v.clamp(-1.0, 1.0) * 1488.0f32) // 0x800 ± 0x5D0
            .round()
            .clamp(0.0, 4095.0) as u16
    };
    (to_raw(vx), to_raw(vy))
}

/// Convierte el stick derecho a C-stick. Nintendo rota el eje 45°, por eso la
/// transformación `(rx + ry, ry - rx) / sqrt(2)` de los clientes oficiales.
#[inline]
pub fn cstick_raw(rx: f32, ry: f32) -> (u8, u8) {
    if rx == 0.0 && ry == 0.0 {
        return CSTICK_NEUTRAL;
    }
    let k = std::f32::consts::FRAC_1_SQRT_2 * 127.0f32;
    // No limitamos la suma de ejes antes: los valores diagonales pueden pasar
    // de 0xFF y deben saturarse, como hace el cliente de referencia.
    let to_raw = |v: f32| -> u8 { (128.0f32 + v * k).round().clamp(0.0, 255.0) as u8 };
    (to_raw(rx + ry), to_raw(ry - rx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_packet_matches_luma_defaults() {
        let p = InputFrame::idle().encode();
        assert_eq!(
            &p,
            &[
                0xFF, 0x0F, 0x00, 0x00, // botones: ninguno pulsado
                0x00, 0x00, 0x00, 0x02, // touch: sin contacto
                0xFF, 0xF7, 0x7F, 0x00, // circle pad: 0x7FF, 0x7FF
                0x81, 0x00, 0x80, 0x80, // C-stick neutro
                0x00, 0x00, 0x00, 0x00, // sin botones especiales
            ]
        );
    }

    #[test]
    fn buttons_are_active_low() {
        let mut frame = InputFrame::idle();
        frame.hid = Button::A.bit() as u16 | Button::X.bit() as u16;
        assert_eq!(&frame.encode()[0..4], &[0xFE, 0x0B, 0x00, 0x00]);
    }

    #[test]
    fn touch_encodes_x_and_y_in_12_bits() {
        let mut frame = InputFrame::idle();
        frame.touch = Some((160, 120)); // centro exacto de 320x240
        assert_eq!(&frame.encode()[4..8], &[0xFF, 0xF7, 0x7F, 0x01]);
    }

    #[test]
    fn circle_pad_and_cstick_packing() {
        let mut frame = InputFrame::idle();
        frame.cpad = cpad_raw(1.0, 0.0); // 0xDD0, 0x800
        frame.cstick = cstick_raw(1.0, 0.0);
        assert_eq!(&frame.encode()[8..12], &[0xD0, 0x0D, 0x80, 0x00]);
        assert_eq!(&frame.encode()[12..16], &[0x81, 0x00, 0xDA, 0x26]);
    }

    #[test]
    fn cstick_diagonal_saturates() {
        assert_eq!(cstick_raw(1.0, 1.0), (0xFF, 0x80));
        assert_eq!(cstick_raw(-1.0, -1.0), (0x00, 0x80));
    }

    #[test]
    fn zl_zr_and_special_buttons() {
        let mut frame = InputFrame::idle();
        frame.zl = true;
        frame.zr = true;
        frame.home = true;
        frame.power_long = true;
        // Con IR activo se empaqueta aunque el C-stick esté centrado.
        assert_eq!(&frame.encode()[12..16], &[0x81, 0x06, 0x80, 0x80]);
        assert_eq!(&frame.encode()[16..20], &[0x05, 0x00, 0x00, 0x00]);
    }
}
