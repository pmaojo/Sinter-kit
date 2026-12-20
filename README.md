# Sinter Kit

An open-source **SDK** for building professional audio applications and
instruments in Rust: libraries, a stable public API, examples, app
templates, and a declarative format for panels and audio graphs.

The goal: give any developer building a musical instrument the most
efficient, CPU/GPU-friendly way to build the whole thing — controls that
feel like real hardware, audio contracts and DSP that stay real-time
safe, and the musical logic in between — without reimplementing fine
interaction, drawing, theming, transport, and document handling in every
project.

The SDK has three areas, plus hosts and tools around them:

- **UI** — components, themes, gesture, and a display list that SVG,
  wgpu, and WASM/Canvas2D render the same way.
- **Audio** — instrument contracts, DSP primitives, a thin engine, a
  declared audio graph, and NAM (Neural Amp Modeler) inference:
  WaveNet A2/A2-Lite, SlimmableContainer and LSTM `.nam` models as a
  real-time effect that allocates nothing in `process`.
- **Logic** — the part that neither draws nor sounds: musical time,
  transport, a serializable project document, MIDI routing and learn,
  undo/redo, and versioned persistence. It depends on neither UI nor
  real-time audio; the UI projects the document and the engine plays it.

## Start here

- [Getting started](docs/getting-started.md) — zero to a sounding
  instrument and a drawn panel, headless.
- [SDK overview](docs/sdk-overview.md) — layers, declarative format,
  stability and versioning, known limits.
- [App template](templates/instrument-app/README.md) — copy it to start
  a new instrument: `cargo run -p instrument-app`.
- [Examples](examples/README.md) — panel DSL and YAML, knob catalogue,
  buttons, editors, mixer, themes, custom component, offline audio
  graph, NAM amp, project round-trip, native window.

## Status

**Early code, version 0.1.0, APIs not stable yet.** The workspace holds
233 passing tests across thirteen crates. Audio: `sinter-kit-dsp`,
`sinter-kit-synth-api`, `sinter-kit-module-sdk`, `sinter-kit-protocol`,
`sinter-kit-engine`, `sinter-kit-graph`, `sinter-kit-nam`. Logic: `sinter-kit-logic`.
UI: `sinter-kit-ui` (model, gesture, themes, DSL/YAML, SVG reference),
rendered the same way by `sinter-kit-wgpu` (native + winit example) and
`sinter-kit-web` (WASM + Canvas2D, with a thin React wrapper in
`packages/react`).

## What it is

- **A hardware-grade component catalogue**, drawn as vectors from
  scratch with one consistent light per theme: 18 knob models, faders,
  analogue needle VU meters with real ballistics, LEDs, membrane,
  latching, rocker and toggle switches, rotary selectors, jacks
  (including banana), LCD, pads, step rows, XY pad, piano keyboard,
  pitch and mod wheels — plus editors with real document models: piano
  roll, timeline, waveform, mixer strip, AHDSR envelope, and a
  parametric EQ whose curve comes from real RBJ biquad coefficients.
  Every component has gesture and keyboard handling in the core, and is
  declarable from the Rust DSL and from YAML.
- **A device catalogue in the `studio_dark` theme**: 35 registered
  effects and 12 instruments (poly/mono synths, electric piano, organ
  with nine drawbars, string machine, tape keys, guitar, drum synth,
  FM synth, slice sampler, pocket and wave-shaper synths), each a
  declarative definition with physical parameters, own presets, a
  sounding engine over the kit's voices and a generated panel with
  keyboard or pads. Coverage against the audio-ui.dev catalogue (87
  components) is tracked in
  [spec/audio-ui-coverage.md](spec/audio-ui-coverage.md).
- **Interchangeable themes** as a central requirement: runtime theme
  switching without recompiling, semantic design tokens
  (colour/material/typography), per-component skins, and themes as data
  third parties can publish. Four themes ship today: classic hardware,
  modern flat, `classic_synth`, `west_coast`, `orbital_poly`, and `micro_graphite`.
- **A starter/framework, not just widgets**: the ambition is that you can
  build anything with it — standalone apps, plugin editors, web, mobile —
  with hosts and renderers as replaceable adapters, not the product.
- **Renderer- and host-agnostic core**: widget state and interaction are
  testable headless, with no window and no GPU. wgpu is a candidate
  renderer; it is only the GPU API, and the library is everything above
  it.
- **Real-time safe by construction**: nothing from the library runs or
  allocates on the audio thread. Telemetry is atomic; UI-to-audio commands
  go through SPSC rings or atomics. No repaint at rest.

## Where it comes from

Sinter Kit shares the *starting point* of rackai, a private
DAW/groovebox suite — clean contracts and primitives for
parameters, transport, sequencing, mixing, and modules — without sharing
rackai itself: no instruments, samples, or presets. rackai is the first
real consumer, so the kit is dogfooded on a working DAW/groovebox suite
rather than designed in a vacuum.

## Performance budgets (requirements, not claims)

- 16.6 ms frame budget for the full demo panel (≥32 knobs, ≥16 faders,
  ≥8 VU meters) on declared modest hardware, measured with a reproducible
  benchmark.
- Zero allocations in the audio callback; no drawing cost at rest.
- A small, declared dependency graph for the renderer-free core. Every new
  dependency justifies what code of ours it removes.

## Open questions

Decisions still to make, listed in the requirements: MVP hosts
(standalone first, or plugin/web/Android from day one) and Rust-only vs.
a C ABI. Known limits are stated plainly in the
[SDK overview](docs/sdk-overview.md): the audio graph has a real-time
runtime (monophonic, no CV modulation routing yet), there is no public
component/node registry, and the full editor↔project adapter is
migration work, not done.

## Licence

Dual MIT OR Apache-2.0 (see `LICENSE-MIT` and `LICENSE-APACHE`), with
clean assets only: every model is drawn from scratch as vectors, no
third-party samples, presets, or artwork.
