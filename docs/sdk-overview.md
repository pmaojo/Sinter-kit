# Sinter Kit SDK: mapa

Un SDK, no un DSL. El formato declarativo (Rust tipado y YAML
multi-fichero) es una pieza; el centro es la API y las librerías.

## Tres áreas y el host

El SDK tiene tres áreas, no dos: **UI** (componentes, temas, gesto,
display list), **audio** (contratos, DSP, motor, grafo) y **lógica**
(documento, transporte, tiempo musical, MIDI, undo, persistencia: lo
que ni dibuja ni suena). Encima, el **host/herramientas**: carcasas
(winit, Tauri/React, plugin), plantilla de app y ejemplos. La lógica no
depende de UI ni de audio RT; la UI proyecta el documento y el motor
lo reproduce.

## Capas

| Capa | Crates / paquetes | Qué da |
|---|---|---|
| Contratos de audio | `sinter-kit-synth-api`, `sinter-kit-module-sdk`, `sinter-kit-protocol` | `SynthEngine` segregado, eventos genéricos, descriptores, módulos `no_std` |
| DSP | `sinter-kit-dsp` | Filtros ZDF, waveshapers ADAA, bloques componibles (oscilador, ruido, VCA, delay, reverb, chorus, compresor, sample player), análisis offline |
| NAM | `sinter-kit-nam` | Modelos `.nam` WaveNet A2/A2-Lite, SlimmableContainer y LSTM; efecto RT sin asignar, gains y bypass |
| Motor | `sinter-kit-engine` | Host fino con registro abierto `Box<dyn SynthEngine>`, mezcla sin asignar |
| Grafo | `sinter-kit-graph` | Grafo declarado, validación, plan topológico y runtime RT de bloques DSP (feedback declarado de un bloque, parámetros atómicos, nodos externos tipo NAM, `SynthEngine`) |
| Lógica | `sinter-kit-logic` | Proyecto serializable, transporte, tiempo musical, MIDI/learn, undo con coalescencia, persistencia JSON/YAML versionada, secuenciador/euclídeo/arpegiador/escalas/divisor de reloj |
| Componentes | `sinter-kit-ui` | Knobs, faders, VU con balística, temas, gesto, display list, DSL/YAML, SVG |
| Renderers | `sinter-kit-wgpu`, `sinter-kit-web` + `packages/react` | wgpu nativo; WASM+Canvas2D con carcasa React fina |
| Host/toolset | `sinter-kit-host`, CLI `sinter-kit`, plantilla `templates/instrument-app` | `ExportableInstrument` → standalone (cpal+midir+wgpu), CLAP/VST3 (nice-plug), web/WASM, Android APK (Java+AudioTrack+Canvas+MIDI USB, sin NDK); iOS/AUv3 solo estructura documentada; ver `docs/exporting.md` |
| LCD firmware | `sinter-kit-lcd` | Framebuffer RGB565/888/mono, ST7789/ILI9341 SPI, SSD1306 I2C, HD44780, fbdev/DRM-KMS y rppal para Raspberry Pi, UI de encoder; ver `docs/lcd-firmware.md` |

El núcleo no conoce renderer ni host: la display list es el contrato de
dibujo y `SynthEngine` el de audio. wgpu es un renderer más, no la app;
GPUI competiría como carcasa entera y no se incrusta en React.

## Formato declarativo

- Paneles: `panel!` en Rust o `panel.yaml` + `theme.yaml`, mismo modelo.
- Grafos: `graph.yaml` con nodos, conexiones (feedback declarado con
  `feedback: true`) y parámetros físicos; se valida antes de sonar y
  el runtime lo ejecuta sin asignar en `process`.
- El formato declara, no programa: sin lógica arbitraria. El escape
  hatch es un componente o nodo Rust registrado por la app.

## Estabilidad y versionado (honesto)

- Versión actual: `0.1.0` en todo el workspace. **Nada es estable aún**:
  la API puede romper entre versiones 0.x sin ceremonia.
- Propuesta: SemVer por crate con versión de workspace única mientras el
  SDK madura; el esquema YAML lleva `schema: 1` y se versiona aparte.
- Candidatos a estabilizar primero, por uso real: `SynthEngine`,
  display list y el esquema de panel. Hasta que haya consumidores
  externos, prometer estabilidad sería mentir.
- Licencia dual MIT OR Apache-2.0.

## Límites conocidos

- El grafo compila a plan y se ejecuta offline en el ejemplo; aún no hay
  runtime de grafo en tiempo real dentro del SDK.
- Sin registry público de componentes/nodos: el patrón de registro vive
  en la app (ver ejemplo `custom_component`).
- Texto wgpu con fuente de trazos MVP; `serde_yaml` deprecado aguas
  arriba y aislado tras el módulo `yaml`.
- Editores (piano roll, timeline, forma de onda) presentes como
  componentes con documento de vista; el documento canónico vive en
  `sinter-kit-logic` (`Note` compartido, la UI lo re-exporta) y el
  adaptador completo editor↔proyecto es trabajo de migración.
- App DAW declarativa: estrella polar por capas, no presente hoy.
