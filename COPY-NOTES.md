# Notas de la primera copia desde rackai (2026-12-18)

- Fuente: snapshot de texto `~/workspace/rackai-rs-full`, main antiguo
  `c115449`. **No es el main actual de rackai-rs**; antes de publicar hay
  que re-auditar contra main vigente o aceptar esta foto.
- Copiados y renombrados: `rackai-dsp`, `rackai-module-sdk`,
  `rackai-protocol`, `rackai-synth-api`. Nuevo: `sinter-kit-engine`
  (motor fino con registro abierto; `rackai-core` no se copió).
- Cirugía SOLID: fuera `MpcEvent`/`EngineTarget` (roster cerrado de
  instrumentos) -> `EngineEvent` + `EngineId` opaco. `SynthEngine`
  segregado en núcleo RT + capacidades opcionales. Protocolo podado:
  fuera comandos MiniChord/Pad Perform.
- Norma 300 líneas/fichero aplicada partiendo por responsabilidad
  (tests extraídos, módulos `engine/`, `analysis/`, `voice/`,
  `voice_mode/`, dsp en `waveshape`/`filters`/`drift`).
- Sin samples, presets ni assets. Licencia dual MIT OR Apache-2.0
  declarada, pendiente de confirmación de Pelayo.
- Recortes: `drum_pad_id` (convención GM/MPC) no entra; el ejemplo y
  README de synth-api reescritos cortos. `PadSends` se conserva como
  vocabulario genérico de percusión.
