# Protocolo de Input Redirection de Luma3DS

El cliente envía **datagramas UDP de exactamente 20 bytes** al puerto **4950** de la 3DS.
No hay handshake ni cabecera mágica: Rosalina lee el datagrama y copia los campos directamente
en la memoria compartida de `hid` y `ir:user`.

Fuente primaria: [`sysmodules/rosalina/source/input_redirection.c`](https://github.com/LumaTeam/Luma3DS/blob/master/sysmodules/rosalina/source/input_redirection.c).
Los clientes de referencia contrastados son [TuxSH/InputRedirectionClient-Qt](https://github.com/TuxSH/InputRedirectionClient-Qt)
y [paulhbarker/input-redirection](https://github.com/paulhbarker/input-redirection).

Tanto la GUI (`ir3ds`) como el CLI (`ir3ds-cli`) usan exactamente este mismo
codificador. Las fuentes de entrada (teclado, mando y, en la GUI, ratón) solo
llenan un estado abstracto; el emisor UDP lo convierte a estos 20 bytes a frecuencia
fija, sin depender de la frecuencia de repintado de la ventana.

## Estructura del paquete (little-endian)

| Offset | Tipo | Significado | Valor neutro |
|--------|------|-------------|--------------|
| 0  | `u32` | Botones HID, **activos a 0** (bit 0 = A … bit 11 = Y) | `0x00000FFF` |
| 4  | `u32` | Pantalla táctil | `0x02000000` (sin contacto) |
| 8  | `u32` | Circle pad: `(y << 12) \\| x`, 12 bits por eje | `0x007FF7FF` (x=y=0x7FF) |
| 12 | `u32` | IR: `(cy << 24) \\| (cx << 16) \\| (ZL/ZR << 8) \\| 0x81` | `0x80800081` |
| 16 | `u32` | Botones especiales: bit 0 HOME, bit 1 POWER, bit 2 POWER largo | `0x00000000` |

Luma acepta paquetes de 12 bytes (solo HID+touch+circle pad), pero **solo procesa el
C-stick/ZL/ZR y los botones HOME/POWER si el datagrama tiene 20 bytes**. Por eso este
cliente siempre envía los 20.

### Botones HID (offset 0)

| Bit | Botón | Bit | Botón |
|-----|-------|-----|-------|
| 0 | A | 6 | Up |
| 1 | B | 7 | Down |
| 2 | Select | 8 | R |
| 3 | Start | 9 | L |
| 4 | Right | 10 | X |
| 5 | Left | 11 | Y |

Un bit a `0` significa **pulsado**. Ejemplo: A + X pulsados → `0xFFF & !(0x001 | 0x400) = 0xBFE`.

### Pantalla táctil (offset 4)

- Sin contacto: bit 25 a `1` → `0x02000000`.
- Con contacto: bit 24 a `1`, `y` de 12 bits en los bits 12..23 y `x` de 12 bits en 0..11:
  `(1 << 24) | (y << 12) | x`.
- Las coordenadas de pantalla (320×240) se escalan a 12 bits:
  `x_raw = x_px * 0xFFF / 320`, `y_raw = y_px * 0xFFF / 240`.

### Circle pad (offset 8)

Dos campos de 12 bits. El centro es `0x7FF` y el recorrido típico es `±0x5D0`
(valor usado por los clientes de referencia), limitado a `0x000..0xFFF`:

```text
x_raw = clamp(round(0x800 + vx * 0x5D0), 0, 0xFFF)   // vx en -1.0..=1.0
y_raw = clamp(round(0x800 + vy * 0x5D0), 0, 0xFFF)
```

### IR: C-stick, ZL y ZR (offset 12)

```
byte0 = 0x81                    // bit fijo
byte1 = (ZR << 1) | (ZL << 2)   // botones IR
byte2 = cx                      // 0x00..0xFF, centro 0x80
byte3 = cy                      // 0x00..0xFF, centro 0x80
```

El C-stick está girado 45° respecto al stick físico; la conversión usada por
Luma/Qt es:

```text
cx = clamp(round(0x80 + (rx + ry) / sqrt(2) * 0x7F), 0, 0xFF)
cy = clamp(round(0x80 + (ry - rx) / sqrt(2) * 0x7F), 0, 0xFF)
```

Si no hay movimiento ni ZL/ZR, se envía directamente `0x80800081`.

### Botones especiales (offset 16)

| Bit | Efecto en la 3DS |
|-----|------------------|
| 0 | HOME pulsado (publica el evento `0x204`) |
| 1 | POWER pulsado (evento `0x202`) |
| 2 | POWER mantenido (evento `0x203`) |

## Consideraciones de latencia

- Luma hace `socPoll(..., 10 ms)` y lee **un** datagrama por iteración. Enviar a
  más de 100 Hz (por debajo de 10 ms) deja varios paquetes en la cola y el más
  reciente es el que se aplica; por defecto se envían **60 Hz**, suficiente para
  notar el movimiento sin cargar la red.
- El socket UDP se usa en modo *connected* (`connect()`): evita resolver la IP
  en cada envío y permite `send()` en lugar de `send_to()`.
- El estado de entrada se guarda en atómicos (`Relaxed`), sin mutex en la ruta
  de envío. El hilo emisor solo hace `snapshot()` + `encode()` + `send()`.
- Los eventos de teclado/mando se procesan en sus propios hilos, de modo que un
  bloqueo del backend de entrada no retrasa los paquetes.
