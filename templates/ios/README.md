# iOS / AUv3 — estructura prevista, sin compilar aquí

Estado honesto (2026-12-19): **no hay exportación iOS**. Sin Mac no
se compila, no se firma y no se prueba en dispositivo; `sinter-kit
build --target ios` lo dice y para. Esto es el diseño listo para
cuando haya Mac, no código verificado.

## Qué haría falta

- Un Mac con Xcode y cuenta de desarrollador Apple (firma y
  aprovisionamiento; sin ella solo simulador y dispositivos propios
  con caducidad de 7 días).
- Targets Rust `aarch64-apple-ios` y `aarch64-apple-ios-sim`
  (rustup los instala; el enlazado exige el SDK de Xcode).
- Host iOS en `sinter-kit-host` (feature `ios`): el mismo contrato
  `ExportableInstrument`, panel del kit dibujado con el renderer
  wgpu/Metal sobre `CAMetalLayer`, audio con `AVAudioEngine` o
  AudioUnit render callback, MIDI con CoreMIDI (USB y Bluetooth).
- App contenedora SwiftUI mínima + extensión **AUv3**
  (`AUAudioUnit`) para que el instrumento viva en GarageBand/AUM:
  la extensión es un target aparte en Xcode, comparte el cdylib
  Rust como framework XCFramework y expone parámetros con
  `AUParameterTree` desde `PARAMS` y estado con `fullState`.
- `sinter-kit build --target ios` generaría el proyecto Xcode
  (como genera el shim Android) y llamaría a `xcodebuild archive`;
  la subida a TestFlight/App Store queda fuera del toolset.

## Lo que ya juega a favor

El núcleo es Rust único sin dependencias de plataforma: dsp,
synth-api, lógica y UI compilan para iOS igual que para Android
(el APK se construye hoy sin NDK). Lo que falta es solo la carcasa:
ventana/táctil, audio, MIDI y firma, el mismo papel que en Android
hacen la Activity Java, AudioTrack y MidiManager.
