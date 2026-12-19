# Getting started

Sinter Kit es un SDK en Rust para crear instrumentos y aplicaciones de
audio: librerías, API, ejemplos, plantilla de app y un formato declarativo
para paneles y grafos. Esta guía te lleva de cero a un instrumento que
suena y un panel que se dibuja, sin GPU ni tarjeta de sonido.

## 1. Clona y verifica

```sh
git clone https://github.com/pmaojo/Sinter-kit
cd Sinter-kit
cargo test --workspace
```

## 2. Tu primer instrumento (plantilla)

```sh
cargo run -p instrument-app
# render.wav: 124799 frames, pico 0.758, RMS 0.211
```

La plantilla (`templates/instrument-app/`) es un sinte mono real con panel
declarado en `panel.yaml`. Edita un `value` del YAML y vuelve a correr: el
render cambia porque los bindings alimentan el sinte. Su README explica
cómo copiarla fuera del repo y pasar de dependencias por path a versión
publicada cuando el SDK publique en crates.io.

## 3. Tu primer panel, dos caminos al mismo modelo

En Rust tipado, con el compilador cazando errores:

```sh
cargo run -p sinter-kit-ui --example panel_dsl
```

O como datos YAML multi-fichero, editables sin recompilar:

```sh
cargo run -p sinter-kit-ui --example panel_yaml
```

Ambos producen el mismo `Panel`, la misma display list vectorial y el
mismo SVG. El formato declarativo es una pieza del SDK, no el centro:
quien quiera programa contra la API e ignora el YAML.

## 4. Grafo de audio declarado

```sh
cargo run -p sinter-kit-graph --example graph_offline
```

`demo/graph.yaml` declara nodos y conexiones; el SDK valida (ciclos,
nodos desconocidos, una sola salida), compila a plan topológico y el
ejemplo lo ejecuta offline con el engine fino, imprimiendo pico/RMS.

## 5. Componentes propios

```sh
cargo run -p sinter-kit-ui --example custom_component
```

El escape hatch es Rust registrado: tu componente dibuja primitivas en la
display list del SDK y convive con knobs y VU. Hoy el registro vive en tu
app; el SDK aún no expone un registry público.

## 6. Ventana y web

- Nativo: `cargo run -p sinter-kit-wgpu --example panel_winit`
  (necesita GPU/display; el núcleo no).
- Web/Tauri: `packages/react` monta `<SinterPanel>` sobre el renderer
  WASM+Canvas2D. React es carcasa fina; el gesto vive en Rust.

## Reglas de la casa

- Máximo 300 líneas por fichero de código.
- Nada asigna, bloquea ni loguea en el hilo de audio; la telemetría es
  atómica y no hay repaint en reposo.
- Una luz por tema; textura procedural; todo vector, sin assets de terceros.
