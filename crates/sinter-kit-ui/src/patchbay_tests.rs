use super::*;
use crate::display::Point;
use crate::dsl::PanelBuilder;
use crate::editors::EditorDoc;
use crate::interactive::PanelController;
use crate::theme::Theme;

fn demo_doc() -> PatchBayDoc {
    let mut doc = PatchBayDoc::new();
    doc.add_module("osc", "OSC", 0.05, 0.05, 0.25, 0.9);
    doc.add_module("filter", "FILTER", 0.4, 0.05, 0.25, 0.9);
    doc.add_module("out", "OUT", 0.75, 0.05, 0.2, 0.9);
    doc.add_port(PatchPort::new(
        "osc.out",
        "osc",
        "OUT",
        PortDir::Out,
        SignalKind::Audio,
        (0.17, 0.4),
    ));
    doc.add_port(PatchPort::new(
        "filter.in",
        "filter",
        "IN",
        PortDir::In,
        SignalKind::Audio,
        (0.47, 0.4),
    ));
    doc.add_port(PatchPort::new(
        "filter.cutoff",
        "filter",
        "CUTOFF",
        PortDir::In,
        SignalKind::Cv,
        (0.58, 0.4),
    ));
    doc.add_port(PatchPort::new(
        "filter.out",
        "filter",
        "OUT",
        PortDir::Out,
        SignalKind::Audio,
        (0.52, 0.75),
    ));
    doc.add_port(PatchPort::new(
        "out.in",
        "out",
        "IN",
        PortDir::In,
        SignalKind::Audio,
        (0.85, 0.4),
    ));
    doc
}

#[test]
fn connect_validates_direction_signal_duplicate_and_occupied() {
    let mut doc = demo_doc();
    assert!(doc
        .connect("osc.out", "filter.out")
        .unwrap_err()
        .contains("dirección"));
    assert!(doc
        .connect("osc.out", "filter.cutoff")
        .unwrap_err()
        .contains("señal"));
    assert!(doc.connect("osc.out", "osc.out").is_err());
    assert!(doc
        .connect("osc.out", "fantasma")
        .unwrap_err()
        .contains("desconocido"));
    // Orden invertido también enchufa, normalizado salida→entrada.
    doc.connect("filter.in", "osc.out").unwrap();
    assert_eq!(doc.cables[0].from, "osc.out");
    assert!(doc
        .connect("osc.out", "filter.in")
        .unwrap_err()
        .contains("duplicado"));
    assert!(doc
        .connect("filter.out", "filter.in")
        .unwrap_err()
        .contains("ya tiene cable"));
    // Una salida reparte a varias entradas.
    doc.connect("osc.out", "out.in").unwrap();
    assert_eq!(doc.cables.len(), 2);
}

#[test]
fn audio_cycle_rejected_and_graph_edges_compile() {
    let mut doc = demo_doc();
    doc.connect("osc.out", "filter.in").unwrap();
    doc.connect("filter.out", "out.in").unwrap();
    assert_eq!(
        doc.graph_edges(),
        vec![
            ("osc".to_string(), "filter".to_string()),
            ("filter".to_string(), "out".to_string())
        ]
    );
    // Realimentar la salida del filtro a su propia entrada: ciclo.
    let mut doc2 = demo_doc();
    doc2.connect("filter.out", "out.in").unwrap();
    doc2.add_port(PatchPort::new(
        "out.thru",
        "out",
        "THRU",
        PortDir::Out,
        SignalKind::Audio,
        (0.85, 0.75),
    ));
    assert!(doc2
        .connect("out.thru", "filter.in")
        .unwrap_err()
        .contains("ciclo"));
    // Las aristas mapean a sinter-kit-graph y compilan a plan.
    let graph = sinter_kit_graph::Graph {
        nodes: vec![
            sinter_kit_graph::Node::new("osc", sinter_kit_graph::NodeKind::Instrument),
            sinter_kit_graph::Node::new("filter", sinter_kit_graph::NodeKind::Effect),
            sinter_kit_graph::Node::new("out", sinter_kit_graph::NodeKind::Output),
        ],
        connections: doc
            .graph_edges()
            .into_iter()
            .map(|(from, to)| sinter_kit_graph::Connection::new(&from, &to))
            .collect(),
    };
    assert_eq!(graph.compile().unwrap().order, ["osc", "filter", "out"]);
}

#[test]
fn serializable_roundtrip() {
    let mut doc = demo_doc();
    doc.connect("osc.out", "filter.in").unwrap();
    let text = serde_yaml::to_string(&doc).unwrap();
    let back: PatchBayDoc = serde_yaml::from_str(&text).unwrap();
    assert_eq!(back.modules, doc.modules);
    assert_eq!(back.ports, doc.ports);
    assert_eq!(back.cables, doc.cables);
    assert!(back.selected.is_none() && back.ghost.is_none());
}

fn controller(doc: PatchBayDoc) -> (PanelController, crate::display::Rect) {
    let panel = PanelBuilder::new("PATCH")
        .row(|r| {
            r.patchbay("patch", doc);
        })
        .build()
        .unwrap();
    let cell = panel.layout()[0];
    (PanelController::new(panel, Theme::classic_synth()), cell)
}

fn doc_mut(c: &mut PanelController) -> &mut PatchBayDoc {
    match &mut c.panel.get_mut("patch").unwrap().editor {
        Some(EditorDoc::PatchBay(doc)) => doc,
        _ => panic!("sin documento patchbay"),
    }
}

fn at(cell: crate::display::Rect, x: f32, y: f32) -> (f32, f32) {
    (cell.x + x * cell.w, cell.y + y * cell.h)
}

#[test]
fn gesture_drag_from_jack_plugs_on_compatible_drop() {
    let (mut c, cell) = controller(demo_doc());
    let (x, y) = at(cell, 0.17, 0.4);
    c.pointer_down(x, y, 0);
    assert!(doc_mut(&mut c).ghost.is_some());
    let (x, y) = at(cell, 0.47, 0.4);
    c.pointer_move(x, y, false);
    assert_eq!(doc_mut(&mut c).hover_port.as_deref(), Some("filter.in"));
    c.pointer_up();
    let doc = doc_mut(&mut c);
    assert_eq!(doc.cables.len(), 1);
    assert!(doc.ghost.is_none());
    // Drop incompatible (audio → CV) no enchufa.
    let (x, y) = at(cell, 0.17, 0.4);
    c.pointer_down(x, y, 1000);
    let (x, y) = at(cell, 0.58, 0.4);
    c.pointer_move(x, y, false);
    c.pointer_up();
    assert_eq!(doc_mut(&mut c).cables.len(), 1);
    // Drop en vacío tampoco.
    let (x, y) = at(cell, 0.17, 0.4);
    c.pointer_down(x, y, 2000);
    let (x, y) = at(cell, 0.5, 0.95);
    c.pointer_move(x, y, false);
    c.pointer_up();
    assert_eq!(doc_mut(&mut c).cables.len(), 1);
}

#[test]
fn gesture_select_delete_unplug_and_yank() {
    let mut doc = demo_doc();
    doc.connect("osc.out", "filter.in").unwrap();
    let (mut c, cell) = controller(doc);
    // Hover sobre el cuerpo resalta el cable; clic lo selecciona.
    let a = Point::new(cell.x + 0.17 * cell.w, cell.y + 0.4 * cell.h);
    let b = Point::new(cell.x + 0.47 * cell.w, cell.y + 0.4 * cell.h);
    let (c1, c2) = cable_controls(a, b);
    let mid = cubic_point(a, c1, c2, b, 0.5);
    c.pointer_move(mid.x, mid.y, false);
    assert_eq!(doc_mut(&mut c).hover_cable, Some(0));
    c.pointer_down(mid.x, mid.y, 0);
    c.pointer_up();
    assert_eq!(doc_mut(&mut c).selected, Some(0));
    c.key("Delete", false);
    assert!(doc_mut(&mut c).cables.is_empty());
    // Desenchufar arrastrando la clavija de la entrada fuera.
    doc_mut(&mut c).connect("osc.out", "filter.in").unwrap();
    let (x, y) = at(cell, 0.47, 0.4);
    c.pointer_down(x, y, 1000);
    assert!(doc_mut(&mut c).cables.is_empty());
    assert_eq!(doc_mut(&mut c).ghost.as_ref().unwrap().from, "osc.out");
    let (x, y) = at(cell, 0.5, 0.95);
    c.pointer_move(x, y, false);
    c.pointer_up();
    assert!(doc_mut(&mut c).cables.is_empty());
    // Arrastrar el cuerpo lejos de la curva lo arranca.
    doc_mut(&mut c).connect("osc.out", "filter.in").unwrap();
    c.pointer_down(mid.x, mid.y, 2000);
    c.pointer_move(mid.x, mid.y - 200.0, false);
    assert!(doc_mut(&mut c).cables.is_empty());
    c.pointer_up();
}

#[test]
fn yaml_declares_patchbay_and_rejects_bad_cable() {
    let yaml = r#"
schema: 1
title: PATCH
theme: west_coast
rows:
  - - id: patch
      kind: patchbay
      patchbay:
        modules:
          - {id: osc, label: OSC, x: 0.05, y: 0.05, w: 0.3, h: 0.9}
          - {id: out, label: OUT, x: 0.6, y: 0.05, w: 0.3, h: 0.9}
        ports:
          - {id: osc.out, module: osc, label: OUT, dir: out, signal: audio, x: 0.2, y: 0.5}
          - {id: out.in, module: out, label: IN, dir: in, signal: audio, x: 0.75, y: 0.5}
        cables:
          - {from: osc.out, to: out.in}
"#;
    let (panel, theme) = crate::yaml::load_panel(yaml, None).unwrap();
    assert_eq!(theme.name, "west_coast");
    match &panel.rows[0][0].editor {
        Some(EditorDoc::PatchBay(doc)) => {
            assert_eq!(doc.cables.len(), 1);
            assert_eq!(doc.graph_edges(), vec![("osc".into(), "out".into())]);
        }
        _ => panic!("sin documento patchbay"),
    }
    let bad = yaml.replace("to: out.in", "to: osc.out");
    let err = crate::yaml::load_panel(&bad, None).unwrap_err();
    assert!(err.contains("patchbay no válido"), "{err}");
}
