export const repo = 'https://github.com/pmaojo/Sinter-kit';

export const galleryImages = [
  '/img/panel-classic-synth.svg',
  '/img/panel-west-coast.svg',
  '/img/panel-orbital.svg',
  '/img/knob-catalog.svg',
  '/img/panel-elements.svg',
  '/img/panel-buttons.svg',
  '/img/panel-editors.svg',
  '/img/panel-mixer.svg',
];

export const yamlExample = `schema: 1
title: SINTER SYNTH
theme: classic_synth
wood_cheeks: true
rows:
  - - id: cutoff
      kind: knob
      model: skirted
      label: CUTOFF
      bind: filter.cutoff
      value: 0.68
    - id: resonance
      kind: knob
      model: skirted
      label: RESONANCE
      bind: filter.resonance
      value: 0.42
    - id: glide
      kind: rocker
      model: teal
      label: GLIDE
      bind: osc.glide
      value: 0.0`;
