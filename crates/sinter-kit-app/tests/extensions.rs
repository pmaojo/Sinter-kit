//! Pruebas del registro público de extensiones UI y nodos DSP externos.

use sinter_kit_app::{ExtensionRegistry, UiComponentSpec};
use sinter_kit_graph::ExternalNode;

struct GainNode;

impl ExternalNode for GainNode {
    fn process(&mut self, left: &mut [f32], right: &mut [f32], params: &[f32], _sr: f32) {
        let g = params.first().copied().unwrap_or(1.0);
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            *l *= g;
            *r *= g;
        }
    }
}

#[test]
fn extension_registry_registers_ui_and_graph_nodes() {
    let mut reg = ExtensionRegistry::new();
    reg.register_ui_component(UiComponentSpec {
        kind: "xy_pad".into(),
        label: "XY Pad".into(),
        default_value: 0.5,
    });
    reg.register_graph_node("thirdparty.gain", vec!["gain".into()], || {
        Box::new(GainNode)
    });

    assert_eq!(reg.ui_component_kinds(), vec!["xy_pad"]);
    assert_eq!(reg.ui_component("xy_pad").unwrap().default_value, 0.5);
    assert_eq!(reg.graph_node_ids(), vec!["thirdparty.gain"]);

    let mut node = reg.instantiate_graph_node("thirdparty.gain").unwrap();
    let (mut l, mut r) = ([1.0f32; 4], [-0.5f32; 4]);
    node.process(&mut l, &mut r, &[0.5], 48_000.0);
    assert_eq!(l, [0.5; 4]);
    assert_eq!(r, [-0.25; 4]);
}
