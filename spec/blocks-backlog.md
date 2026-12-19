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
