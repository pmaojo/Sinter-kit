use super::*;
const PANEL: &str = "\
schema: 1
title: DEMO
theme: classic
rows:
  - - id: cutoff
      kind: knob
      model: chicken_head
      label: CUTOFF
      bind: filter.cutoff
      value: 0.72
    - id: master
      kind: vu_twin
      label: MASTER
      value: 0.8
      value_r: 0.74
";
#[test]
fn loads_panel_and_theme_tokens() {
    let (panel, theme) = load_panel(
        PANEL,
        Some("schema: 1\nbase: modern\ntokens:\n  accent: \"#ff0000\"\n"),
    )
    .unwrap();
    assert_eq!(panel.rows[0].len(), 2);
    assert_eq!(theme.accent, Color::rgb(255, 0, 0));
    assert_eq!(panel.theme_name, "modern");
}
#[test]
fn loads_classic_synth_rocker_cheeks_and_sections() {
    let yaml = "schema: 1\ntitle: SYNTH\ntheme: classic_synth\nwood_cheeks: true\n\
                    sections: [FILTER]\nrows:\n  - - id: mod\n      kind: rocker\n      \
                    model: teal\n      label: MODULATION\n      value: 1.0\n";
    let (panel, theme) = load_panel(yaml, None).unwrap();
    assert_eq!(theme.name, "classic_synth");
    assert!(panel.wood_cheeks);
    assert_eq!(panel.section(0), Some("FILTER"));
    assert!(matches!(
        panel.rows[0][0].kind,
        ComponentKind::Rocker(RockerModel::Teal)
    ));
}
#[test]
fn loads_west_coast_banana_and_blue_knob() {
    let yaml = "schema: 1\ntitle: SHIFT\ntheme: west_coast\nsections: [REFERENCE]\nrows:\n  - - {id: in, kind: banana_jack, color: \"#1e54b2\", label: in}\n    - {id: amount, kind: knob, model: smooth_matte, label: amount, value: 0.6}\n";
    let (panel, theme) = load_panel(yaml, None).unwrap();
    assert_eq!(theme.name, "west_coast");
    assert!(matches!(
        panel.rows[0][0].kind,
        ComponentKind::BananaJack(_)
    ));
    assert!(crate::draw_panel::draw_panel(&panel, &theme).shapes.len() >= 3);
}
#[test]
fn readable_errors() {
    assert!(load_panel("schema: 9\ntitle: X\nrows: []\n", None)
        .unwrap_err()
        .contains("esquema 9"));
    let bad = PANEL.replace("chicken_head", "inventado");
    assert!(load_panel(&bad, None)
        .unwrap_err()
        .contains("modelo de knob desconocido"));
    assert!(load_panel("esto: [no es panel", None).is_err());
}
#[test]
fn knob_catalog_models_parse_and_draw() {
    let names = "chicken_head knurled_alu skirted star_bakelite mini_color \
            faceted_skirt faceted_alu_top wedge_pointer fine_ribbed conical_skirt_alu \
            winged ribbed_silver_top chrome_skirt smooth_matte solid_alu \
            alu_skirt_triangle knurled_metal_slot bone_faceted"
        .split_whitespace();
    let theme = Theme::classic_synth();
    for name in names {
        let model = KnobModel::from_name(name, None).expect(name);
        let mut comp = Component::new("k", ComponentKind::Knob(model));
        comp.value = 0.62;
        let shapes = crate::draw_knob::draw_knob(
            &theme,
            crate::display::Rect::new(0.0, 0.0, 112.0, 134.0),
            &comp,
            model,
        );
        assert!(shapes.len() > 10, "{name}: {} formas", shapes.len());
    }
}
