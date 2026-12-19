# Ejemplos del SDK

Cada ejemplo compila en el workspace (`cargo build --examples`) y corre
headless: sin GPU, sin tarjeta de sonido, salida medible por consola.

| Ejemplo | Qué enseña | Cómo correrlo | Salida esperada |
|---|---|---|---|
| `panel_dsl` | Panel solo UI con el DSL Rust tipado `panel!` → display list → SVG | `cargo run -p sinter-kit-ui --example panel_dsl` | Primitivas y `panel-dsl.svg` |
| `panel_yaml` | Panel YAML multi-fichero (`demo/panel.yaml` + `theme.yaml`) al mismo modelo | `cargo run -p sinter-kit-ui --example panel_yaml` | Bindings y `panel-yaml.svg` |
| `custom_component` | Componente propio por escape hatch Rust registrado por nombre, dibujando en la display list del SDK | `cargo run -p sinter-kit-ui --example custom_component` | `custom-component.svg` |
| `graph_offline` | Grafo de audio declarado (`demo/graph.yaml`) compilado a plan y ejecutado offline con el engine fino | `cargo run -p sinter-kit-graph --example graph_offline` | Orden del plan, pico/RMS |
| `panel_winit` | Ventana nativa interactiva wgpu (drag, rueda, VU) | `cargo run -p sinter-kit-wgpu --example panel_winit` | Ventana; necesita GPU/display |
| Plantilla | Instrumento completo que suena + panel YAML | `cargo run -p instrument-app` | `render.wav` + `panel.svg` |

Los ejemplos viven junto a su crate (`crates/*/examples/`) para que
`cargo build --examples` los verifique siempre; esta tabla es el índice.
