# Changelog

All notable changes to Sinter Kit. The format follows
[Keep a Changelog](https://keepachangelog.com/); versions follow SemVer
once the API stabilises — 0.x may still break.

## [Unreleased]

### Added

- **NAM fast backend, on by default**: `sinter-kit-nam` now defaults
  to `FastNamAmp` on NeuralAmpModeler-rs 5.0 (Apache-2.0), measured
  3.8x-22x faster than the built-in engine on local A2 models with
  correlation 1.000000 (EG-IPT A2-Lite 509->133 us/block, 6505 full
  2189->98 us/block). It only compiles where it runs — aarch64
  (NEON) or x86_64 built with AVX2 (x86-64-v3); on WASM, Android and
  generic x86 the portable built-in engine takes over automatically.
  Opt out with `--no-default-features`.

- **Instruments and audio-ui coverage close-out**: twelve registered
  instruments in `sinter-kit-dsp::instruments` (`create_instrument`,
  own presets, keyboard/pad surfaces) built on the existing voices —
  poly and mono synths, tine electric piano, nine-drawbar organ with
  percussion/key click/rotary, string machine, three-track tape keys
  with wow/flutter, Karplus-Strong guitar with palm mute, eight-pad
  drum synth, polyphonic FM, sixteen-slice sampler over a
  self-synthesised loop, pocket synth and wave-shaper synth — with
  matching `studio_dark` panels (`instrument_panel`), an offline
  phrase example with peak/RMS per instrument, golden fingerprints,
  a contact-sheet demo (`demo/panel-audio-ui.png`) and the full
  87-component coverage table in `spec/audio-ui-coverage.md`
  (15 pre-existing, 67 new across the four families, 5 partial).

- **Application UI layer**: nine DAW components in `sinter-kit-ui`,
  declarable in Rust DSL (builder and `panel!` macro) and YAML, with
  gesture and keyboard in `PanelController` and themed vector drawing —
  session clip matrix (stopped/queued-blinking/playing-with-progress/
  recording states, bar-quantized launch, scenes, track headers with
  mute/solo/arm and mini meter), automation lanes (draggable
  breakpoints, per-segment curve handles, add/remove, hover tooltip,
  `value_at`), browser tree (expand/collapse, typed search with
  ancestors, drag ghost), preset list (category chips, favorite,
  prev/next), context menu (shortcuts, check, separator, disabled),
  modal dialog (veil, Tab focus, Esc), dropdown (type-ahead) and
  editable number field (vertical drag, typing with Enter/Esc, range
  bar), plus a horizontal device chain (bypass LED, collapse,
  drag reorder). Mini-DAW demo from YAML: `app` example
  (`demo/panel-app.png`).

- **Real-time graph runtime**: `sinter-kit-graph` now executes its
  declared graph — DSP block nodes (osc, synth, filter, VCA, env, LFO,
  delay, reverb, drive, noise, gain, chorus, compressor, output),
  preallocated buffers, atomic parameters from the control thread,
  explicitly declared one-block feedback (|gain| ≤ 0.95; any other
  cycle is rejected), external nodes registered by the app (NAM adapter
  in tests, no graph→NAM dependency) and `SynthEngine` so it plugs into
  the thin engine. Modular patch from patchbay-style edges renders
  offline to WAV (`graph_offline` example, peak/RMS printed); measured
  ≈90 µs per 128-sample block at 48 kHz on the shared VM (≈3.4 % of
  the 2,667 µs budget, release). Zero-allocation `process` and a golden
  render fingerprint are tested. Monophonic; events apply at block
  start; no CV modulation routing yet (env/LFO act on audio or emit
  control signal).

- **LCD firmware support**: `sinter-kit-lcd` framebuffer
  (RGB565/RGB888/mono, rotation, dirty-region flush) rasterising a
  declared subset of the display list; ST7789/ILI9341 SPI, SSD1306 I2C
  OLED and HD44780 character drivers behind bus traits, Linux fbdev
  and DRM/KMS dumb buffer, rppal adapters for Raspberry Pi, encoder
  UI (pages, scrolling list, meters, waveform) and a PNG simulator
  (`demo/lcd-sim.png`). No real hardware verified yet; see
  `docs/lcd-firmware.md`.

- **Host layer and compilation toolset**: `sinter-kit-host` with the
  `ExportableInstrument` contract (audio in/out, MIDI, named parameters,
  state save/load) and adapters for standalone (cpal + midir + wgpu
  panel), CLAP/VST3 (nice-plug, dynamic parameters), web/WASM
  (wasm-bindgen + Canvas2D panel) and Android (Java Activity +
  AudioTrack + Canvas panel + USB MIDI over JNI, no NDK, following
  rackai's `android/` pattern); `sinter-kit` CLI with `new`,
  `build --target standalone|clap|vst3|web|android` and `package`
  (zip). Template instrument is exportable; its APK builds, signs
  and verifies here (1,240 KiB, arm64 + x86_64). iOS/AUv3 is
  documented structure only (`templates/ios/`): no Mac, no build.
  Honest verification matrix in `docs/exporting.md` (no real
  DAW/GPU/browser/phone tested yet).

- **Oversampling, golden renders, drift**: polyphase 2×/4×/8× oversampler
  (half-band Kaiser ~90 dB, declared latency, no allocation) as a quality
  option on the new `Drive` block (2× default) and FM/wavetable/
  phase-distortion voices (off default); golden render fingerprints in
  `sinter-kit-synth-api` (`UPDATE_GOLDEN=1` to regenerate) with reference
  hashes for every synthesis block; analog drift (`drift_amount`, exact
  tuning at 0) and parameter smoothing with preset snap on oscillator,
  `SynthVoice`, FM, wavetable, phase-distortion and additive voices;
  deterministic factory-preset generation (`presetgen`). Measured alias:
  hard drive −25.7 dB → −47.9 dB at 2×, FM −4.9 dB → −20.0 dB at 4×
  (`oversample_bench` example).

- **DSP/logic blocks**: composable `blocks` in `sinter-kit-dsp`
  (PolyBLEP oscillator, white/pink noise, smoothed VCA, stereo delay,
  Freeverb-style reverb, chorus, feed-forward compressor, sample player,
  `SynthVoice`) and `sequencer` in `sinter-kit-logic` (step sequencer
  with probability/swing, Euclidean patterns, arpeggiator, scales with
  quantize/degrees, clock divider). No allocation in `process`.
  Example `blocks_synth`; gap inventory in `spec/blocks-backlog.md`.

- **Transport bar**: `transport_bar` component in `sinter-kit-ui` over
  the logic layer's `Transport`/`Tempo`/`TapTempo` — play/stop/record
  with record-arm blink in the model, bar.beat.sixteenth LCD, BPM field
  by vertical drag (Shift fine) with ± nudge, wheel, arrow keys and tap
  tempo, exclusive segmented quantize selector (1/4–1/32) and metronome
  toggle. Rust DSL (builder and `panel!` macro) and YAML
  (`transport: {...}`), themed vector drawing, gesture in
  `PanelController` plus `tick_transport` for position/blink. Example:
  `transport` (`demo/panel-transport.png`).

- **NAM**: `sinter-kit-nam` — Neural Amp Modeler inference for
  WaveNet A2/A2-Lite, SlimmableContainer (quality selection) and LSTM
  `.nam` models; real-time effect with input/output gain and bypass,
  no allocation in `process`, plugged into the thin engine
  (`SynthEngine` + `AudioInput` + `Parameterized`). Models load by
  path and are never bundled. Example: `nam_amp`. Unsupported
  architectures (ConvNet, Linear, FiLM, grouped, post-stack head)
  fail with a clear error.

## [0.1.0] — 2026-12-19

First public cut of the SDK. Early code; APIs are not stable yet.

### Added

- **Audio**: `sinter-kit-dsp`, `sinter-kit-synth-api` (generic engine
  events, segregated engine capabilities), `sinter-kit-module-sdk`,
  `sinter-kit-protocol`, thin `sinter-kit-engine` with an open registry,
  and `sinter-kit-graph` — a declared audio graph validated before it
  sounds.
- **Logic**: `sinter-kit-logic` — musical time, transport, serializable
  project document, MIDI routing and learn, undo/redo with gesture
  coalescing, versioned JSON/YAML persistence.
- **UI**: `sinter-kit-ui` — parameter model, gesture, themes as data,
  one vector display list; 18 knob models, faders, needle VU with real
  ballistics, classic buttons, LED/toggle/rotary/jack/LCD/pad/step row/
  XY/slider/LED meter/piano/pitch/mod, banana jacks, editors (piano
  roll, timeline, waveform), mixer strip, AHDSR and parametric EQ.
  Themes: classic hardware, modern flat, `classic_synth`, `west_coast`.
- **Renderers and hosts**: SVG reference renderer, `sinter-kit-wgpu`
  native renderer with winit example, `sinter-kit-web` WASM + Canvas2D
  with a thin React wrapper (`packages/react`).
- **Declarative format**: typed Rust DSL and multi-file YAML for panels
  and graphs, compiling to the same model as the API.
- **Template and examples**: `templates/instrument-app` (a sounding
  monosynth with a YAML panel) and compilable examples for every area.
- **Landing page**: Vite + Svelte site in `site/`, ready for Vercel.

189 passing tests across ten crates. Dual licensed MIT OR Apache-2.0.
