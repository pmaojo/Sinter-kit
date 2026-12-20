//! La tabla de paneles de la UI es un espejo del registro DSP:
//! este test (dev-dependency) impide que se desincronicen.

use sinter_kit_dsp::effect_registry;
use sinter_kit_ui::EFFECT_PANEL_DEFS;

#[test]
fn panel_table_mirrors_dsp_registry() {
    let registry = effect_registry();
    assert_eq!(registry.len(), EFFECT_PANEL_DEFS.len());
    for (dsp, panel) in registry.iter().zip(EFFECT_PANEL_DEFS) {
        assert_eq!(dsp.id, panel.id);
        assert_eq!(dsp.name, panel.name);
        assert_eq!(dsp.group.name(), panel.group);
        assert_eq!(dsp.params.len(), panel.params.len(), "{}", dsp.id);
        for (a, b) in dsp.params.iter().zip(panel.params) {
            assert_eq!(a.id, b.id, "{}", dsp.id);
            assert_eq!(a.label, b.label, "{}:{}", dsp.id, a.id);
            assert_eq!((a.min, a.max, a.default), (b.min, b.max, b.default));
            assert_eq!(a.unit, b.unit);
            assert_eq!(a.log, b.log);
        }
    }
}
