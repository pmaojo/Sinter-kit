# Elementos: inventario y backlog (2026-12-19)

Hechos: knob x5, fader x3, VU doble, botón, rocker, LED, botón con LED,
palanca metálica, selector rotativo, jack, LCD, pad, fila de 16 pasos,
XY pad, slider horizontal, medidor LED, piano 2 octavas, pitch bend,
mod wheel, piano roll, timeline/arranger, forma de onda (editores con
documento y gesto, 2026-12-19), membrana táctil sellada con LED y
selector con enclavamiento (botones clásicos completos, 2026-12-19),
mixer strip completa, envolvente AHDSR y curva EQ paramétrica con
respuesta biquad real (2026-12-19, demo/panel-mixer.png), barra de
transporte completa (2026-12-19, demo/panel-transport.png),
patchbay de cables arrastrables entre jacks con tipos de señal
(audio/cv/gate/midi), fantasma, selección/Delete y mapeo a aristas de
`sinter-kit-graph` (2026-12-19, demo/panel-patchbay.png), capa
aplicación DAW completa (2026-12-20, demo/panel-app.png): matriz de
sesión con clips lanzables/escenas/cabeceras, automation lanes con
curvas, browser con árbol/búsqueda/arrastre, lista de presets con
categorías/favorito, menú contextual, diálogo modal, dropdown, campo
numérico tecleable y cadena de dispositivos con bypass/colapso/reorden.

Backlog por prioridad (superficies de Sinter Studio y SDK de DAW):
1. Matriz de modulación (fuente x destino).
2. Teclado de pads 4x4 con bancos (MPC).
3. Crossfader, joystick, ribbon controller.
4. Display 7 segmentos y OLED gráfico.
5. Encoder endless con anillo LED.
6. Selector de onda dibujada (wavetable mini).
7. Splitter arrastrable, tooltip y toasts de la capa aplicación.

## Botones clásicos (referencia de Pelayo, 2026-12-19)

Taxonomía a cubrir con estados fieles: pulsador con LED integrado (reposo/activo), rocker basculante ON/OFF, toggle de palanca bat con tuerca hexagonal, tecla de paso rectangular tipo secuenciador (inactivo/seleccionado/paso activo con LED), botón de membrana táctil sellado con LED, y selector con enclavamiento (desbloqueado/enclavado hundido). Completada 2026-12-19: membrana y enclavamiento añadidos y estados de pulsador/rocker/toggle/paso revisados contra la referencia (demo/panel-buttons.png).

Pendiente fino de editores: fades de clip/onda, selección múltiple,
cuantizar, duplicar, scroll con arrastre y edición de velocidad.

## Tema west coast (referencia de Pelayo, 2026-12-19)

Panel de aluminio claro tipo Buchla/Eurorack: knobs azules con línea blanca, jacks banana de colores, etiquetas pequeñas en minúscula, tornillos de esquina, secciones con divisoria. Tema `west_coast` + componente banana jack. Sin marca en el repo.
Hecho 2026-12-19: tema aluminio cepillado con knobs azules (token
`knob_body`), banana jack de colores con tuerca y agujero, etiquetas
pequeñas y demo `demo/panel-west-coast.png`.

## Transporte (P1 de `spec/sinter-daw-elements.md`, hecho 2026-12-19)

Barra interactiva `transport_bar` en sinter-kit-ui sobre
`Transport`/`Tempo`/`TapTempo` de sinter-kit-logic (sin duplicar la
máquina de estados): play/stop/record con armado y parpadeo en el
modelo (`tick`/`PanelController::tick_transport`), LCD de posición
compás.tiempo.semicorchea con compás, campo BPM por arrastre vertical
(Shift fino) con nudge ±, rueda, flechas y tap tempo, selector
segmentado excluyente de cuantización 1/4–1/32 y toggle de metrónomo.
DSL Rust (builder y macro `panel!`) y YAML (`transport: {...}`).
Demo en `classic_synth` reproduciendo con record armado:
`demo/panel-transport.png` (example `transport`).

Sigue faltando de la barra superior P1/P2: medidor master estéreo con
peak hold y LED de limiter, posición editable por arrastre/teclado,
entrada numérica tecleada del BPM, atajos globales de transporte,
undo/redo/panic/ayuda/proyectos/MIDI y toggles de automation rec,
MIDI learn y eco. El resto de P1 de capa aplicación quedó hecho el 2026-12-20
(demo/panel-app.png); quedan splitter, tooltip y toasts (P2/P3).
