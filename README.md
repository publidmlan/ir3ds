# ir3ds

Cliente multiplataforma (Windows, Linux y macOS) del **Input Redirection** de Luma3DS,
escrito en Rust. Envía paquetes UDP binarios de 20 bytes al puerto 4950 de la consola
para controlarla con **ratón, teclado y/o mando**, con latencia mínima.

El proyecto produce dos ejecutables:

| Binario | Qué es |
|---------|--------|
| `ir3ds` | **Interfaz gráfica** intuitiva: botones, sticks y pantalla táctil visuales. |
| `ir3ds-cli` | CLI de siempre, para scripts, SSH o entornos sin escritorio. |

Ambos comparten el mismo núcleo (`src/lib.rs`): protocolo, entradas y emisor UDP.

**Manuales básicos:**
- [Manual de la ventana (GUI)](MANUAL_GUI.md)
- [Manual de los comandos (CLI)](MANUAL_CLI.md)

Hecho por **dmlan**. La interfaz está en **español e inglés** (español por defecto);
el idioma se cambia en la ventana o con `--lang en` en el CLI.

- Envío en un hilo propio a 60 Hz por defecto (configurable 30..=1000 en la GUI, 1..=1000 en el CLI); la GUI solo repinta para actualizar el estado.
- Estado compartido con atómicos: sin locks en la ruta de envío.
- Protocolo completo: botones, circle pad, pantalla táctil, C-stick, ZL/ZR, HOME/POWER.
- Varias fuentes a la vez: mando > GUI (ratón) > teclado para los analógicos; los botones se combinan.

## Preparación en la 3DS

1. Luma3DS actualizado con Rosalina.
2. En el menú de Rosalina: **Miscellaneous options → Start InputRedirection**.
3. La 3DS y el PC deben estar en la misma red. Anota la IP de la consola
   (Rosalina la muestra en el menú o puedes verla en tu router).

> El cliente no arranca el servicio en la consola: solo envía paquetes a una
> sesión de Input Redirection ya iniciada.

## Comprobar la conexión y buscar la 3DS

Antes de enviar el primer paquete, la ventana comprueba la IP y el puerto:

- Si el equipo rechaza el puerto (cerrado o inalcanzable), avisa y no conecta.
- Si no hay respuesta (lo normal en Luma, que no contesta), lo da por disponible
  y empieza a enviar.
- En la red local, además, confirma con la tabla ARP que el equipo está encendido.

El botón **🔎 Buscar 3DS** rastrea la red local (`/24`) buscando el puerto indicado
(por defecto `4950`) y rellena la IP con la primera que encuentre. Si hay varias,
aparece una lista **IPs encontradas** para elegir. Durante la búsqueda se muestra el
aviso **Recuerda activar Input Redirection en tu 3DS**.

Como Luma no responde a los paquetes UDP, la búsqueda no puede preguntar “¿está
abierto?”. Para no listar toda la LAN, descarta los equipos que rechazan el puerto y
solo muestra los que ARP identifica como **Nintendo** (3DS, Wii U o Switch). Si tu
3DS no aparece, revisa que esté encendida, en la misma red y con Input Redirection
activo; también puede ayudar borrar la caché ARP o reiniciar el router si la red usa
un repetidor con MAC propia.

## Compilación

```bash
# Requisito: Rust stable (rustup)
cargo build --release
# Binarios: target/release/ir3ds (GUI) y target/release/ir3ds-cli (CLI)
# En Windows: target/release/ir3ds.exe e ir3ds-cli.exe
```

Dependencias del sistema:

| Sistema | Paquetes necesarios |
|---------|--------------------|
| Windows | Toolchain MSVC o GNU de Rust (funciona con cualquiera de los dos). |
| Debian/Ubuntu | `sudo apt install libudev-dev libx11-dev libwayland-dev libxkbcommon-dev` |
| Fedora | `sudo dnf install systemd-devel libX11-devel wayland-devel libxkbcommon-devel` |
| macOS | No requiere permisos especiales: la GUI lee el teclado de la propia ventana (no captura global). |

En Linux, la GUI funciona tanto en X11 como en Wayland. El **CLI** usa captura global
de teclado (`rdev`): en Wayland puede no estar disponible; usa `--no-keyboard` con un
mando o ejecútalo bajo XWayland. En macOS el CLI necesita dar permiso de
**Accesibilidad** al binario; la GUI no.

## Interfaz gráfica (`ir3ds`)

```bash
cargo run --release --bin ir3ds
```

Sin argumentos: escribe la IP de la 3DS y pulsa **🟢 Conectar**. El título muestra
**Por dmlan**. La barra superior tiene puerto, frecuencia (Hz), invertir Y, los
selectores **Idioma** y **Mando**, **🔴 Desconectar** y **🔎 Buscar 3DS**.

La ventana se ajusta al monitor al abrirse. En pantallas pequeñas, como un portátil
de 13", activa un modo compacto con los mismos paneles en el mismo orden; si el
contenido aún no cabe, aparece una barra de desplazamiento vertical. Debajo:

- **Circle pad / C-stick**: arrastra el círculo con el ratón. El stick vuelve al centro al soltar (doble clic también lo centra).
- **Botones**: mantén pulsado con el ratón el botón deseado (A, B, X, Y, L, R, ZL, ZR, START, SELECT, HOME, POWER). Debajo de cada nombre se indica qué botón del mando lo controla según la disposición elegida.
- **Cruceta**: dibujada en forma de "+". Pulsa una punta para una dirección o una esquina para una diagonal.
- **Pantalla táctil (320×240)**: son las dimensiones reales de la pantalla de la 3DS (320 píxeles de ancho × 240 de alto). El rectángulo de la app es una copia reducida: donde pongas el ratón, la consola recibe ese mismo punto. El contacto está activo solo mientras el ratón está pulsado; el punto se muestra en rojo.
- **P-LARGO**: equivale a mantener pulsado el botón de encendido (POWER) de la 3DS. Se usa para acciones "largas", como apagar la consola.
- **Panel de estado**: hexadecimal de los 20 bytes que se envían, valores de HID/cpad/cstick y contadores de paquetes y errores.
- **Mapeado de mandos** desplegable al final: teclado (con la ventana enfocada, sin captura global) y tabla completa del mando según la disposición elegida.

El selector **Mando** permite elegir entre **Microsoft (Xbox)**, **Nintendo (Switch)** y
**Nintendo clásico**. Al cambiarlo, los botones de cara se intercambian
para que la letra impresa en tu mando haga siempre lo mismo en la 3DS (A→A, B→B, X→X,
Y→Y). El cambio se aplica al instante, sin reiniciar ni desconectar. El selector
**Idioma** cambia todos los textos entre **Español** y **English** al instante.

Si tu mando es tipo Xbox y el botón **Guide/Xbox Home** no hace nada (Windows no lo
expone en muchos mandos GameSir), usa como HOME el botón extra **C** o **Z** de tu
mando, o pulsa **Select + Start** a la vez. Las tres opciones funcionan en cualquier
disposición.

El mando se detecta automáticamente (conecta uno y pulsa un botón). Si ratón y mando
mueven el mismo analógico, gana el mando; los botones de todas las fuentes se suman.

En **Windows** se usa **XInput**, que funciona también en el CLI y sin que la ventana
tenga el foco. Si el mando no aparece, comprueba que está encendido y emparejado, y
ponlo en **modo XInput** si es un 8BitDo, Switch Pro o similar que lo permita.

La casilla **Teclado global (sin foco)** permite seguir usando el teclado aunque otra
ventana esté delante. El mando ya funciona siempre sin foco; el ratón sí necesita la
ventana de la app. El teclado global funciona en Windows y Linux/X11; en macOS pide
permiso de Accesibilidad y en Wayland puede no funcionar.

Cuando se pulsa **Desconectar** (o se cierra la ventana) se detiene el emisor, se
liberan los botones y se envía un frame neutro para que la consola no se quede "pegada".

## Línea de comandos (`ir3ds-cli`)

```bash
# Uso básico
cargo run --release --bin ir3ds-cli -- --ip 192.168.1.50

# Solo mando, 125 Hz, ocultar el estado
ir3ds-cli -i 192.168.1.50 --no-keyboard --rate 125 --quiet

# Ver los bytes que se envían (depuración)
ir3ds-cli -i 192.168.1.50 --print-packets

# Ver el mapeado de controles (en inglés y con disposición clásica)
ir3ds-cli --dump-map --lang en --layout classic

# Prueba automática de 3 segundos
ir3ds-cli -i 127.0.0.1 --duration 3
```

Opciones principales:

| Opción | Descripción |
|--------|-------------|
| `-i, --ip <IP>` | IP o hostname de la 3DS (obligatorio salvo `--dump-map`) |
| `-p, --port <PORT>` | Puerto UDP, por defecto `4950` |
| `-r, --rate <HZ>` | Paquetes por segundo, `1..=1000`, por defecto `60` |
| `--no-keyboard` / `--no-gamepad` | Desactiva una de las fuentes de entrada |
| `--touch-x`, `--touch-y` | Punto táctil fijo (por defecto centro: 160,120) |
| `--invert-y` | Invierte el eje Y de los sticks del mando |
| `--layout <NAME>` | `microsoft` (por defecto), `nintendo` o `classic` |
| `--lang <es|en>` | Idioma de los mensajes; por defecto `es` |
| `--nintendo` | Alias antiguo de `--layout nintendo` |
| `--print-packets` | Muestra en hexadecimal los paquetes al cambiar |
| `--quiet` | Sin línea de estado |
| `--duration <SEG>` | Sale tras N segundos, enviando un frame neutro |

Al salir (Ctrl+C) se envía un último paquete neutro para soltar todos los botones.

## Controles por defecto

### Teclado (posiciones físicas QWERTY)

| Acción | Tecla | Acción | Tecla |
|--------|-------|--------|-------|
| Circle pad | `W A S D` | C-stick | `I J K L` |
| D-pad | Flechas | A B X Y | `Z X C V` |
| L / R | `Q` / `E` | ZL / ZR | `R` / `T` |
| Select / Start | `ShiftIzq` / `Enter` | Touch on/off | `Espacio` |
| Home / Power / Power+ | `H` / `P` / `O` | | |

Se admiten varias direcciones a la vez (p. ej. `W+D` para el diagonal). En la GUI
el teclado solo actúa cuando la ventana tiene el foco y no se está escribiendo en un
campo de texto; en el CLI es captura global.

### Mando

Elige la marca de tu mando en la GUI (**Mando**) o con `--layout` en el CLI.
La letra impresa en el mando siempre corresponde al mismo botón de la 3DS;
lo que cambia es su posición física.

**Microsoft (Xbox)** — por defecto:

| 3DS | Mando | 3DS | Mando |
|-----|-------|-----|-------|
| A | A (abajo) | B | B (derecha) |
| X | X (izquierda) | Y | Y (arriba) |
| L / R | LB / RB | ZL / ZR | LT / RT |
| Select / Start | Back / Start | Home | Guide |
| Circle pad | Stick izq. | C-stick | Stick der. |
| Touch on/off | L3 | POWER (largo) | R3 |

**Nintendo (Switch)** — con `--layout nintendo`:

| 3DS | Mando | 3DS | Mando |
|-----|-------|-----|-------|
| A | A (derecha) | B | B (abajo) |
| X | X (arriba) | Y | Y (izquierda) |
| L / R | L / R | ZL / ZR | ZL / ZR |
| Select / Start | − / + | Home | Home |
| Circle pad | Stick izq. | C-stick | Stick der. |
| Touch on/off | L3 | POWER (largo) | R3 |

**Nintendo clásico** — con `--layout classic`: igual que Switch en los
botones de cara (A derecha, B abajo, X arriba, Y izquierda), pero con los nombres
clásicos **L/R**, **ZL/ZR** y **Select/Start**:

| 3DS | Mando | 3DS | Mando |
|-----|-------|-----|-------|
| A | A (derecha) | B | B (abajo) |
| X | X (arriba) | Y | Y (izquierda) |
| L / R | L / R | ZL / ZR | ZL / ZR |
| Select / Start | Select / Start | Home | Home |
| Circle pad | Stick izq. | C-stick | Stick der. |
| Touch on/off | L3 | POWER (largo) | R3 |

**L3** significa pulsar el stick izquierdo hacia dentro, como si fuera un botón. No
mueve el stick: enciende o apaga el toque en la pantalla táctil.

En cualquiera de las tres disposiciones, HOME también responde a **C**, **Z** y
**Select + Start**. Es la alternativa para mandos GameSir estilo Xbox cuyo botón
Guide/Xbox Home el sistema no envía.

En el CLI, el punto táctil es fijo y se configura con `--touch-x` / `--touch-y`; se
activa y desactiva con Espacio o L3. En la GUI, el ratón mueve el punto libremente
por la pantalla dibujada: el toque dura mientras mantienes el botón del ratón
pulsado, y L3 lo deja encendido o apagado sin tocarlo.

## Detalles del protocolo

La estructura de los 20 bytes, las fórmulas de conversión de analógicos y las
referencias al código de Luma están en [PROTOCOLO.md](PROTOCOLO.md).

## Pruebas

```bash
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
```

Los tests unitarios comprueban que el paquete neutro coincide con los valores por
defecto de Luma, que los botones son activos a 0, el empaquetado de touch, circle
pad, C-stick, ZL/ZR, botones especiales y la prioridad entre fuentes de entrada.

## Licencia

MIT / Apache-2.0. No afiliado a Nintendo ni al equipo de Luma3DS.
