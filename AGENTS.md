# Sinter Kit — normas del repo

- **Máximo 300 líneas por fichero de código.** Norma de Pelayo (2026-12-18), sin excepciones silenciosas: si un fichero crece, se parte por responsabilidad antes de seguir. Aplica también al código copiado desde rackai: se parte al copiar, no después.
- **Partir del starter de vord**: el repo nace con `vord.toml` y puerta de calidad (ratchet: solo la deuda nueva rompe). La regla de 300 líneas se vigila con vord; si vord aún no tiene regla de tamaño de fichero, se añade o se cubre con chequeo equivalente hasta tenerla.
- SOLID donde reduzca acoplamiento real, nunca ceremonia (ver `spec/design.md` y `spec/rackai-copy-plan.md`).
- Núcleo Rust único; renderers sustituibles (wgpu nativo, WASM+canvas en React/Tauri). React/TypeScript es carcasa fina.
- Sin assets de terceros: modelos dibujados desde cero como vector, textura procedural, una luz por tema.
