# Manual básico de la ventana (ir3ds)

Hecho por **dmlan**. Este programa controla una 3DS con Luma3DS desde el PC usando
ratón, teclado o mando. Envía los movimientos por red (UDP) en tiempo real.

---

## 1. Preparar la 3DS

1. Ten Luma3DS actualizado.
2. En la consola entra en **Rosalina → Miscellaneous options → Start InputRedirection**.
3. La 3DS y el PC deben estar en la misma Wi-Fi.
4. Anota la IP que aparece en la 3DS (por ejemplo `192.168.1.50`).

El programa no inicia el servicio en la consola: solo envía datos a una sesión
que ya esté abierta en la 3DS.

---

## 2. Abrir la ventana

- **Windows:** doble clic en `entregables/windows/ir3ds.exe`.
- **Linux:** descomprime `ir3ds-linux.tar.gz` y ejecuta `./ir3ds`.
- **Raspberry Pi:** usa la carpeta `raspberry-pi-64` o `raspberry-pi-32` según tu sistema.

No hace falta instalar Rust ni nada más en Windows.

La ventana se ajusta al tamaño del monitor al abrirse. En portátiles de 13" o
pantallas pequeñas se activa un modo compacto que mantiene la misma distribución;
si el contenido no cabe, aparece una barra de desplazamiento vertical.

---

## 3. Conectar con la consola

Arriba de la ventana verás:

| Campo | Qué poner |
|-------|-----------|
| **IP de la 3DS** | La IP de la consola, por ejemplo `192.168.1.50`. |
| **Puerto** | `4950` (el que usa Luma por defecto). |
| **Hz** | Veces por segundo que se envían datos. Por defecto `60`. Más alto = más respuesta, más red. |
| **Invertir Y** | Marca esto si los sticks van al revés de arriba/abajo. |

Pulsa **🟢 Conectar**. Antes de enviar nada, el programa comprueba la IP y el puerto:

- Si el puerto está cerrado o el equipo no está en la red, avisa y no conecta.
- Si el equipo no contesta (lo normal, porque Luma no responde), empieza a enviar.
- Si todo va bien, el texto cambia a **Conectado** y suben los contadores de paquetes.

### Buscar la 3DS automáticamente

Pulsa **🔎 Buscar 3DS**. El programa rastrea tu red local buscando el puerto indicado
(por defecto `4950`) y pone la IP encontrada en el campo. Si hay varias, aparece
**IPs encontradas** para elegir la correcta.

La búsqueda no lista toda la LAN: descarta los equipos que rechazan el puerto y exige
que la MAC sea de **Nintendo**. Luma no contesta a los paquetes UDP, así que no existe
una forma de confirmar el puerto al 100 %; esta comprobación evita los falsos positivos
de móviles, PCs y routers. Si tu 3DS no aparece, comprueba que está encendida, en la
misma red y con Input Redirection activo.

Junto al botón siempre está el aviso **Recuerda activar Input Redirection en tu 3DS**.
Sin ese servicio activo en la consola no funcionará ninguna búsqueda ni conexión.

Pulsa **🔴 Desconectar** cuando termines. El programa suelta todos los botones y envía
un paquete neutro para que la 3DS no se quede “pegada”.

---

## 4. Idioma, mando y teclado sin foco

- **Idioma:** elige **Español** o **English**. Todos los textos cambian al momento.
  El programa empieza siempre en español.
- **Mando:** elige una de estas tres opciones:
  - **Microsoft (Xbox)**: A abajo, B derecha, X izquierda, Y arriba.
  - **Nintendo (Switch)**: B abajo, A derecha, X arriba, Y izquierda.
  - **Nintendo clásico**: igual que Switch, pero con Select/Start, L/R y ZL/ZR.

Debajo de cada botón de la 3DS se indica qué botón de tu mando lo pulsa.
Puedes cambiar de disposición con el programa abierto; no hay que reiniciar.

### Teclado global (sin foco)

Marca **Teclado global (sin foco)** para que las teclas sigan funcionando aunque
estés escribiendo en otra ventana. Al lado verás **Teclado global: ACTIVO**.
Si algo falla, aparecerá un texto rojo con el motivo.

- El **mando** funciona aunque la ventana no esté activa.
- El **teclado** funciona sin foco solo con esa casilla marcada.
- El **ratón** sí necesita tener la ventana de ir3ds delante.

Si usas macOS puede pedir permiso de Accesibilidad. En Linux con Wayland puede
no funcionar; usa X11 si necesitas esta opción.

---

## 5. Controles con el ratón

| Zona | Qué hacer |
|------|-----------|
| **Circle pad** | Arrastra el círculo. Se mueve como el stick real y vuelve al centro al soltar. Doble clic lo centra. |
| **C-stick** | Igual que el circle pad, pero mueve el stick derecho de la 3DS. |
| **Pantalla táctil** | Pulsa y arrastra dentro del rectángulo. El punto se pone rojo mientras tocas. |
| **Botones A/B/X/Y/L/R/ZL/ZR/START/SELECT/HOME/POWER** | Mantén pulsado el botón con el ratón. |
| **Cruceta** | Pulsa una de las cuatro puntas del “+”. Las esquinas hacen diagonales. |
| **P-LARGO** | Mantén pulsado para simular mantener el botón de encendido de la 3DS. |

Si mueves un analógico con ratón y mando a la vez, gana el **mando**.
Los botones de ratón, teclado y mando se suman.

---

## 6. Controles con el teclado

Con la ventana enfocada (o con el teclado global activado):

| Acción | Tecla(s) |
|--------|----------|
| Circle pad | `W A S D` |
| C-stick | `I J K L` |
| Cruceta | Flechas del teclado |
| A / B / X / Y | `Z` / `X` / `C` / `V` |
| L / R | `Q` / `E` |
| ZL / ZR | `R` / `T` |
| Select / Start | `Shift izquierdo` / `Enter` |
| HOME / POWER / POWER largo | `H` / `P` / `O` |
| Activar o quitar el contacto táctil | `Espacio` |

Puedes mantener dos teclas a la vez para una diagonal (por ejemplo `W + D`).

Cuando escribes la IP, el teclado no pulsa botones de la 3DS.

---

## 7. Controles con mando

El mando se detecta solo: conéctalo y pulsa cualquier botón.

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

**L3** es pulsar el stick izquierdo hacia dentro (no moverlo). Activa o desactiva el
toque en la pantalla táctil. En la GUI, el ratón también activa el toque mientras
mantienes pulsado sobre el rectángulo; al soltarlo se apaga, salvo que lo vuelvas a
encender con L3.

### Si el botón HOME no responde

En muchos mandos GameSir estilo Xbox, Windows no recibe el botón Guide/Xbox.
Usa una de estas alternativas (valen en las tres disposiciones):

- Botón extra **C**
- Botón extra **Z**
- **Select + Start** a la vez

---

## 8. Estado y ayuda

La zona **Paquete UDP enviado (20 bytes)** muestra:

- Los 20 bytes en hexadecimal.
- Los valores de HID, circle pad y C-stick.
- El estado del toque, ZL, ZR, HOME y POWER.
- El tamaño fijo del paquete: 20 bytes.

Abajo, el desplegable **Mapeado de mandos** muestra el mapeado completo del teclado
y del mando elegido.

---

## 9. Problemas frecuentes

| Síntoma | Solución |
|---------|----------|
| No conecta | Revisa la IP, que la 3DS y el PC estén en la misma red y que InputRedirection esté iniciado. Prueba **🔎 Buscar 3DS**. |
| La consola no se mueve | Comprueba que diga **Conectado** y que los contadores de paquetes suban. |
| Los sticks van al revés | Marca **Invertir Y**. |
| HOME no funciona | Usa **C**, **Z** o **Select + Start**. |
| El teclado no funciona sin foco | Marca **Teclado global (sin foco)** y comprueba que diga **ACTIVO**. En Wayland/macOS puede estar limitado. |
| El mando no responde | Comprueba que Windows lo vea en **Configuración → Bluetooth y dispositivos**. En Windows se usa XInput: enciende y empareja el mando, y si es 8BitDo/Switch Pro ponlo en modo XInput. |
| El ratón no funciona | Tienes que clicar dentro de la ventana de ir3ds. |
