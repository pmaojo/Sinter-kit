use crate::color::Color;
#[test]
fn macro_builds_panel() {
    let panel = crate::panel! {
        title: "TEST",
        theme: "classic",
        row {
            knob cutoff ChickenHead label "CUTOFF" bind "filter.cutoff" value 0.72;
            knob_color drive (Color::rgb(210, 52, 44)) label "DRIVE" value 0.4;
            vu master label "MASTER" value 0.8 value_r 0.74;
        }
        row {
            fader level MixerConcave label "LEVEL" bind "amp.level" value 0.65;
            rocker glide Teal label "GLIDE" bind "osc.glide" value 1.0;
        }
    }
    .unwrap();
    assert_eq!(panel.rows.len(), 2);
    assert_eq!(panel.rows[0][0].binding.as_deref(), Some("filter.cutoff"));
    assert!((panel.rows[0][0].value - 0.72).abs() < 1e-6);
}
#[test]
    #[rustfmt::skip]
    fn orbital_pieces_declare_in_dsl() {
        let panel = crate::dsl::PanelBuilder::new("ORBITAL").theme("orbital_poly")
            .section_row("PRESETS", |r| {
                r.preset_button("p1", Color::rgb(222, 48, 40)).label("1");
                r.led_display("patch", "P.01").label("PATCH");
                r.fader("cutoff", crate::component::FaderModel::SlimColor(Color::rgb(244, 110, 28)));
            }).build().unwrap();
        assert_eq!(panel.theme_name, "orbital_poly");
        assert_eq!(panel.rows[0][1].text, "P.01");
    }
