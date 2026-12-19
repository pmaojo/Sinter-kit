# LCD para firmware custom

Sinter Kit también sirve para hacer firmware custom con pantalla pequeña:
una Raspberry Pi (o un micro con HAL Rust) con una LCD típica y un encoder
puede ser el panel de un instrumento del SDK.

## Qué hay

Crate `sinter-kit-lcd`:

- **Framebuffer** RGB565 / RGB888 / monocromo 1bpp con rotación lógica y
  región sucia: el flush por SPI/I2C solo manda lo que cambió.
- **Rasterizador** de un subconjunto declarado de la display list del kit
  (rects, círculos, elipses, líneas, paths con Bézier aplanadas, texto,
  capas). Gradientes muestreados por píxel; texturas procedurales caen a
  su color base; el recorte redondeado no se aplica. Fuente bitmap 3x5
  propia para texto de firmware.
- **Drivers** tras traits de bus (`SpiBus`, `I2cBus`, `OutputPin`,
  `Backlight`), sin atar a un HAL:
  - ST7789 240x240 y 320x240 SPI, ILI9341 320x240 SPI (RGB565,
    MADCTL por rotación, ventana CASET/RASET con offsets configurables).
  - SSD1306 OLED 128x64/128x32 I2C monocromo por páginas, contraste como
    brillo, rotación 180°.
  - HD44780 16x2/20x4 tras mochila I2C PCF8574 (0x27), backlight.
  - Linux `/dev/fb0` (geometría de sysfs) y DRM/KMS dumb buffer
    XRGB8888 (feature `linux`), para la salida HDMI/DSI de la Pi.
  - Adaptadores rppal SPI/GPIO/I2C (feature `pi`) y ejemplo
    `pi_st7789`.
- **UI de encoder**: páginas de parámetros, lista con scroll, giro para
  seleccionar, click para editar, barra de valor, medidor con pico y
  forma de onda; mismo código en color y en monocromo.
- **Simulador**: `cargo run -p sinter-kit-lcd --example lcd_sim` renderiza
  las cuatro pantallas a `demo/lcd-sim.png` para juzgar a ojo sin hardware.

## Cableado típico (Raspberry Pi)

| LCD | Señal | GPIO |
|---|---|---|
| ST7789/ILI9341 | MOSI / SCLK / CE0 | 10 / 11 / 8 |
| | DC / RST / BL | 25 / 27 / 24 |
| SSD1306 / HD44780 | SDA / SCL | 2 / 3 |

SPI a 40 MHz en el ejemplo; muchos módulos ST7789 admiten 62,5 MHz.
Activa SPI e I2C en `raspi-config`. Para DRM/KMS hace falta el driver
`vc4-kms-v3d` y permisos sobre `/dev/dri/card0` (grupo `render`/`video`).

## Verificado y no verificado

Verificado aquí: tests de framebuffer/rotación/región sucia, raster y
texto, secuencias de driver contra bus mock (ventana y bytes RGB565),
empaquetado por páginas SSD1306, líneas HD44780, encoder UI, simulador
PNG juzgado a ojo, compilación con features `linux` y `pi`.

**No verificado**: ninguna pantalla real. Las secuencias de init son las
de datasheet, pero cada módulo tiene sus manías (offsets ST7789,
inversión de color, retardos tras reset — el driver no duerme: el caller
pone los retardos que su HAL exija). DRM/KMS compila; no se ha abierto un
`/dev/dri/card0` real desde esta máquina. El primer encendido en tu Pi
es el veredicto.
