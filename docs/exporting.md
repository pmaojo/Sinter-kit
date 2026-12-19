# Exportar un instrumento: standalone, CLAP, VST3, web y Android

Un instrumento que implementa `ExportableInstrument`
(`sinter-kit-host`) se exporta a los cinco formatos con un comando.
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
sinter-kit build --target android      # dist/<proyecto>.apk instalable
sinter-kit package --target clap       # zip con artefacto y README
```

Artefactos en `<proyecto>/dist/`. La CLI genera un shim por formato
en `<proyecto>/target/sinter-kit-export/` (las macros de exportación
deben vivir en el crate final) y verifica cada artefacto: el
standalone renderiza una nota con `--offline-check`, el `.clap`
exporta `clap_entry`, el `.vst3` exporta `GetPluginFactory` y el
APK se firma y verifica con `apksigner`.

## Qué hay debajo

| Formato | Vía | Dependencias (verificadas 2026-12-19) |
|---|---|---|
| Contrato | `sinter-kit-host` sin features | ninguna |
| Standalone | cpal + midir + ventana winit/wgpu del SDK | cpal 0.18.2 (Apache-2.0), midir 0.11.2 (MIT), winit 0.30 |
| CLAP + VST3 | nice-plug, adaptador genérico con parámetros dinámicos y editor gráfico del panel | nice-plug 0.4.2 (ISC), fork mantenido de NIH-plug (en modo mantenimiento); clack 0.2 solo cubre CLAP; ventana baseview 0.3.7 + softbuffer 0.4.8 (MIT/Apache-2.0), raster software tiny-skia 0.11 (BSD-3-Clause) |
| Web | wasm-bindgen + panel Canvas2D (`sinter-kit-web`) | wasm-bindgen 0.2.130 (MIT/Apache); requiere `wasm-bindgen-cli` 0.2.130 en el PATH |
| Android | Activity Java + AudioTrack + Canvas + MIDI USB vía JNI, sin NDK ni Oboe (patrón de rackai `android/`) | jni 0.22.5 (MIT/Apache); sistema: clang, lld, llvm-ar, JDK, aapt, dalvik-exchange, zipalign, apksigner, android.jar ≥ API 23 |
| Zip | crate `zip` solo deflate | zip 4.6.1 (MIT) |

El instrumento vive en el callback de audio; UI y MIDI le hablan por
atómicos y un anillo SPSC. En plugin, los parámetros del host se
aplican por bloque con snap. Si el instrumento declara `PANEL_YAML`
en el trait, el editor del plugin abre ese panel en una ventana
baseview embebida: gesto del panel → automatización saliente con
begin/set/end por gesto, automatización entrante reflejada en el
panel por sondeo en cada frame; sin panel, UI genérica del DAW. El
render del editor es software (tiny-skia + softbuffer) sobre la
misma display list: sin GPU en la máquina de desarrollo no se puede
verificar wgpu dentro de baseview, y costaría ~150 crates más por
plugin; texturas procedurales aproximadas con patrón. El estado extra
(`save_state`/`load_state`) se persiste como campo del plugin y se
restaura al activar. En web, el panel Canvas2D y el instrumento
WASM comparten página; el audio va por ScriptProcessor en el
`index.html` generado (AudioWorklet queda pendiente). En Android
el hilo de audio de Java tira bloques de 256 frames con
`AudioTrack` bloqueante (baja latencia si el dispositivo la da),
el panel se dibuja en Canvas desde la misma display list del SDK
(texturas procedurales aproximadas con patrón) y el MIDI USB/BLE
entra por `MidiManager`. El paquete es fijo, `com.sinterkit.app`
(los símbolos JNI dependen de él): dos instrumentos del SDK no
conviven en el mismo móvil hasta hacerlo configurable. La firma
es de depuración local (`~/.android/sinter-kit-debug.keystore`);
para Play hace falta clave propia y AAB.

## Matriz honesta de verificación

| | Compila | Artefacto verificado | Probado en host real |
|---|---|---|---|
| Standalone (Linux) | sí | sí, `--offline-check` suena | no: sin tarjeta/GPU en la máquina de desarrollo |
| CLAP (Linux) | sí | sí, exporta `clap_entry` | no: sin DAW aquí |
| VST3 (Linux) | sí | sí, exporta `GetPluginFactory`, bundle estándar | no: sin DAW aquí |
| Web/WASM | sí | sí, wasm + glue + index.html | no: sin navegador aquí |
| Android (APK arm64+x86_64) | sí, sin NDK | sí, apksigner v2/v3, símbolos JNI, targetSdk 35 | no: sin móvil/emulador aquí |
| iOS / AUv3 | no: sin Mac no se compila ni firma | — | — |
| macOS / Windows | no verificado | — | — |
| AU (Audio Units) | no | — | — |
| Editor gráfico en plugin | sí: baseview + raster software, gesto↔automatización | sí: tests sin ventana + ventana abierta bajo Xvfb | no: sin DAW aquí (embebido, resize y DPI del host sin probar) |
| Firma / notarización | no | — | — |

Pendiente declarado: probar el editor en DAW real (embebido en
Bitwig/Reaper, resize/DPI del host, macOS/Windows), nivel VU real
en el editor (hoy las agujas caen a reposo), renderer wgpu en el
editor si el raster software se queda corto medido, AudioWorklet en web, AU, firma/notarización, paquete Android
configurable y AAB para Play, iOS/AUv3 (estructura y requisitos
en `templates/ios/README.md`: Xcode, cuenta de desarrollador,
XCFramework + extensión AUv3), y probar en DAW real
(Bitwig/Reaper), en un móvil Android y en el Mac de Pelayo. La CLI localiza el SDK por
`--sdk`, `$SINTER_KIT_HOME` o la ruta del repo donde se compiló;
cuando los crates se publiquen, las dependencias pasarán a versión.
