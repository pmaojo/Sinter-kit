# sinter-kit-synth-api

Contratos DSP en tiempo real para Sinter Kit: núcleo RT `SynthEngine`
segregado de capacidades opcionales (`Parameterized`, `PresetBank`,
`ExtraSends`, `AudioInput`, `SampleHost`), eventos genéricos con destino
opaco (`EngineEvent`/`EngineId`), parámetros atómicos, envolventes, LFO,
matriz de modulación y gestión polifónica de voces.

Compila con `std` por defecto y en `no_std + libm` con
`--no-default-features`. Sin asignaciones ni bloqueos en `process_block`.

Licencia dual MIT OR Apache-2.0 (pendiente de confirmación final).
