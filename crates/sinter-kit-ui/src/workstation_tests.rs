//! Tests de la familia workstation: YAML declarativo con
//! `studio_dark`, dibujo de cada componente y gesto/teclado por el
//! controlador (lane de velocidad, scrub, macros, menús).

use crate::component::{Component, ComponentKind};
use crate::draw_component::draw_component;
use crate::editors::EditorDoc;
use crate::interactive::PanelController;
use crate::panel::Panel;
use crate::theme::Theme;
use crate::yaml::load_panel;

#[test]
fn yaml_declares_workstation_family() {
    let yaml = r##"
schema: 1
title: WS
theme: studio_dark
rows:
  - - id: roll
      kind: piano_roll
      scale: {root: 9, kind: minor}
      notes:
        - {start: 0.0, len: 1.0, midi: 57, velocity: 0.9, chance: 0.5}
  - - id: scrub
      kind: scrubber
      scrubber: {len_beats: 64.0, position_beats: 16.0, loop_region: [16.0, 32.0]}
    - id: rack
      kind: rack
      rack:
        macros:
          - name: Cutoff
            value: 0.7
            mappings: [{target: "chain0.filter.cutoff", min: 0.1, max: 1.0, curve: exp}]
        chains:
          - name: Dry
            devices: [{name: Ladder, kind: FILTER}]
  - - id: shelves
      kind: device_browser
      shelves:
        query: delay
        shelves:
          - name: FX
            items: [{name: Tape Echo, kind: DELAY, tags: [dub]}]
    - id: desk
      kind: mixer
      mixer:
        channels:
          - {name: Kick, sends: [0.2, 0.0]}
          - {name: Keys, sends: [0.6, 0.4], sends_pre: [true, false]}
        returns: [{name: Reverb}, {name: Delay}]
  - - id: level
      kind: sound_readout
      readout: {label: MASTER, format: level_db, value: -6.0}
    - id: scale
      kind: scale_menu
      scale: {root: 2, kind: dorian}
    - id: edit
      kind: note_edit_menu
      scale: {root: 2, kind: dorian, grid_beats: 0.5}
    - id: find
      kind: note_find
      scale: {find_mode: out_of_scale}
  - - id: transport
      kind: transport_bar
      transport: {bpm: 124.0, loop_region: [0.0, 16.0], punch_region: [4.0, 12.0], count_in_bars: 1}
"##;
    let (panel, theme) = load_panel(yaml, None).unwrap();
    assert_eq!(theme.name, "studio_dark");
    let roll = &panel.rows[0][0];
    let Some(EditorDoc::PianoRoll(doc)) = &roll.editor else {
        panic!("piano roll");
    };
    assert_eq!(doc.notes[0].chance, 0.5);
    assert!(doc.scale.is_some() && doc.velocity_lane);
    let desk = panel
        .rows
        .iter()
        .flatten()
        .find(|c| c.id == "desk")
        .unwrap();
    let Some(EditorDoc::MixerDesk(mixer)) = &desk.editor else {
        panic!("mesa");
    };
    assert!((mixer.return_input(0) - 0.8).abs() < 1e-6);
    let transport = panel
        .rows
        .iter()
        .flatten()
        .find(|c| c.id == "transport")
        .unwrap();
    let Some(EditorDoc::Transport(bar)) = &transport.editor else {
        panic!("transporte");
    };
    assert!(bar.transport.loop_region.is_some());
    assert!(bar.transport.punch_region.is_some());
    assert_eq!(bar.count_in_bars, 1);
    // Todo dibuja con el tema de estudio.
    let layout = panel.layout();
    for (comp, cell) in panel.rows.iter().flatten().zip(layout) {
        assert!(
            draw_component(&theme, cell, comp).len() > 5,
            "{} dibuja",
            comp.id
        );
    }
}

#[test]
fn controller_velocity_lane_scrub_and_keys() {
    let mut panel = Panel::new("WS");
    panel.rows.push(vec![
        Component::new("roll", ComponentKind::PianoRoll),
        Component::new("scrub", ComponentKind::Scrubber),
        Component::new("rack", ComponentKind::Rack),
    ]);
    let mut ctl = PanelController::new(panel, Theme::by_name("studio_dark").unwrap());
    // Nota y pintura de velocidad en el lane.
    if let Some(EditorDoc::PianoRoll(doc)) = &mut ctl.panel.get_mut("roll").unwrap().editor {
        doc.add_note(1.0, 60, 1.0, 0.9);
    }
    let cell = ctl.panel.layout()[0];
    let lane = crate::draw_piano_roll::velocity_lane_area(cell);
    let x = lane.x + 44.0; // beat 1
    assert!(!ctl.pointer_down(x, lane.y + lane.h - 2.0, 0).is_empty());
    ctl.pointer_up();
    let Some(EditorDoc::PianoRoll(doc)) = &ctl.panel.get_mut("roll").unwrap().editor else {
        panic!("roll");
    };
    assert!(doc.notes[0].velocity < 0.2, "lane pinta velocidad baja");
    // Tecla Q cuantiza la nota seleccionada/todas.
    ctl.focus_id = Some("roll".into());
    assert!(!ctl.key("q", false).is_empty());
    // Scrubber: clic busca y flechas saltan compases.
    let cell = ctl.panel.layout()[1];
    let area = crate::draw_workstation::scrub_area(cell);
    ctl.pointer_down(area.x + area.w / 2.0, area.y + 10.0, 0);
    ctl.pointer_up();
    ctl.focus_id = Some("scrub".into());
    ctl.key("ArrowRight", false);
    let Some(EditorDoc::Scrubber(doc)) = &ctl.panel.get_mut("scrub").unwrap().editor else {
        panic!("scrub");
    };
    assert_eq!(doc.position_beats, 36.0);
    // Rack: tecla 1 + flecha sube el macro.
    ctl.focus_id = Some("rack".into());
    ctl.key("1", false);
    ctl.key("ArrowUp", false);
    let Some(EditorDoc::Rack(doc)) = &ctl.panel.get_mut("rack").unwrap().editor else {
        panic!("rack");
    };
    assert!(doc.macros[0].value > 0.5);
}
