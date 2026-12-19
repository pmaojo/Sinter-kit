# Exportar un instrumento: standalone, CLAP, VST3 y web

Un instrumento que implementa `ExportableInstrument`
(`sinter-kit-host`) se exporta a los cuatro formatos con un comando.
La convención de proyecto: la librería expone `pub type Instrument`,
`PANEL_YAML` y `THEME_YAML` (la plantilla
`templates/instrument-app` ya lo cumple).

```sh
sinter-kit new mi-sinte
cd mi-sinte
sinter-kit build --target standalone   # binario con ventana, audio y MIDI
sinter-kit build --target clap         # mi-sinte.clap
sinter-kit build --target vst3         # mi-sinte.vst3/ (bundle)
sinter-kit build --target web          # dist/web/ (WASM + panel + index.html)
sinter-kit package --target clap       # zip con artefacto y README
```

Artefactos en `<proyecto>/dist/`. La CLI genera un shim por formato
en `<proyecto>/target/sinter-kit-export/` (las macros de exportación
deben vivir en el crate final) y verifica cada artefacto: el
standalone renderiza una nota con `--offline-check`, el `.clap`
exporta `clap_entry` y el `.vst3` exporta `GetPluginFactory`.

## Qué hay debajo

| Formato | Vía | Dependencias (verificadas 2026-12-19) |
|---|---|---|
| Contrato | `sinter-kit-host` sin features | ninguna |
| Standalone | cpal + midir + ventana winit/wgpu del SDK | cpal 0.18.2 (Apache-2.0), midir 0.11.2 (MIT), winit 0.30 |
| CLAP + VST3 | nice-plug, adaptador genérico con parámetros dinámicos | nice-plug 0.4.2 (ISC), fork mantenido de NIH-plug (en modo mantenimiento); clack 0.2 solo cubre CLAP |
| Web | wasm-bindgen + panel Canvas2D (`sinter-kit-web`) | wasm-bindgen 0.2.130 (MIT/Apache); requiere `wasm-bindgen-cli` 0.2.130 en el PATH |
| Zip | crate `zip` solo deflate | zip 4.6.1 (MIT) |

El instrumento vive en el callback de audio; UI y MIDI le hablan por
atómicos y un anillo SPSC. En plugin, los parámetros del host se
aplican por bloque con snap; el estado extra
(`save_state`/`load_state`) se persiste como campo del plugin y se
restaura al activar. En web, el panel Canvas2D y el instrumento
WASM comparten página; el audio va por ScriptProcessor en el
`index.html` generado (AudioWorklet queda pendiente).

## Matriz honesta de verificación

| | Compila | Artefacto verificado | Probado en host real |
|---|---|---|---|
| Standalone (Linux) | sí | sí, `--offline-check` suena | no: sin tarjeta/GPU en la máquina de desarrollo |
| CLAP (Linux) | sí | sí, exporta `clap_entry` | no: sin DAW aquí |
| VST3 (Linux) | sí | sí, exporta `GetPluginFactory`, bundle estándar | no: sin DAW aquí |
| Web/WASM | sí | sí, wasm + glue + index.html | no: sin navegador aquí |
| macOS / Windows | no verificado | — | — |
| AU (Audio Units) | no | — | — |
| Editor gráfico en plugin | no: UI genérica del DAW | — | — |
| Firma / notarización | no | — | — |

Pendiente declarado: editor baseview+wgpu dentro del plugin,
AudioWorklet en web, AU, firma/notarización, y probar en DAW real
(Bitwig/Reaper) y en el Mac de Pelayo. La CLI localiza el SDK por
`--sdk`, `$SINTER_KIT_HOME` o la ruta del repo donde se compiló;
cuando los crates se publiquen, las dependencias pasarán a versión.
