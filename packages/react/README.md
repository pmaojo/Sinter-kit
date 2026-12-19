# @sinter-kit/react

Carcasa React fina sobre `sinter-kit-web` (WASM + Canvas2D). Gesto,
balística, temas y dibujo viven en Rust; aquí solo se monta el canvas,
se reenvían eventos y se reciben cambios `(id, value, phase)`.

## Generar el WASM

```sh
wasm-pack build crates/sinter-kit-web --target web --out-dir ../../packages/react/pkg
```

El paquete importa el módulo como `sinter-kit-web-wasm`; en Vite/Tauri se
resuelve con alias al `pkg/` generado:

```ts
// vite.config.ts
resolve: { alias: { "sinter-kit-web-wasm": "/ruta/a/packages/react/pkg/sinter_kit_web.js" } }
```

## Uso

Ver `example/App.tsx`: panel declarado en YAML, tema conmutable en
runtime y VU alimentado por `vuLevel` (RMS lineal L/R por frame).
Sin `vuLevel` no hay bucle de animación: el panel no repinta en reposo.
