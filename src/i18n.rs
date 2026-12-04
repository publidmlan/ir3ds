//! Textos de la interfaz en español e inglés. El idioma por defecto es español.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Es,
    En,
}

impl Language {
    pub fn label(self) -> &'static str {
        match self {
            Self::Es => "Español",
            Self::En => "English",
        }
    }

    pub fn from_bool(english: bool) -> Self {
        if english {
            Self::En
        } else {
            Self::Es
        }
    }
}

/// Todas las cadenas visibles en la ventana. Se guarda una copia en la app para
/// que cambiar de idioma sea instantáneo.
#[derive(Clone, Debug)]
pub struct Strings {
    pub title: &'static str,
    pub by: &'static str,
    pub intro: &'static str,
    pub ip_label: &'static str,
    pub port_label: &'static str,
    pub hz_label: &'static str,
    pub invert_y: &'static str,
    pub global_keyboard: &'static str,
    pub global_keyboard_note: &'static str,
    pub global_keyboard_on: &'static str,
    pub global_keyboard_off: &'static str,
    pub global_keyboard_error: &'static str,
    pub controller: &'static str,
    pub layout_help: &'static str,
    pub language: &'static str,
    pub connect: &'static str,
    pub disconnect: &'static str,
    pub search: &'static str,
    pub ir_reminder: &'static str,
    pub scanning: &'static str,
    pub scan_found: &'static str,
    pub scan_none: &'static str,
    pub scan_error: &'static str,
    pub found_ips: &'static str,
    pub check_error: &'static str,
    pub connected: &'static str,
    pub disconnected: &'static str,
    pub packets: &'static str,
    pub errors: &'static str,
    pub double_click_hint: &'static str, // sufijo: "  (doble clic centra)"
    pub touch_title: &'static str,
    pub contact_active: &'static str,
    pub no_contact: &'static str,
    pub l3_touch: &'static str,
    pub buttons_title: &'static str,
    pub dpad_hint1: &'static str,
    pub dpad_hint2: &'static str,
    pub dpad_pad: &'static str,
    pub long_power: &'static str,
    pub long_power_note: &'static str,
    pub home_note: &'static str,
    pub status_title: &'static str,
    pub size: &'static str,
    pub help_title: &'static str,
    pub keyboard_title: &'static str,
    pub keyboard_map: &'static str,
    pub connect_error: &'static str,
    pub clone_error: &'static str,
}

impl Strings {
    pub fn get(lang: Language) -> Self {
        match lang {
            Language::Es => Self {
                title: "Input Redirection · 3DS / Luma3DS",
                by: "· Por dmlan",
                intro: "Controla la consola con el ratón, el teclado o un mando. El paquete se envía en tiempo real.",
                ip_label: "IP de la 3DS:",
                port_label: "Puerto:",
                hz_label: "Hz:",
                invert_y: "Invertir Y",
                global_keyboard: "Teclado global (sin foco)",
                global_keyboard_note: "El mando ya funciona sin foco. El teclado global funciona en Windows y Linux/X11; en macOS pide permiso y en Wayland puede fallar. El ratón sí necesita la ventana delante.",
                global_keyboard_on: "Teclado global: ACTIVO",
                global_keyboard_off: "Teclado global: INACTIVO",
                global_keyboard_error: "Teclado global no disponible: {err}",
                controller: "Mando",
                layout_help: "Elige la marca de tu mando; debajo de cada botón se ve la equivalencia.",
                language: "Idioma",
                connect: "🟢 Conectar",
                disconnect: "🔴 Desconectar",
                search: "🔎 Buscar 3DS",
                ir_reminder: "Recuerda activar Input Redirection en tu 3DS",
                scanning: "Buscando 3DS...",
                scan_found: "Encontradas: {n}",
                scan_none: "No se encontró ninguna 3DS en la red.",
                scan_error: "No se pudo buscar: {err}",
                found_ips: "IPs encontradas",
                check_error: "No se puede enviar a {target}: {err}",
                connected: "Conectado",
                disconnected: "Desconectado",
                packets: "Paquetes: ",
                errors: "Errores: ",
                double_click_hint: "  (doble clic centra)",
                touch_title: "Pantalla táctil (320×240)",
                contact_active: "toque ACTIVO",
                no_contact: "toque inactivo",
                l3_touch: "Mando: L3 (pulsar el stick izquierdo) activa o desactiva el toque en la pantalla táctil.",
                buttons_title: "Botones 3DS (abajo, botón del mando)",
                dpad_hint1: "Cruceta: pulsa una punta.",
                dpad_hint2: "Las esquinas dan diagonales.",
                dpad_pad: "Mando: D-pad",
                long_power: "P-LARGO",
                long_power_note: "P-LARGO = mantener POWER.",
                home_note: "HOME: si el botón Guide/Xbox no responde, usa C/Z o Select+Start.",
                status_title: "Paquete UDP enviado (20 bytes)",
                size: "Tamaño: ",
                help_title: "Mapeado de mandos",
                keyboard_title: "Teclado (ventana enfocada o teclado global activado)",
                keyboard_map: "A/B/X/Y: Z/X/C/V · L/R: Q/E · Select/Start: Shift-izq./Enter\n\
                               Cruceta: flechas · ZL/ZR: R/T · HOME: H · POWER: P · POWER largo: O\n\
                               Circle pad: A/D/W/S · C-stick: J/L/I/K · Touch: Espacio",
                connect_error: "No se pudo conectar con {target}: {err}",
                clone_error: "No se pudo clonar el socket: {err}",
            },
            Language::En => Self {
                title: "Input Redirection · 3DS / Luma3DS",
                by: "· By dmlan",
                intro: "Control the console with mouse, keyboard or gamepad. Packets are sent in real time.",
                ip_label: "3DS IP:",
                port_label: "Port:",
                hz_label: "Hz:",
                invert_y: "Invert Y",
                global_keyboard: "Global keyboard (no focus)",
                global_keyboard_note: "The gamepad already works without focus. Global keyboard works on Windows and Linux/X11; macOS asks permission and Wayland may fail. The mouse still needs the window in front.",
                global_keyboard_on: "Global keyboard: ON",
                global_keyboard_off: "Global keyboard: OFF",
                global_keyboard_error: "Global keyboard unavailable: {err}",
                controller: "Controller",
                layout_help: "Pick your controller brand; each button shows its match below.",
                language: "Language",
                connect: "🟢 Connect",
                disconnect: "🔴 Disconnect",
                search: "🔎 Find 3DS",
                ir_reminder: "Remember to enable Input Redirection on your 3DS",
                scanning: "Scanning for 3DS...",
                scan_found: "Found: {n}",
                scan_none: "No 3DS found on the network.",
                scan_error: "Scan failed: {err}",
                found_ips: "Found IPs",
                check_error: "Cannot send to {target}: {err}",
                connected: "Connected",
                disconnected: "Disconnected",
                packets: "Packets: ",
                errors: "Errors: ",
                double_click_hint: "  (double-click centers)",
                touch_title: "Touch screen (320×240)",
                contact_active: "touch ACTIVE",
                no_contact: "touch inactive",
                l3_touch: "Controller: L3 (press the left stick) turns touch on or off on the touch screen.",
                buttons_title: "3DS buttons (below: controller button)",
                dpad_hint1: "D-pad: press one tip.",
                dpad_hint2: "Corners give diagonals.",
                dpad_pad: "Controller: D-pad",
                long_power: "P-LONG",
                long_power_note: "P-LONG = hold POWER.",
                home_note: "HOME: if Guide/Xbox button does nothing, use C/Z or Select+Start.",
                status_title: "UDP packet sent (20 bytes)",
                size: "Size: ",
                help_title: "Control mappings",
                keyboard_title: "Keyboard (focused window or global keyboard on)",
                keyboard_map: "A/B/X/Y: Z/X/C/V · L/R: Q/E · Select/Start: LeftShift/Enter\n\
                               D-pad: arrows · ZL/ZR: R/T · HOME: H · POWER: P · POWER long: O\n\
                               Circle pad: A/D/W/S · C-stick: J/L/I/K · Touch: Space",
                connect_error: "Could not connect to {target}: {err}",
                clone_error: "Could not clone the socket: {err}",
            },
        }
    }
}
