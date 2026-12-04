# Manual básico de los comandos (ir3ds-cli)

Hecho por **dmlan**. Es la misma aplicación que la ventana, pero se usa desde una
terminal. Sirve para scripts, SSH o equipos sin escritorio. No abre ninguna ventana.

---

## 1. Preparar la 3DS

Igual que en la ventana:

1. Luma3DS actualizado.
2. **Rosalina → Miscellaneous options → Start InputRedirection**.
3. La 3DS y el PC en la misma red.
4. Anota la IP de la consola (por ejemplo `192.168.1.50`).

---

## 2. Ejecutar

**Windows** ( abre una terminal dentro de `entregables/windows` ):

```bat
ir3ds-cli.exe --ip 192.168.1.50
```

**Linux / Raspberry Pi:**

```bash
./ir3ds-cli --ip 192.168.1.50
```

Mientras está funcionando verás una línea con el estado. Pulsa **Ctrl + C** para salir.
Al salir se envía un paquete neutro y se sueltan todos los botones.

Si no pones la IP, el programa avisa y se cierra (salvo que uses `--dump-map`).

---

## 3. Opciones

| Opción | Para qué sirve | Por defecto |
|--------|----------------|-------------|
| `-i, --ip <IP>` | IP o nombre de la 3DS. Obligatorio para enviar. | — |
| `-p, --port <PORT>` | Puerto UDP de la consola. | `4950` |
| `-r, --rate <HZ>` | Paquetes por segundo. De `1` a `1000`. | `60` |
| `--no-keyboard` | No usar el teclado. | Teclado activo |
| `--no-gamepad` | No usar el mando. | Mando activo |
| `--touch-x <X>` | Posición X del punto táctil fijo. | `160` |
| `--touch-y <Y>` | Posición Y del punto táctil fijo. | `120` |
| `--invert-y` | Invierte arriba/abajo en los sticks del mando. | Desactivado |
| `--layout <NAME>` | `microsoft`, `nintendo` o `classic`. | `microsoft` |
| `--lang <es\|en>` | Idioma de los mensajes y del mapeado. | `es` |
| `--quiet` | No mostrar la línea de estado. | Desactivado |
| `--print-packets` | Mostrar los paquetes en hexadecimal cuando cambian. | Desactivado |
| `--duration <SEG>` | Salir solo tras N segundos. Útil para probar. | — |
| `--dump-map` | Mostrar el mapeado y salir. No necesita IP. | — |
| `-h, --help` | Ver toda la ayuda. | — |
| `-V, --version` | Ver la versión. | — |

Antes existía `--nintendo`. Sigue funcionando como alias de `--layout nintendo`.

---

## 4. Ejemplos útiles

```bash
# Uso normal
ir3ds-cli --ip 192.168.1.50

# Solo mando, a 125 Hz y sin texto en pantalla
ir3ds-cli --ip 192.168.1.50 --no-keyboard --rate 125 --quiet

# Mando Nintendo clásico y mensajes en inglés
ir3ds-cli --ip 192.168.1.50 --layout classic --lang en

# Ver el mapeado de teclado y mando sin conectar
ir3ds-cli --dump-map

# Ver el mapeado clásico en inglés
ir3ds-cli --dump-map --layout classic --lang en

# Ver los bytes que se envían
ir3ds-cli --ip 192.168.1.50 --print-packets

# Probar 3 segundos y salir
ir3ds-cli --ip 127.0.0.1 --duration 3
```

---

## 5. Teclado

El CLI captura el teclado de **todo el sistema**, así que funciona aunque otra
ventana esté delante. Si quieres desactivarlo, usa `--no-keyboard`.

| Acción | Tecla(s) |
|--------|----------|
| Circle pad | `W A S D` |
| C-stick | `I J K L` |
| Cruceta | Flechas |
| A / B / X / Y | `Z` / `X` / `C` / `V` |
| L / R | `Q` / `E` |
| ZL / ZR | `R` / `T` |
| Select / Start | `Shift izquierdo` / `Enter` |
| HOME / POWER / POWER largo | `H` / `P` / `O` |
| Tactil on/off | `Espacio` |

Se pueden mantener dos teclas para diagonales (`W + D`, por ejemplo).

---

## 6. Mando

Se detecta automáticamente. Elige la disposición con `--layout`:

| Acción | Microsoft (Xbox) | Nintendo (Switch) | Nintendo clásico |
|--------|------------------|-------------------|------------------|
| 3DS A | A (abajo) | A (derecha) | A (derecha) |
| 3DS B | B (derecha) | B (abajo) | B (abajo) |
| 3DS X | X (izquierda) | X (arriba) | X (arriba) |
| 3DS Y | Y (arriba) | Y (izquierda) | Y (izquierda) |
| L / R | LB / RB | L / R | L / R |
| ZL / ZR | LT / RT | ZL / ZR | ZL / ZR |
| Select / Start | Back / Start | − / + | Select / Start |
| HOME | Guide | Home | Home |
| Circle pad | Stick izquierdo | Stick izquierdo | Stick izquierdo |
| C-stick | Stick derecho | Stick derecho | Stick derecho |
| Toque on/off | L3 | L3 | L3 |
| POWER largo | R3 | R3 | R3 |

Si tu mando GameSir no envía el botón Guide/Xbox, usa **C**, **Z** o
**Select + Start** como HOME.

---

## 7. Pantalla táctil

En el CLI el punto táctil es fijo. Se pone con `--touch-x` y `--touch-y`
(el centro es `160,120`). Se activa y desactiva con **Espacio** o con **L3**.

**L3** significa pulsar el stick izquierdo hacia dentro, como un botón; no hace falta
moverlo. La línea de estado muestra `touch(x,y)` cuando el toque está activo o
`touch:--` cuando está apagado.

---

## 8. Prioridad de controles

- Para los analógicos: **mando > ratón > teclado**. En el CLI no hay ratón,
  así que es **mando > teclado**.
- Los botones de todas las fuentes se suman: puedes pulsar A con el teclado y
  B con el mando a la vez.

---

## 9. Problemas frecuentes

| Síntoma | Solución |
|---------|----------|
| Dice que falta la IP | Añade `--ip 192.168.1.50`. |
| No llega nada a la 3DS | Comprueba la IP, el puerto y que InputRedirection esté activo. |
| El teclado no responde | En macOS da permiso de Accesibilidad. En Linux/Wayland usa `--no-keyboard` y un mando. |
| El mando no responde | Comprueba que Windows lo vea en **Configuración → Bluetooth y dispositivos**. En Windows se usa XInput: enciende y empareja el mando, y si es 8BitDo/Switch Pro ponlo en modo XInput. |
| Los sticks van al revés | Añade `--invert-y`. |
| HOME no funciona | Usa `C`, `Z` o `Select + Start`. |
| Quieres ver la tabla sin conectar | `ir3ds-cli --dump-map`. |

La explicación de los 20 bytes del paquete está en `PROTOCOLO.md`.
