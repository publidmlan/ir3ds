# AGENTS.md

## Qué es este proyecto

**ir3ds** es un cliente multiplataforma de **Input Redirection** para **3DS con Luma3DS** (por dmlan).

- Envía el estado de controles a la consola por **UDP** en paquetes binarios de **20 bytes** al puerto **4950**.
- Incluye dos ejecutables:
  - `ir3ds`: GUI (egui/eframe).
  - `ir3ds-cli`: CLI.
- Lenguaje: **Rust** (stable). Funciona en **Windows, Linux y macOS**; también hay builds para **Raspberry Pi**.

Repositorio: https://github.com/publidmlan/ir3ds

## Estructura importante

- `src/main.rs`: GUI.
- `src/bin/ir3ds-cli.rs`: CLI.
- `src/lib.rs`: núcleo compartido.
- `src/protocol.rs`: formato del paquete UDP de 20 bytes (compatible con Luma3DS InputRedirection).
- `src/input.rs`: estado compartido con atómicos (`Atomic*`), sin locks en la ruta de envío.
- `src/sender.rs`: hilo de envío UDP a frecuencia fija (por defecto 60 Hz); envía frame neutro al salir.
- `src/gamepad.rs`: mando con `gilrs` (XInput en Windows).
- `src/keyboard.rs`: teclado global (`rdev`) para CLI/GUI opcional.
- `src/egui_input.rs`: teclado cuando la ventana GUI tiene foco.
- `src/discovery.rs`: búsqueda de 3DS en LAN (solo candidatos Nintendo/ARP válidos).
- `src/i18n.rs`: textos ES/EN.
- `MANUAL_GUI.md`, `MANUAL_CLI.md`, `README.md`: documentación.
- `entregables/`: binarios/paquetes para Releases (los binarios no se versionan en git).

## Comandos de desarrollo

```bash
cargo fmt --all
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release --bin ir3ds --bin ir3ds-cli
```

En Windows con WinLibs, anteponer al PATH:

```powershell
$env:PATH = 'C:\Users\David\AppData\Local\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin;' + $env:PATH
```

## Detalles de comportamiento

- Antes de conectar, la GUI comprueba IP/puerto; Luma no responde UDP, así que “no respuesta” puede ser normal.
- “Buscar 3DS” debe mostrar solo IPs válidas/Nintendo, no toda la LAN.
- Aviso visible: “Recuerda activar Input Redirection en tu 3DS”.
- L3 (pulsar stick izquierdo) activa/desactiva el toque táctil; no mueve el stick.
- Disposiciones de mando: Microsoft (Xbox), Nintendo (Switch), Nintendo clásico.
- HOME alternativo para GameSir: `C`, `Z` o `Select+Start`.
- Linux: la captura global de teclado usa `rdev` y puede requerir X11/libXtst; en Wayland puede no funcionar.
- Raspberry Pi:
  - `aarch64`: Pi 64 bits.
  - `armv7l`: Pi 32 bits (ARMv7).
  - `armv6l`: Pi 1/Zero (ARMv6), build específico; en `entregables/raspberrypi1` hay `configurar.sh`.

## Restricciones / decisiones

- No subir ni publicar la opción experimental NTR-HR/BootNTR.
- No commitear binarios (`.exe`, binarios Linux/Pi, `.tar.gz`) salvo que se pida explícitamente; se publican en GitHub Releases.
- Mantener cambios pequeños y compatibles con Rust stable.
- Autor visible en la app/docs: **Por dmlan**.
- Responder al usuario en español cuando el proyecto/contexto lo pide.