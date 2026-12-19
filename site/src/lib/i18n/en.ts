export const en = {
  metaTitle: 'Sinter Kit — SDK for audio instruments in Rust',
  metaDescription:
    'Sinter Kit — an open-source SDK for building professional audio applications and instruments in Rust: UI, audio and logic.',
  nav: { sdk: 'SDK', components: 'Components', declare: 'Declare', github: 'GitHub' },
  eyebrow: 'OPEN-SOURCE SDK · RUST · v0.1.0',
  headline: 'Build the whole instrument.',
  lede: 'Sinter Kit is an SDK for professional audio applications and instruments: hardware-feeling controls, real-time-safe audio contracts and DSP, and the musical logic in between — without reimplementing interaction, drawing, theming, transport, and document handling in every project.',
  ctaGithub: 'Get it on GitHub',
  ctaStart: 'Getting started',
  demoLabel: 'Interactive demo panel',
  knobLabel: 'CUTOFF',
  knobHint: 'drag · shift = fine · double-click resets',
  areasTitle: 'THREE AREAS, ONE SDK',
  areas: [
    {
      name: 'UI',
      text: 'Components, themes, gesture, and one display list that SVG, wgpu and WASM/Canvas2D render the same way. Controls that feel like real hardware, drawn as vector with one consistent light per theme.',
    },
    {
      name: 'Audio',
      text: 'Instrument contracts, DSP primitives, a thin engine with an open registry, a declared audio graph validated before it sounds, and NAM inference (WaveNet A2, SlimmableContainer, LSTM) as a real-time effect. Nothing allocates on the audio thread.',
    },
    {
      name: 'Logic',
      text: 'The part that neither draws nor sounds: musical time, transport, a serializable project document, MIDI routing and learn, undo/redo, and versioned persistence.',
    },
  ],
  areasNote:
    'Around them: hosts and tools — native wgpu with winit, WASM + Canvas2D with a thin React wrapper for Tauri and the web, an app template, and examples that compile. The same display list renders in SVG, wgpu, and canvas; the same model drives all three.',
  galleryTitle: 'COMPONENTS & THEMES',
  gallery: [
    { title: 'classic_synth theme', text: 'Black panel, white silkscreen, aluminium skirts, coloured rockers, wood cheeks.' },
    { title: 'west_coast theme', text: 'Brushed aluminium, blue knobs, banana jacks, corner screws.' },
    { title: '18 knob models', text: 'Chicken-head, knurled, skirted, faceted, winged, solid aluminium, bone…' },
    { title: 'Element catalogue', text: 'LEDs, toggles, rotary switches, jacks, LCD, pads, step rows, XY pad, piano, pitch and mod wheels.' },
    { title: 'Classic buttons', text: 'LED push, rocker, bat toggle, step key, membrane, latching selector — with faithful states.' },
    { title: 'Editors', text: 'Piano roll, timeline and waveform as document components with real editing gestures.' },
    { title: 'Mixer, envelope, EQ', text: 'Channel strips, AHDSR editor, and parametric EQ whose curve comes from real biquad coefficients.' },
  ],
  declareTitle: 'DECLARE PANELS AND GRAPHS',
  declareNote1:
    'Panels and audio graphs can be declared in multi-file YAML — or built with the typed Rust DSL, or programmed directly against the API. The declarative format is one piece of the SDK, not the centre: it declares, it does not program. When something does not fit, register a Rust component or node as the escape hatch.',
  declareNote2:
    'Start from the instrument template (cargo run -p instrument-app): a real monosynth whose YAML panel feeds its parameters, rendering audio and panel headless. Examples cover the DSL, YAML, knob catalogue, buttons, editors, mixer, themes, custom components, the offline audio graph, and project round-trips.',
  footer:
    'Early code, version 0.1.0 — APIs are not stable yet. 233 passing tests across thirteen crates. Dual licensed under MIT OR Apache-2.0.',
};

export type Messages = typeof en;
