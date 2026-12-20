# Cobertura audio-ui.dev → Sinter Kit

Implementación propia (sin código ni assets de terceros) del catálogo de
audio-ui.dev, con el tema `studio_dark` (`theme_studio.rs`) como lenguaje
visual común de lo nuevo. Cuenta: 87 componentes (29 elementos + 11
workstation + 35 efectos + 12 instrumentos). Arrangement, Audio Editor y
Sound Readouts del sitio son bloques/aplicaciones compuestas, fuera de
esta cuenta; en el kit se cubren con Timeline/SessionGrid, Waveform y
`SoundReadout` respectivamente.

Resumen: 15 ya existían, 67 nuevos en las familias 1–4, 5 parciales.

## Elementos · Controles

| Componente | Estado | Dónde vive |
|---|---|---|
| Knob | ya existía | `ComponentKind::Knob` (18 modelos), `draw_knob*` |
| Fader | ya existía | `ComponentKind::Fader`, `draw_fader*` |
| XY Pad | ya existía | `ComponentKind::XyPad`, `draw_xy` |
| Envelope | ya existía | `ComponentKind::Envelope` + `EnvelopeDoc`, `draw_curves` |
| Parameter Field | nuevo (familia 1) | `FieldKind::Parameter`, `fields.rs`/`draw_fields` |
| Slider Field | nuevo (familia 1) | `FieldKind::Slider` |
| Choice Field | nuevo (familia 1) | `FieldKind::Choice` |
| Switch Field | nuevo (familia 1) | `FieldKind::Switch` |
| Select Field | nuevo (familia 1) | `FieldKind::Select` |
| Range Field | nuevo (familia 1) | `FieldKind::Range` |
| Text Field | nuevo (familia 1) | `FieldKind::Text` |
| Color Field | nuevo (familia 1) | `FieldKind::Color` |
| Action Field | nuevo (familia 1) | `FieldKind::Action` |
| Vector Field | parcial | sin kind propio: componible con 2–4 Parameter Fields enlazados |
| XY Field | parcial | sin kind propio: `XyPad` + Parameter Fields X/Y |
| Angle Field | parcial | sin kind propio: Parameter Field en grados + knob |
| Monitor Field | parcial | sin kind propio: Value Display + Spectrum Analyzer |
| Rocker Switch | ya existía | `ComponentKind::Rocker`, `draw_rocker` |
## Elementos · Teclados y pads

| Componente | Estado | Dónde vive |
|---|---|---|
| Piano | ya existía | `ComponentKind::Piano` (2 octavas), `draw_keys` |
| Pad | nuevo (familia 2) | `Pad` ya existía; rejilla `PadGrid`+choke en `live_displays.rs` |
## Elementos · Displays

| Componente | Estado | Dónde vive |
|---|---|---|
| Meter | ya existía | `ComponentKind::LedMeter` con peak hold |
| Needle Meter | ya existía | `ComponentKind::VuTwin` (VU doble), `draw_vu` |
| LED | ya existía | `ComponentKind::Led`/`LedButton` |
| LCD | ya existía | `ComponentKind::Lcd`/`MiniLcd`, `draw_displays` |
| Value Display | nuevo (familia 1) | `FieldKind::ValueDisplay`, `value_format.rs` |
| Waveform | ya existía | `ComponentKind::Waveform` + `WaveformDoc` (incl. espectrograma) |
| Plot | nuevo (familia 2) | `ComponentKind::Plot` + `PlotDoc`, `draw_plot` |
| Spectrum Analyzer | nuevo (familia 2) | `ComponentKind::SpectrumAnalyzer`, `live_displays.rs` |
| Tuner | nuevo (familia 2) | `ComponentKind::Tuner`, `live_displays.rs` |
## Workstation

| Componente | Estado | Dónde vive |
|---|---|---|
| Piano Roll | ya existía | `ComponentKind::PianoRoll`, `piano_roll.rs` |
| Sequencer | ya existía | `ComponentKind::StepRow` (16 pasos + playhead) |
| Scale Menu | nuevo (familia 2) | `ComponentKind::ScaleMenu`, `note_menu.rs` |
| Note Find | nuevo (familia 2) | `ComponentKind::NoteFind`, `note_find.rs` |
| Note Edit Menu | nuevo (familia 2) | `ComponentKind::NoteEditMenu`, `note_menu.rs` |
| Transport | ya existía | `ComponentKind::TransportBar`, `transport_bar.rs` |
| Scrubber | nuevo (familia 2) | `ComponentKind::Scrubber`, `live_displays.rs` |
| Mixer | nuevo (familia 2) | `ComponentKind::Mixer` (mesa completa), `mixer.rs`/`draw_mixer_full` |
| Device Chain | ya existía | `ComponentKind::DeviceChain` (capa aplicación) |
| Device Browser | nuevo (familia 2) | `ComponentKind::DeviceBrowser`, `device_browser.rs` |
| Rack | nuevo (familia 2) | `ComponentKind::Rack` (cadenas + 8 macros), `rack.rs` |
## Dispositivos · Efectos

| Componente | Estado | Dónde vive |
|---|---|---|
| Compressor | nuevo (familia 3) | `create_effect("compressor")` en `sinter-kit-dsp::devices` + `effect_panel("compressor")` |
| Multiband Compressor | nuevo (familia 3) | `create_effect("multiband_compressor")` en `sinter-kit-dsp::devices` + `effect_panel("multiband_compressor")` |
| Limiter | nuevo (familia 3) | `create_effect("limiter")` en `sinter-kit-dsp::devices` + `effect_panel("limiter")` |
| Gate | nuevo (familia 3) | `create_effect("gate")` en `sinter-kit-dsp::devices` + `effect_panel("gate")` |
| Expander | nuevo (familia 3) | `create_effect("expander")` en `sinter-kit-dsp::devices` + `effect_panel("expander")` |
| Ducker | nuevo (familia 3) | `create_effect("ducker")` en `sinter-kit-dsp::devices` + `effect_panel("ducker")` |
| Compander | nuevo (familia 3) | `create_effect("compander")` en `sinter-kit-dsp::devices` + `effect_panel("compander")` |
| Unlimiter | nuevo (familia 3) | `create_effect("unlimiter")` en `sinter-kit-dsp::devices` + `effect_panel("unlimiter")` |
| De-esser | nuevo (familia 3) | `create_effect("deesser")` en `sinter-kit-dsp::devices` + `effect_panel("deesser")` |
| Transient Shaper | nuevo (familia 3) | `create_effect("transient_shaper")` en `sinter-kit-dsp::devices` + `effect_panel("transient_shaper")` |
| Equalizer | nuevo (familia 3) | `create_effect("equalizer")` en `sinter-kit-dsp::devices` + `effect_panel("equalizer")` |
| Channel EQ | nuevo (familia 3) | `create_effect("channel_eq")` en `sinter-kit-dsp::devices` + `effect_panel("channel_eq")` |
| Graphic EQ | nuevo (familia 3) | `create_effect("graphic_eq")` en `sinter-kit-dsp::devices` + `effect_panel("graphic_eq")` |
| Tilt EQ | nuevo (familia 3) | `create_effect("tilt_eq")` en `sinter-kit-dsp::devices` + `effect_panel("tilt_eq")` |
| Exciter | nuevo (familia 3) | `create_effect("exciter")` en `sinter-kit-dsp::devices` + `effect_panel("exciter")` |
| Bass Enhancer | nuevo (familia 3) | `create_effect("bass_enhancer")` en `sinter-kit-dsp::devices` + `effect_panel("bass_enhancer")` |
| Filter | nuevo (familia 3) | `create_effect("filter")` en `sinter-kit-dsp::devices` + `effect_panel("filter")` |
| Overdrive | nuevo (familia 3) | `create_effect("overdrive")` en `sinter-kit-dsp::devices` + `effect_panel("overdrive")` |
| Saturator | nuevo (familia 3) | `create_effect("saturator")` en `sinter-kit-dsp::devices` + `effect_panel("saturator")` |
| Distortion | nuevo (familia 3) | `create_effect("distortion")` en `sinter-kit-dsp::devices` + `effect_panel("distortion")` |
| Redux | nuevo (familia 3) | `create_effect("redux")` en `sinter-kit-dsp::devices` + `effect_panel("redux")` |
| Lo-fi | nuevo (familia 3) | `create_effect("lofi")` en `sinter-kit-dsp::devices` + `effect_panel("lofi")` |
| Delay | nuevo (familia 3) | `create_effect("delay")` en `sinter-kit-dsp::devices` + `effect_panel("delay")` |
| Reverb | nuevo (familia 3) | `create_effect("reverb")` en `sinter-kit-dsp::devices` + `effect_panel("reverb")` |
| Chorus | nuevo (familia 3) | `create_effect("chorus")` en `sinter-kit-dsp::devices` + `effect_panel("chorus")` |
| Phaser | nuevo (familia 3) | `create_effect("phaser_flanger")` en `sinter-kit-dsp::devices` + `effect_panel("phaser_flanger")` (phaser/flanger en un dispositivo) |
| Auto Pan | nuevo (familia 3) | `create_effect("auto_pan")` en `sinter-kit-dsp::devices` + `effect_panel("auto_pan")` |
| Vibe | nuevo (familia 3) | `create_effect("vibe")` en `sinter-kit-dsp::devices` + `effect_panel("vibe")` |
| Wah | nuevo (familia 3) | `create_effect("wah")` en `sinter-kit-dsp::devices` + `effect_panel("wah")` |
| Frequency Shifter | nuevo (familia 3) | `create_effect("frequency_shifter")` en `sinter-kit-dsp::devices` + `effect_panel("frequency_shifter")` |
| Rotary | nuevo (familia 3) | `create_effect("rotary")` en `sinter-kit-dsp::devices` + `effect_panel("rotary")` |
| Stutter | nuevo (familia 3) | `create_effect("stutter")` en `sinter-kit-dsp::devices` + `effect_panel("stutter")` |
| Utility | nuevo (familia 3) | `create_effect("utility")` en `sinter-kit-dsp::devices` + `effect_panel("utility")` |
| Mid/Side | nuevo (familia 3) | `create_effect("mid_side")` en `sinter-kit-dsp::devices` + `effect_panel("mid_side")` |
| Binaural Panner | nuevo (familia 3) | `create_effect("binaural_panner")` en `sinter-kit-dsp::devices` + `effect_panel("binaural_panner")` |
## Dispositivos · Instrumentos

| Componente | Estado | Dónde vive |
|---|---|---|
| Poly Synth | nuevo (familia 4) | `create_instrument("poly_synth")` en `sinter-kit-dsp::instruments` + `instrument_panel("poly_synth")`; 8 voces sustractivas + chorus |
| Mono Synth | nuevo (familia 4) | `create_instrument("mono_synth")` en `sinter-kit-dsp::instruments` + `instrument_panel("mono_synth")`; glide + legato |
| Electric Piano | nuevo (familia 4) | `create_instrument("electric_piano")` en `sinter-kit-dsp::instruments` + `instrument_panel("electric_piano")`; tine FM + bell + trémolo |
| Organ | nuevo (familia 4) | `create_instrument("organ")` en `sinter-kit-dsp::instruments` + `instrument_panel("organ")`; 9 drawbars + percusión/click/rotary |
| String Machine | nuevo (familia 4) | `create_instrument("string_machine")` en `sinter-kit-dsp::instruments` + `instrument_panel("string_machine")`; 4 registros + ensemble |
| Tape Keys | nuevo (familia 4) | `create_instrument("tape_keys")` en `sinter-kit-dsp::instruments` + `instrument_panel("tape_keys")`; 3 pistas flutes/strings/choir, wow/flutter |
| Guitar | nuevo (familia 4) | `create_instrument("guitar")` en `sinter-kit-dsp::instruments` + `instrument_panel("guitar")`; Karplus-Strong + palm mute |
| Drum Synth | nuevo (familia 4) | `create_instrument("drum_synth")` en `sinter-kit-dsp::instruments` + `instrument_panel("drum_synth")`; 8 pads: kick/snare/clap/hats/tom/rim/cymbal |
| FM Synth | parcial | `create_instrument("fm_synth")` en `sinter-kit-dsp::instruments` + `instrument_panel("fm_synth")`; 6 × FmVoice, 4 algoritmos (parcial: upstream declara 8) |
| Sampler | nuevo (familia 4) | `create_instrument("sampler")` en `sinter-kit-dsp::instruments` + `instrument_panel("sampler")`; 16 slices de loop propio, one-shot/gate |
| Pocket Synth | nuevo (familia 4) | `create_instrument("pocket_synth")` en `sinter-kit-dsp::instruments` + `instrument_panel("pocket_synth")`; oscilador+filtro+volumen, pad |
| Wave Shaper Synth | nuevo (familia 4) | `create_instrument("wave_shaper_synth")` en `sinter-kit-dsp::instruments` + `instrument_panel("wave_shaper_synth")`; 2 osc desafinados → tanh/fold, pad |

## Parciales, en claro

- **Vector/XY/Angle/Monitor Field**: sin kind propio; se componen con
  Parameter Fields, XY Pad, knob y Value Display/Spectrum existentes.
- **FM Synth**: 4 algoritmos del `FmVoice` del kit frente a los 8 que
  declara el catálogo; operadores, feedback y presets completos.

Demo visual de la familia 4: `demo/panel-audio-ui.png` (ejemplo
`audio_ui_demo` de `sinter-kit-ui`). Frases offline con pico/RMS:
ejemplo `instruments` de `sinter-kit-dsp`; huellas golden en
`crates/sinter-kit-dsp/tests/golden_instruments.rs`.
