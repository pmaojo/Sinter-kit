# Sinter Kit

An open-source **SDK** for building professional audio applications and
instruments in Rust: libraries, a stable public API, examples, app
templates, and a declarative format for panels and audio graphs.

The goal: give any developer building a musical instrument the most
efficient, CPU/GPU-friendly way to put a truly professional visual layer on
it — controls that feel like real hardware, without reimplementing fine
interaction, drawing, and theming in every project.

## Start here

- [Getting started](docs/getting-started.md) — zero to a sounding
  instrument and a drawn panel, headless.
- [SDK overview](docs/sdk-overview.md) — layers, declarative format,
  stability and versioning, known limits.
- [App template](templates/instrument-app/README.md) — copy it to start
  a new instrument: `cargo run -p instrument-app`.
- [Examples](examples/README.md) — panel DSL, panel YAML, custom
  component, offline audio graph, native window.

## Status

**Early code.** Audio foundation crates live in `crates/`
(`sinter-kit-dsp`, `sinter-kit-synth-api`, `sinter-kit-module-sdk`,
`sinter-kit-protocol`, `sinter-kit-engine`, `sinter-kit-graph`), and the
visual components now render the same display list three ways:
`sinter-kit-ui` (model, gesture, themes, DSL/YAML, SVG reference),
`sinter-kit-wgpu` (native renderer + winit example) and
`sinter-kit-web` (WASM + Canvas2D, with a thin React wrapper in
`packages/react`). APIs are not stable yet.

## What it is

- **Visual UI components for audio**, not DSP: potentiometers (knobs),
  faders, and analogue needle VU meters with real ballistics are the MVP
  core.
- **Interchangeable themes** as a central requirement: runtime theme
  switching without recompiling, semantic design tokens
  (colour/material/typography), per-component skins, and themes as data
  third parties can publish. The MVP ships two example themes over the
  same demo panel — classic hardware and modern flat.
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
(standalone first, or plugin/web/Android from day one), Rust-only vs. a C
ABI, licence (MIT, Apache-2.0, or dual), and whether MIDI learn and
automation live in the library or only as hooks for the application.

## Licence

To be decided before the first code release — a permissive licence
(MIT, Apache-2.0, or dual MIT OR Apache-2.0) with clean assets only.
