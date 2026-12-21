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

#[test]
fn bind_device_param_forwards_param_change_events() {
    use sinter_kit_app::{AppBuilder, AppCommand, AudioEngineProvider, ParamOrigin};
    use sinter_kit_synth_api::{EngineEvent, EngineEventKind, SynthEngine};

    struct ParamEchoSynth {
        gain: f32,
    }

    impl SynthEngine for ParamEchoSynth {
        fn name(&self) -> &str {
            "ParamEcho"
        }
        fn prepare(&mut self, _sr: f32, _max_block: usize) {}
        fn process_block(
            &mut self,
            out_l: &mut [f32],
            out_r: &mut [f32],
            events: &[EngineEvent],
            _sr: f32,
        ) {
            for ev in events {
                if let EngineEventKind::ParamChange { index: 0, value } = ev.kind {
                    self.gain = value;
                }
            }
            for (l, r) in out_l.iter_mut().zip(out_r.iter_mut()) {
                *l += self.gain;
                *r += self.gain;
            }
        }
        fn note_on(&mut self, _note: u8, _velocity: f32) {}
        fn note_off(&mut self, _note: u8) {}
        fn reset(&mut self) {}
        fn active_voice_count(&self) -> usize {
            0
        }
    }

    let mut app = AppBuilder::new("auto-param")
        .with(AudioEngineProvider::new())
        .register_device("echo", Box::new(ParamEchoSynth { gain: 0.0 }))
        .bind_device_param("echo.gain", "echo", 0, 0.25)
        .build()
        .unwrap();

    // El valor por defecto (0.25) llega al primer bloque automáticamente.
    let (mut l, mut r) = ([0.0f32; 8], [0.0f32; 8]);
    app.process_block(&mut l, &mut r);
    assert!((l[0] - 0.25).abs() < 1e-6);

    // Un SetParam reenvía EngineEventKind::ParamChange sin hooks manuales.
    app.dispatch(AppCommand::SetParam {
        id: "echo.gain".into(),
        value: 0.75,
        origin: ParamOrigin::Api,
    })
    .unwrap();
    let (mut l2, mut r2) = ([0.0f32; 8], [0.0f32; 8]);
    app.process_block(&mut l2, &mut r2);
    assert!((l2[0] - 0.75).abs() < 1e-6);
}
