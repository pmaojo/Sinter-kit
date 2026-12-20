# Ejemplos del SDK

Cada ejemplo compila en el workspace (`cargo build --examples`) y corre
headless: sin GPU, sin tarjeta de sonido, salida medible por consola.

| Ejemplo | Qué enseña | Cómo correrlo | Salida esperada |
|---|---|---|---|
| `panel_dsl` | Panel solo UI con el DSL Rust tipado `panel!` → display list → SVG | `cargo run -p sinter-kit-ui --example panel_dsl` | Primitivas y `panel-dsl.svg` |
| `panel_yaml` | Panel YAML multi-fichero (`demo/panel.yaml` + `theme.yaml`) al mismo modelo | `cargo run -p sinter-kit-ui --example panel_yaml` | Bindings y `panel-yaml.svg` |
| `custom_component` | Componente propio por escape hatch Rust registrado por nombre, dibujando en la display list del SDK | `cargo run -p sinter-kit-ui --example custom_component` | `custom-component.svg` |
| `knob_catalog` | Hoja de contactos con los 18 modelos de knob en `classic_synth` | `cargo run -p sinter-kit-ui --example knob_catalog` | `demo/knob-catalog.svg` |
| `buttons` | Botones clásicos y sus estados: membrana, enclavado, rocker, toggle, tecla de paso | `cargo run -p sinter-kit-ui --example buttons` | `demo/panel-buttons.svg` |
| `elements` | Catálogo de elementos: LED, jack, LCD, pads, pasos, XY, piano, ruedas | `cargo run -p sinter-kit-ui --example elements` | `demo/panel-elements.svg` |
| `editors` | Piano roll, timeline y forma de onda con documento editable | `cargo run -p sinter-kit-ui --example editors` | `demo/panel-editors.svg` |
| `app` | Capa aplicación DAW: sesión, automation, browser, presets, device chain, menú/diálogo/dropdown/número | `cargo run -p sinter-kit-ui --example app` | `demo/panel-app.png` |
| `mixer` | 4 mixer strips, envolvente AHDSR y curva EQ desde biquads reales | `cargo run -p sinter-kit-ui --example mixer` | `demo/panel-mixer.svg` |
| `classic_synth` | Tema `classic_synth`: negro mate, rockers de color, laterales de madera | `cargo run -p sinter-kit-ui --example classic_synth` | `demo/panel-classic-synth.svg` |
| `orbital_poly` | Tema `orbital_poly`: franjas naranja/rojo, sliders finos, presets arcoíris, LED rojo | `cargo run -p sinter-kit-ui --example orbital_poly` | `demo/panel-orbital.svg` |
| `micro_graphite` | Tema `micro_graphite`: dial de programa, mini LCD a color, retroiluminados lavanda/verde | `cargo run -p sinter-kit-ui --example micro_graphite` | `demo/panel-micro.svg` |
| `west_coast` | Tema `west_coast`: aluminio claro, knobs azules, banana jacks | `cargo run -p sinter-kit-ui --example west_coast` | `demo/panel-west-coast.svg` |
| `graph_offline` | Grafo de audio declarado (`demo/graph.yaml`) compilado a plan y ejecutado offline con el engine fino | `cargo run -p sinter-kit-graph --example graph_offline` | Orden del plan, pico/RMS |
| `nam_amp` | NAM: carga un modelo `.nam` por ruta y renderiza una DI sintética a WAV con pico/RMS/coste | `cargo run -p sinter-kit-nam --example nam_amp -- <modelo.nam>` | Pico/RMS y µs/bloque |
| `instruments` | Los 12 instrumentos del registro: frase offline por instrumento y preset con pico/RMS | `cargo run -p sinter-kit-dsp --example instruments` | Pico/RMS por instrumento |
| `effect_devices` | Los 35 efectos del registro: render offline y cadena con pico/RMS | `cargo run -p sinter-kit-dsp --example effect_devices` | Pico/RMS por dispositivo |
| `audio_ui_demo` | Hoja de contacto de paneles de instrumento en `studio_dark` | `cargo run -p sinter-kit-ui --example audio_ui_demo` | `demo/panel-audio-ui.png` |
| `effect_panels` | Paneles de dispositivos de efecto en `studio_dark` a SVG | `cargo run -p sinter-kit-ui --example effect_panels` | `demo/effect-*.svg` |
| `synth_types` | Frase por tipo de síntesis (FM, wavetable, aditivo, granular, físico, drums, PD) a WAV con pico/RMS | `cargo run -p sinter-kit-dsp --example synth_types` | WAVs + pico/RMS |
| `blocks_synth` | Sinte completo solo con bloques: euclídeo+escala → voz osc/ladder/VCA → chorus/delay/reverb/compresor, render offline | `cargo run -p sinter-kit-dsp --example blocks_synth` | Pico/RMS |
| `project_roundtrip` | Capa de lógica: proyecto, edición con undo, transporte con loop, MIDI learn, guardar/cargar YAML | `cargo run -p sinter-kit-logic --example project_roundtrip` | Round-trip verificado por consola |
| `panel_winit` | Ventana nativa interactiva wgpu (drag, rueda, VU) | `cargo run -p sinter-kit-wgpu --example panel_winit` | Ventana; necesita GPU/display |
| Plantilla | Instrumento completo que suena + panel YAML | `cargo run -p instrument-app` | `render.wav` + `panel.svg` |

Los ejemplos viven junto a su crate (`crates/*/examples/`) para que
`cargo build --examples` los verifique siempre; esta tabla es el índice.
