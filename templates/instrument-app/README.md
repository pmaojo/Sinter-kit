# Plantilla: instrumento Sinter Kit

Un instrumento mínimo real que suena: sinte mono (sierra PolyBLEP → filtro
SVF ZDF → nivel) con panel declarado en YAML (knobs, fader, VU) y render
offline verificable sin GPU ni tarjeta de sonido.

## Arranque en 5 minutos

```sh
cargo run -p instrument-app        # dentro del repo del SDK
# render.wav: 124799 frames, pico 0.758, RMS 0.211
# panel.svg: panel declarado en panel.yaml, tema en theme.yaml
cargo test -p instrument-app       # prueba headless de que suena
```

Abre `render.wav` en cualquier reproductor y `panel.svg` en el navegador.

## Qué tocar primero

- `panel.yaml` — declara componentes, modelos visuales y bindings
  (`filter.cutoff`, `filter.resonance`, `amp.level`). Cambia un `value`
  y el render cambia: los bindings alimentan el sinte.
- `theme.yaml` — tokens del tema (acento, luz, relieve) sobre la base clásica.
- `src/synth.rs` — tu instrumento: implementa el contrato `SynthEngine`.
  Aquí va tu DSP; `process_block` no asigna ni bloquea.
- `src/lib.rs` — cómo se conecta todo: panel → bindings → `EngineHost` →
  render por bloques.

## Llevarla fuera del repo

Copia esta carpeta a tu proyecto y en `Cargo.toml` sustituye cada
dependencia `path = "../../crates/..."` por la versión publicada
(p. ej. `sinter-kit-dsp = "0.1"`). Mientras el SDK no publique en
crates.io, apunta los paths a tu clon local del SDK.

## Ventana interactiva

La plantilla demuestra el núcleo headless. Para ventana nativa, el ejemplo
`panel_winit` de `sinter-kit-wgpu` muestra el mismo panel con drag en vivo;
para web/Tauri, `packages/react` monta el renderer WASM+Canvas2D. El panel
YAML y el sinte no cambian: cambia la carcasa.
