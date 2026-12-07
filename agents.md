# AGENTS.md

## Proyecto
- `ir3ds` (Rust stable, edition 2021, v0.2.2): cliente de Input Redirection para 3DS/Luma3DS (autor: **dmlan**). Repo: https://github.com/publidmlan/ir3ds
- Dos binarios: `ir3ds` (GUI, eframe/egui) e `ir3ds-cli` (CLI). Núcleo compartido en `src/lib.rs`.
- Protocolo: UDP binario de 20 bytes al puerto 4950 (`src/protocol.rs`). Luma no responde al UDP; “sin respuesta” puede ser normal al comprobar conexión.

## Mapa rápido
- `src/main.rs` GUI; `src/bin/ir3ds-cli.rs` CLI.
- `src/input.rs`: estado con `Atomic*` (sin locks en ruta de envío). Prioridad ejes: mando > GUI > teclado; botones se combinan por origen.
- `src/sender.rs`: hilo UDP a Hz fijo (default 60); al salir envía frame neutro.
- `src/gamepad.rs`: gilrs; en Windows backend **XInput** (no WGI), ver `Cargo.toml` target cfg.
- `src/keyboard.rs`: captura global (rdev). `src/egui_input.rs`: teclado con foco GUI.
- `src/discovery.rs`: “Buscar 3DS” debe mostrar solo candidatos Nintendo/ARP válidos (no toda la LAN).
- `src/i18n.rs`: ES/EN. Docs: `README.md`, `MANUAL_GUI.md`, `MANUAL_CLI.md`, `PROTOCOLO.md`.

## Comandos (verificados)
- `cargo fmt --all`
- `cargo check --all-targets`
- `cargo test --all-targets`
- `cargo clippy --all-targets -- -D warnings`
- `cargo build --release --bin ir3ds --bin ir3ds-cli`
- Test único: `cargo test idle_packet_matches_luma_defaults` (o cualquier nombre de test).
- GUI screenshot debug: `EFRAME_SCREENSHOT_TO=ruta.png cargo run --release --features screenshot --bin ir3ds`
- CI ref: `.github/workflows/ci.yml` (tests + clippy `-D warnings` + build release en Linux/Windows/macOS; instala deps Linux GUI/mando).

## Gotchas
- Windows GNU/WinLibs: anteponer al `PATH` antes de compilar: `C:\Users\David\AppData\Local\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin`. `.cargo/config.toml` añade `native-libs/` para la import lib de `shlwapi` (webbrowser/eframe).
- Linux CLI usa captura global de teclado (rdev): requiere X11/XTest (`libx11`/`libxtst`); en Wayland/headless puede no funcionar. GUI funciona en X11/Wayland.
- Raspberry Pi: `aarch64`=64 bits; `armv7l`=ARMv7 32 bits; `armv6l`=Pi 1/Zero (ARMv6). Los builds ARMv7 no corren en ARMv6 (`Illegal instruction`); un binario ARMv6 cross-linkeado contra syslibs ARMv7 puede hacer segfault. Para Pi 1/Zero fiable: compilar en la propia Pi. `entregables/raspberrypi1/configurar.sh` configura/lanza el CLI.
- Comportamiento a preservar: aviso visible “Recuerda activar Input Redirection en tu 3DS”; L3 (pulsar stick izq.) activa/desactiva toque táctil (no mueve stick); HOME alternativo GameSir: `C`, `Z` o `Select+Start`; disposiciones mando Microsoft/Nintendo/Nintendo clásico.

## Restricciones
- No subir/publicar la opción experimental NTR-HR/BootNTR.
- No commitear binarios/tarballs de `entregables/` (ignorados por `.gitignore`); se publican en GitHub Releases. Sí se versionan docs/scripts como `entregables/LEEME.md` y `entregables/raspberrypi1/configurar.sh`.
- `.github/` está ignorado localmente (token sin scope `workflow`); no commitear salvo petición explícita.
- No hacer commit/push salvo petición explícita. Mantener cambios pequeños y compatibles con Rust stable. Responder en español.