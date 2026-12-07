# Programas ya compilados

Versión **0.2.2**. Novedades:

- Corregido el **eje Y del mando en Windows**: empujar hacia arriba ya mueve el
  circle pad hacia arriba. Ya no hace falta marcar **Invertir Y**.
- En Windows el mando usa **XInput**: funciona en la ventana y en el CLI, también
  cuando la ventana no tiene el foco.
- **L3** (pulsar el stick izquierdo hacia dentro) activa o desactiva el toque en la
  pantalla táctil.
- **🔎 Buscar 3DS** ya no muestra toda la LAN: solo equipos con MAC de Nintendo.
- Aviso **Recuerda activar Input Redirection en tu 3DS** siempre visible.
- La ventana se ajusta a pantallas pequeñas (portátiles de 13") manteniendo la
  misma distribución; si hace falta, se desplaza en vertical.

Carpetas:

- `windows/ir3ds.exe` → la ventana (GUI). Doble clic.
- `windows/ir3ds-cli.exe` → el modo línea de comandos.
- `linux/ir3ds-linux.tar.gz` → los dos programas de Linux con permisos ya puestos.
- `linux/ir3ds` y `linux/ir3ds-cli` → los mismos archivos sueltos.
- `raspberry-pi-64/` → para Raspberry Pi con sistema de **64 bits** (Pi 3/4/5 con Raspberry Pi OS 64 bits).
- `raspberry-pi-32/` → para Raspberry Pi con sistema de **32 bits** (Pi 2/3/Zero 2 W y Raspberry Pi OS 32 bits, ARMv7).
- `raspberrypi1/` → para **Raspberry Pi 1 / Pi Zero (ARMv6, `armv6l`)**. Incluye `configurar.sh`.

Manuales en esta misma carpeta:

- `MANUAL_GUI.md` → cómo usar la ventana.
- `MANUAL_CLI.md` → cómo usar los comandos.

## Usar en Linux

1. Copia `ir3ds-linux.tar.gz` a tu Linux.
2. Abre una terminal en esa carpeta y escribe:

```bash
tar xzf ir3ds-linux.tar.gz
chmod +x ir3ds ir3ds-cli
./ir3ds
```

Si usaste los archivos sueltos, salta el paso del `tar`.

El mando y la ventana necesitan estas librerías (ya vienen en casi todas las distros; si falta algo, instálalas):

```bash
sudo apt install libudev1 libx11-6 libxcb1 libwayland-client0 libxkbcommon0 libgl1
```

El CLI:

```bash
./ir3ds-cli --ip 192.168.1.50
```

## Raspberry Pi

Elige la carpeta según tu sistema:

- `raspberry-pi-64/ir3ds-pi64.tar.gz` si tu Pi usa **64 bits**.
- `raspberry-pi-32/ir3ds-pi32.tar.gz` si usa **32 bits** (ARMv7).
- `raspberrypi1/ir3ds-pi1.tar.gz` si es **Raspberry Pi 1 o Pi Zero (ARMv6, `armv6l`)**.

Para saberlo, escribe en la Pi:

```bash
uname -m
```

Si dice `aarch64` → 64 bits. Si dice `armv7l` → 32 bits ARMv7. Si dice `armv6l` → Pi 1/Zero.

### Pi 2/3/4/Zero 2 (64 o 32 bits)

```bash
tar xzf ir3ds-pi64.tar.gz     # o ir3ds-pi32.tar.gz
./ir3ds
```

Si van sueltos: `chmod +x ir3ds ir3ds-cli`.

### Pi 1 / Pi Zero (ARMv6)

```bash
tar xzf ir3ds-pi1.tar.gz
cd raspberrypi1
chmod +x ir3ds-cli configurar.sh
./configurar.sh
```

`configurar.sh` te pregunta la IP de la 3DS, puerto, Hz, mando e idioma, guarda la configuración en `ir3ds-cli.conf` y lanza `ir3ds-cli`. La próxima vez puedes volver a ejecutarlo o editar ese archivo.

En la Pi 1/Zero puede hacer falta instalar:

```bash
sudo apt install libx11-6 libxtst6
```

## Mando e idioma (novedades)

La ventana muestra **Por dmlan** junto al título y tiene un selector **Idioma**:
**Español** (por defecto) o **English**. Todos los textos cambian al instante.

En la ventana hay un selector **Mando** con tres opciones:

- **Microsoft (Xbox)**: abajo A, derecha B, arriba Y, izquierda X.
- **Nintendo (Switch)**: abajo B, derecha A, arriba X, izquierda Y.
- **Nintendo clásico**: igual que Switch, pero con Select/Start, L/R y ZL/ZR.

Debajo de cada botón de la 3DS se indica qué botón del mando lo pulsa. El cambio se
aplica al momento. En el CLI se usa `--layout microsoft|nintendo|classic` y
`--lang es|en` (y `ir3ds-cli --dump-map --layout classic --lang en` para ver la tabla).

Si tu mando GameSir es estilo Xbox y su botón **Home/Guide** no hace nada, pulsa
**C**, **Z** o **Select + Start**: los tres sirven como HOME.

Marca **Teclado global (sin foco)** para que las teclas funcionen aunque otra ventana
esté delante. El mando ya funciona sin foco; el ratón necesita la ventana de la app.
En macOS puede pedir permiso y en Wayland puede no funcionar.

## Windows

Doble clic en `ir3ds.exe`. No hay que instalar nada.

## macOS

No puedo generar el de macOS desde esta máquina: hace falta una Mac. El proyecto ya trae un archivo `.github/workflows/ci.yml` que lo compila automáticamente en GitHub Actions (sistema `macos-latest`). Subiendo el proyecto a GitHub se descarga el ejecutable de macOS desde allí (artifacts `ir3ds-gui-macos-latest` e `ir3ds-cli-macos-latest`).
