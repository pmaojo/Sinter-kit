//! Runtime RT del grafo: suena, parámetros desde control, feedback
//! declarado estable y de un bloque, ciclo no declarado rechazado,
//! nodo externo NAM, motor fino y golden del patch modular.

use sinter_kit_engine::EngineHost;
use sinter_kit_graph::yaml::load_graph;
use sinter_kit_graph::{
    modular_patch, Connection, ExternalNode, Graph, GraphRuntime, Node, NodeKind,
};
use sinter_kit_nam::NamAmp;
use sinter_kit_synth_api::SynthEngine;

const SR: f32 = 48_000.0;

fn render(rt: &mut GraphRuntime, seconds: f32) -> (Vec<f32>, Vec<f32>) {
    let total = (SR * seconds) as usize;
    let (mut l, mut r) = (vec![0.0f32; total], vec![0.0f32; total]);
    for (cl, cr) in l.chunks_mut(128).zip(r.chunks_mut(128)) {
        rt.process(cl, cr);
    }
    (l, r)
}

fn peak_rms(buf: &[f32]) -> (f32, f32) {
    let peak = buf.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt();
    (peak, rms)
}

#[test]
fn modular_patch_sounds_and_golden() {
    let mut rt = GraphRuntime::build(&modular_patch()).unwrap();
    rt.prepare(SR, 128);
    rt.note_on(45, 0.9);
    let (l, r) = render(&mut rt, 1.0);
    let (peak, rms) = peak_rms(&l);
    assert!(l.iter().chain(&r).all(|s| s.is_finite()));
    assert!(
        peak > 0.05 && peak < 1.5 && rms > 0.01,
        "pico {peak} rms {rms}"
    );
    // Golden: si el sonido del patch cambia, regenerar con UPDATE_GOLDEN=1
    // y revisar el diff a oído, no a ciegas.
    let mut golden_rt = GraphRuntime::build(&modular_patch()).unwrap();
    let digest = sinter_kit_synth_api::render_engine(&mut golden_rt);
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/graph.txt");
    sinter_kit_synth_api::assert_golden_cases(&[("modular_patch".into(), digest)], path);
}

#[test]
fn param_from_control_thread_changes_sound() {
    let render_with_cutoff = |cutoff: f32| {
        let mut rt = GraphRuntime::build(&modular_patch()).unwrap();
        rt.prepare(SR, 128);
        // El mando viaja a otro hilo, como haría la UI.
        let handle = rt.param_handle("filter", "cutoff").unwrap();
        std::thread::spawn(move || handle.set(cutoff))
            .join()
            .unwrap();
        rt.note_on(69, 0.9);
        let (l, _) = render(&mut rt, 0.5);
        peak_rms(&l).1
    };
    let (dark, bright) = (render_with_cutoff(120.0), render_with_cutoff(9_000.0));
    assert!(
        bright > dark * 1.5,
        "cutoff debe oírse: oscuro {dark} brillante {bright}"
    );
    let rt = GraphRuntime::build(&modular_patch()).unwrap();
    assert!(rt.set_param("filter", "cutoff", 800.0));
    assert!(!rt.set_param("filter", "inventado", 1.0));
    assert!(!rt.set_param("fantasma", "cutoff", 1.0));
}

#[test]
fn undeclared_cycle_and_unknown_block_or_param_rejected() {
    let mut g = modular_patch();
    g.connections.push(Connection::new("verb", "osc"));
    let err = GraphRuntime::build(&g).err().unwrap().0;
    assert!(err.contains("ciclo"), "{err}");
    let mut g = modular_patch();
    g.nodes[0].engine = Some("theremin".into());
    assert!(GraphRuntime::build(&g)
        .err()
        .unwrap()
        .0
        .contains("desconocido"));
    let mut g = modular_patch();
    g.nodes[3].params.push(("brillo".into(), 1.0));
    let err = GraphRuntime::build(&g).err().unwrap().0;
    assert!(
        err.contains("parámetro desconocido") && err.contains("cutoff"),
        "{err}"
    );
}

#[test]
fn declared_feedback_stable_and_decays() {
    // Auto-feedback fuerte sobre un gain: acotado por construcción.
    let graph = Graph {
        nodes: vec![
            Node::new("osc", NodeKind::Instrument)
                .engine("osc")
                .param("level", 0.4),
            Node::new("loop", NodeKind::Effect)
                .engine("gain")
                .param("level", 0.6),
            Node::new("out", NodeKind::Output),
        ],
        connections: vec![
            Connection::new("osc", "loop"),
            Connection::new("loop", "out"),
            Connection::feedback("loop", "loop", 0.9),
        ],
    };
    let mut rt = GraphRuntime::build(&graph).unwrap();
    rt.prepare(SR, 128);
    rt.note_on(57, 0.9);
    let (l, _) = render(&mut rt, 2.0);
    let (peak, rms) = peak_rms(&l);
    assert!(
        l.iter().all(|s| s.is_finite()) && peak < 1.5 && rms > 0.01,
        "pico {peak}"
    );
    // Sin fuente, el lazo decae (no se autosostiene).
    assert!(rt.set_param("osc", "level", 0.0));
    let (tail, _) = render(&mut rt, 1.0);
    let (_, head_rms) = peak_rms(&tail[..SR as usize / 4]);
    let (_, tail_rms) = peak_rms(&tail[tail.len() - SR as usize / 4..]);
    assert!(tail_rms < head_rms * 0.5, "decae: {head_rms} -> {tail_rms}");
}

struct Impulse(bool);
impl ExternalNode for Impulse {
    fn process(&mut self, l: &mut [f32], r: &mut [f32], _p: &[f32], _sr: f32) {
        if !self.0 {
            l[0] += 1.0;
            r[0] += 1.0;
            self.0 = true;
        }
    }
}

#[test]
fn feedback_is_exactly_one_block_delay() {
    let graph = Graph {
        nodes: vec![
            Node::new("imp", NodeKind::Instrument).engine("impulse"),
            Node::new("loop", NodeKind::Effect)
                .engine("gain")
                .param("level", 1.0),
            Node::new("out", NodeKind::Output),
        ],
        connections: vec![
            Connection::new("imp", "loop"),
            Connection::new("loop", "out"),
            Connection::feedback("loop", "loop", 0.5),
        ],
    };
    let mut rt = GraphRuntime::with_externals(
        &graph,
        vec![(
            "impulse".into(),
            Box::new(Impulse(false)) as Box<dyn ExternalNode>,
        )],
    )
    .unwrap();
    rt.prepare(SR, 128);
    let (l, _) = render(&mut rt, 0.05);
    assert!(l[0] > 0.3, "impulso directo: {}", l[0]);
    assert!(l[64].abs() < 0.01, "sin eco dentro del bloque: {}", l[64]);
    assert!(l[128] > 0.15, "eco un bloque después: {}", l[128]);
    assert!(
        l[256] > 0.05 && l[256] < l[128],
        "eco decayendo: {}",
        l[256]
    );
}

/// Adaptador NAM como nodo externo: el grafo no depende de NAM; la app
/// registra el adaptador con el nombre que declara el nodo.
struct NamNode(NamAmp);
impl ExternalNode for NamNode {
    fn process(&mut self, l: &mut [f32], r: &mut [f32], params: &[f32], _sr: f32) {
        self.0
            .set_input_gain_db(params.first().copied().unwrap_or(0.0));
        self.0.process_in_place(l);
        r.copy_from_slice(l);
    }
    fn reset(&mut self) {
        SynthEngine::reset(&mut self.0);
    }
}

#[test]
fn nam_as_external_node_sounds() {
    // LSTM sintético mínimo (mismo fixture que los tests de NAM).
    let mut w = vec![0.1f32; 24 + 8 + 2 + 2];
    w.extend([0.5, -0.5, 0.01]);
    let json = format!(
        r#"{{"architecture":"LSTM","config":{{"num_layers":1,"hidden_size":2}},"weights":{w:?},"sample_rate":48000}}"#
    );
    let amp = NamAmp::from_json(&json, 1.0).unwrap();
    let graph = Graph {
        nodes: vec![
            Node::new("osc", NodeKind::Instrument)
                .engine("osc")
                .param("level", 0.6),
            Node::new("amp", NodeKind::Effect)
                .engine("nam")
                .param("input_gain_db", 6.0),
            Node::new("out", NodeKind::Output),
        ],
        connections: vec![Connection::new("osc", "amp"), Connection::new("amp", "out")],
    };
    let mut rt = GraphRuntime::with_externals(
        &graph,
        vec![(
            "nam".into(),
            Box::new(NamNode(amp)) as Box<dyn ExternalNode>,
        )],
    )
    .unwrap();
    rt.prepare(SR, 128);
    rt.note_on(45, 0.9);
    let (l, _) = render(&mut rt, 0.5);
    let (peak, rms) = peak_rms(&l);
    // El LSTM sintético suena bajo (~0,01, domina su bias); un modelo
    // real se prueba en sinter-kit-nam. Aquí importa el cableado.
    assert!(
        l.iter().all(|s| s.is_finite()) && peak > 0.005 && rms > 0.001,
        "pico {peak} rms {rms}"
    );
    assert!(rt.param_handle("amp", "input_gain_db").is_some());
}

#[test]
fn engine_host_and_demo_yaml_sound() {
    let mut host = EngineHost::new();
    let id = host.register(Box::new(GraphRuntime::build(&modular_patch()).unwrap()));
    host.prepare(SR, 128);
    host.note_on(id, 45, 0.9);
    let (mut l, mut r) = (vec![0.0f32; SR as usize], vec![0.0f32; SR as usize]);
    for (cl, cr) in l.chunks_mut(128).zip(r.chunks_mut(128)) {
        host.process_block(cl, cr, &[]);
    }
    assert!(peak_rms(&l).0 > 0.05);

    let demo = concat!(env!("CARGO_MANIFEST_DIR"), "/../../demo/graph.yaml");
    let graph = load_graph(&std::fs::read_to_string(demo).unwrap()).unwrap();
    let mut rt = GraphRuntime::build(&graph).unwrap();
    rt.prepare(SR, 128);
    rt.note_on(57, 0.9);
    let (l, _) = render(&mut rt, 1.0);
    assert!(peak_rms(&l).0 > 0.05, "demo YAML suena");
}

#[test]
fn every_block_engine_sounds_finite() {
    for engine in [
        "filter",
        "vca",
        "env",
        "lfo",
        "delay",
        "reverb",
        "drive",
        "noise",
        "gain",
        "chorus",
        "compressor",
    ] {
        let graph = Graph {
            nodes: vec![
                Node::new("osc", NodeKind::Instrument)
                    .engine("osc")
                    .param("level", 0.6),
                Node::new("fx", NodeKind::Effect).engine(engine),
                Node::new("out", NodeKind::Output),
            ],
            connections: vec![Connection::new("osc", "fx"), Connection::new("fx", "out")],
        };
        let mut rt = GraphRuntime::build(&graph).unwrap();
        rt.prepare(SR, 128);
        rt.note_on(57, 0.9);
        let (l, _) = render(&mut rt, 0.5);
        let (peak, _) = peak_rms(&l);
        assert!(
            l.iter().all(|s| s.is_finite()) && peak > 0.01,
            "{engine}: pico {peak}"
        );
    }
}
