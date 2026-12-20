//! La tabla de paneles de instrumentos es un espejo del registro
//! DSP: este test (dev-dependency) impide que se desincronicen.

use sinter_kit_dsp::{instrument_registry, Surface};
use sinter_kit_ui::INSTRUMENT_PANEL_DEFS;

#[test]
fn instrument_panel_table_mirrors_dsp_registry() {
    let registry = instrument_registry();
    assert_eq!(registry.len(), INSTRUMENT_PANEL_DEFS.len());
    for (dsp, panel) in registry.iter().zip(INSTRUMENT_PANEL_DEFS) {
        assert_eq!(dsp.id, panel.id);
        assert_eq!(dsp.name, panel.name);
        let surface = match dsp.surface {
            Surface::Keyboard => "keyboard",
            Surface::Pads => "pads",
            Surface::Pad => "pad",
        };
        assert_eq!(surface, panel.surface, "{}", dsp.id);
        assert_eq!(dsp.params.len(), panel.params.len(), "{}", dsp.id);
        for (a, b) in dsp.params.iter().zip(panel.params) {
            assert_eq!(a.id, b.id, "{}", dsp.id);
            assert_eq!(a.label, b.label, "{}:{}", dsp.id, a.id);
            assert_eq!((a.min, a.max, a.default), (b.min, b.max, b.default));
            assert_eq!(a.unit, b.unit);
            assert_eq!(a.log, b.log);
        }
        let presets: Vec<&str> = dsp.presets.iter().map(|p| p.name).collect();
        assert_eq!(presets, panel.presets, "{}", dsp.id);
    }
}
