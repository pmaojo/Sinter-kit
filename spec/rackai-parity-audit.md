# Auditoría de paridad Sinter Kit ↔ rackai main (2026-12-19)

Método: lectura por conector GitHub de `pmaojo/rackai-rs` main
(`77dc1d9`, 2026-12-18) — árbol de crates, tamaños y cabeceras de
ficheros clave — contra `~/workspace/sinter-kit` y el snapshot
`c115449` del que salió la copia. No leí binarios ni el cuerpo entero
de los motores grandes; los tamaños son evidencia de alcance, no de
calidad por sí solos. Sin juicio de oído: eso sigue siendo de Pelayo.

## 1. Qué cambió en rackai desde el snapshot

- Crates: 86 → 105. Nuevos, entre otros: `rackai-additive`,
  `rackai-granular`, `rackai-fm`, `rackai-analog-poly`,
  `rackai-classics`, `rackai-connect(-gpui)`, `rackai-mpc(-gpui)`,
  `rackai-organ`, `rackai-vector`, `rackai-voice`,
  `rackai-formant-voice`, `rackai-rg*`, `rackai-guitar-studio`.
- `rackai-dsp`: nuevo `oversample.rs` (23,9 KB) — sobremuestreo
  polifásico 2×/4×/8×, half-band FIR Kaiser ~90 dB, latencia
  declarada, sin asignar. `lib.rs` crece 22,4→26,3 KB
  (`fast_tanh_precise`, export del oversampler). **El kit no lo
  tiene**: sus no linealidades van a tasa base con ADAA.
- `rackai-synth-api`: nuevos `multimode.rs` (546 líneas, N motores
  tras selector con parámetros estables), `golden.rs` (huellas de
  render para refactor sin cambiar ni una muestra) y
  `presetgen.rs` (bancos de fábrica deterministas por familias).
  `event.rs` 48,8→50,8 KB, `engine.rs` 27,0→27,8 KB. El kit no
  tiene ninguno de los tres.
- `rackai-protocol`: idéntico en tamaño al snapshot (7.922 B); el
  kit lo podó a propósito. `rackai-module-sdk`: mismos ficheros.
- Motor: `rackai-core` sigue siendo el monolito (engine.rs 84,7 KB,
  audio_graph 44,2 KB, insert_chain, PDC, reclaimers, denormal);
  el motor fino del kit no pretende igualarlo: falta runtime RT del
  grafo, PDC y cadena de insertos.

## 2. Bloques del kit contra motores rackai

El kit tiene primitivas correctas y pequeñas (bloques de 72–256
líneas); rackai tiene instrumentos completos pulidos:

| Área | Kit | rackai | Hueco de calidad |
|---|---|---|---|
| Oscilador | PolyBLEP saw/pulse | PolyBLEP/BLAMP + ComplexRotator + drift por voz | drift y BLAMP no se usan en bloques |
| Filtro | ZDF ladder/SVF copiados | idem + oversampling alrededor | sin oversampler en el kit |
| FM | 4 ops, 154 líneas | `rackai-fm-synth` lib 105,8 KB + DX7 sysex, capas, controladores | lejos: algoritmos, escalado, presets |
| Wavetable | 8 frames procedurales, morph | 124,9 KB: 8 bancos×64 ondas band-limited, DAC 8/12 bit, SSM2044, 3 envolventes | lejos |
| Aditivo | 32 parciales | 64 armónicos × fotogramas, resíntesis DFT de muestra, formantes | cerca en síntesis, lejos en resíntesis |
| Granular | 32 granos | 128 granos, 8 emisores, estéreo, ventanas | cerca |
| Drum | kick/snare/hat, 135 líneas | engine 65,6 KB + voice 51 KB + params 27,8 KB | lejos |
| CZ/PD | 72 líneas | lib 26,3 KB + presets clásicos 129 KB (privado) | lejos |
| Efectos | delay/reverb/chorus/comp en 256 líneas | ~40 efectos: FDN y convolución, limiter, EQ, wah, space echo, NAM amp… | lejos en catálogo, cerca en lo básico |
| Voces | robo oldest-releasing→oldest, unison, smoother (copiados) | idem vía synth-api | paridad en gestión de voces |

Lo copiado (dsp, synth-api) conserva las técnicas: ZDF, ADAA,
PolyBLEP, drift, suavizado, robo de voces. Lo nuevo de hoy no las
aplica todas: bloques sin drift, sin oversampling, sin suavizado de
parámetros propio.

## 3. Lógica

Kit: secuenciador de pasos con probabilidad/swing (290 líneas),
euclídeo, arpegiador básico, escalas mayor/menor con cuantización,
divisor de reloj. Rackai: `step_sequencer.rs` 46,2 KB (polimetría,
condiciones, importación MIDI), arpegiador 17,8 KB + ribbon,
`rackai-chord-scales` ~110 KB (armonizador, progresiones, bancos),
automatización con player 21,3 KB, mixer 66 KB. Veredicto: cerca en
lo elemental, lejos en profundidad musical.

## 4. Veredicto y qué portar, por prioridad

- Paridad: base copiada (dsp/synth-api/protocolo podado), gestión de
  voces, NAM (validado 0,9981 contra render de referencia).
- Cerca: granular, aditivo básico, secuenciador/euclídeo, efectos
  básicos, patchbay/transporte UI.
- Lejos: FM, wavetable, drum, CZ, catálogo de efectos, armonía,
  runtime RT del grafo, mixer/automatización que suena.

Portar de rackai al kit, en orden:
1. `oversample.rs` de rackai-dsp (genérico, sin identidad) y usarlo
   en ladder/waveshaper de bloques.
2. `golden.rs` + `presetgen.rs` de synth-api: garantía de no perder
   calidad al refactorizar y bancos sin presets privados.
3. `multimode.rs`: componer caras sin reescribir DSP.
4. Drift + suavizado aplicados en los bloques nuevos; BLAMP en
   triángulo.
5. Técnicas sueltas de motores, reescritas genéricas: resíntesis
   aditiva, emisores granulares estéreo, escalado FM por operador.
6. Lógica: condiciones de paso y polimetría del secuenciador,
   armonizador de chord-scales como bloque genérico.

No debe salir de rackai: instrumentos con identidad (PPG, DX7, CZ,
Juno, MS-20…), presets de fábrica y clásicos, samples/kits, bancos
de acordes con nombre, modelos NAM y cualquier asset. Del kit hacia
fuera solo primitivas y técnicas genéricas.
