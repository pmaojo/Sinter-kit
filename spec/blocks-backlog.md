# Bloques de lógica y DSP — inventario y huecos

Auditoría 2026-12-19 (grep del workspace + comparación con el snapshot de
rackai, sin copiar código privado).

## Existía

- DSP: filtros ZDF (SVF, ladder), waveshapers ADAA, primitivas
  (PolyBLEP/BLAMP, Hermite, rotador complejo), drift analógico, análisis
  offline (loudness, espectro, niveles). NAM como efecto completo.
- synth-api: envolvente AHDSR, LFO/poly-LFO, matriz de modulación,
  voces/portamento/unison, smoother, pitch YIN, reloj de audio.
- Lógica: tiempo musical, transporte, documento/proyecto, undo con
  coalescencia, MIDI (mensajes, rutas, learn), persistencia versionada.
- Grafo: modelo declarativo validado y plan topológico (sin runtime RT).

## Construido en esta tanda

- DSP `blocks`: oscilador PolyBLEP (sine/saw/square/triangle), ruido
  blanco/rosa, VCA suavizado, delay estéreo con damping, reverb
  Freeverb, chorus, compresor feed-forward, reproductor de muestra con
  pitch/loop y `SynthVoice` (osc → ladder → VCA). Sin asignar en process.
- Lógica `sequencer`: secuenciador por pasos (probabilidad, swing, gate),
  euclídeo, arpegiador (up/down/up-down/random, octavas), escalas con
  cuantización y grados, divisor de reloj, `note_freq`.
- Ejemplo `blocks_synth`: sinte completo solo con bloques, render offline.

## Queda (prioridad)

P1 — bloquea «cualquier app de audio»:
- Runtime RT del grafo: ejecutar el plan con nodos-bloque registrados
  (hoy el grafo declara y valida, no suena) + parámetros por nodo.
- Mixer como bloque (canales, envíos, pan law) y automatización que
  suena (las lanes existen en el documento; falta aplicarlas al audio).
- Resampleo de calidad y time-stretch/warp de clips.
- Entrada/salida de audio real (host: cpal/winit, plugin) y MIDI físico.
- Sampleo: zonas multisample, round-robin, choke (hay snapshot de zonas
  en synth-api, falta el motor).

P2 — instrumentos y efectos que rackai tiene y el SDK no:
- Órgano/drawbars (UI) y preset de piano eléctrico (ver tabla de tipos).
- Efectos: EQ paramétrico como bloque, saturación multibanda, phaser/
  flanger, tremolo/autopan, gate, limiter true-peak, vocoder.
- Lógica: generador de acordes/progresiones, humanización, cuantización
  de grabación, comping/takes, detección de tempo/tono offline (YIN ya
  está), Ableton Link o reloj externo.

P3 — nicho:
- Síntesis espectral, convolución (IR), afinación microtonal
  (MTS), MPE completo, CV/gate hardware.

## Tipos de síntesis (2026-12-19)

| Tipo | Estado | Bloque |
|---|---|---|
| Sustractivo | ✅ existía | `SynthVoice` (osc PolyBLEP → ladder → VCA) |
| Sample | ✅ existía | `SamplePlayer`; multisample sigue P1 |
| NAM (neural) | ✅ existía | crate `sinter-kit-nam` |
| FM | ✅ nuevo | `FmVoice`: 4 operadores, envolvente por operador, algoritmos Stack/Pairs/Parallel/Additive, feedback |
| Wavetable | ✅ nuevo | `WavetableVoice`: 8 frames procedurales (sin samples de terceros), morph |
| Aditivo | ✅ nuevo | `AdditiveVoice`: 32 parciales amp/fase, presets armónico e impar, inarmonicidad |
| Granular | ✅ nuevo | `GranularVoice`: pool de 32 granos Hann, densidad/tamaño/posición/spray/pitch |
| Físico: cuerda | ✅ nuevo | `KarplusString` (retardo fraccional, excitación triangular+ruido) |
| Físico: tubo | ✅ nuevo | `Tube` (lazo con soplido) |
| Físico: membrana | ✅ nuevo | `Membrane` modal (ratios de Bessel aprox.) |
| Drum synth | ✅ nuevo | `DrumSynth`: kick/snare/hat por síntesis |
| Phase distortion | ✅ nuevo | `PhaseDistortionVoice` (tipo CZ) |
| Vector synthesis | ⏳ pendiente | coste bajo pero sin consumidor aún; mezcla XY de 4 fuentes cuando haya UI |
| Órgano/drawbars | ⏳ pendiente | sale del aditivo con preset; falta UI de drawbars |
| Piano eléctrico | ⏳ pendiente | sale de FM con preset; falta preset curado |
| Espectral/FFT, convolución | ⏳ P3 | sin cambio |

Ejemplo `synth_types`: frase por tipo a WAV con pico/RMS.

## Porte de paridad con rackai (2026-12-19)

- Oversampler polifásico 2×/4×/8× portado de `rackai-dsp` main
  (`oversample.rs`, half-band Kaiser ~90 dB, latencia declarada, sin
  asignar), partido en dos ficheros por la norma de 300 líneas y sin el
  factor global del DAW: el factor se elige por instancia. Aplicado como
  opción de calidad en `Drive` (nuevo bloque, 2× por defecto) y en las
  voces FM/wavetable/phase-distortion (`Off` por defecto). Medido con
  `examples/oversample_bench.rs`: alias de drive duro −25,7 dB → −47,9 dB
  a 2×; FM −4,9 dB → −20,0 dB a 4×.
- Golden portado de `rackai-synth-api` adaptado al contrato segregado:
  `fingerprint`, `render_engine`, `digests`, `assert_golden(_cases)` con
  regeneración `UPDATE_GOLDEN=1`. Huellas de los 19 casos de bloques en
  `crates/sinter-kit-dsp/tests/golden/blocks.txt`.
- Drift + suavizado en los bloques nuevos: oscilador, `SynthVoice`
  (cutoff en log2), FM, wavetable, phase-distortion y aditivo reutilizan
  `VoiceDrift`/`SlowDrift` y `ParamSmoother`; `drift_amount` 0 por
  defecto (afinación exacta) y snap sin rampa en preset/`note_on`.
  Granular/físico/drums quedan sin drift (no son voces afinadas clásicas).
- `presetgen` portado (familias deterministas → `FactoryPreset`, con
  `Box::leak` declarado: una vez al construir el banco).
- Pendiente: `multimode` de rackai (547 líneas, atado a su vocabulario
  de eventos y `program_id`); portarlo exige adaptarlo al contrato
  segregado del kit, no copiarlo. Queda en backlog P2.
