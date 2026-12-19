use super::*;
fn demo() -> Graph {
    Graph {
        nodes: vec![
            Node::new("synth", NodeKind::Instrument),
            Node::new("verb", NodeKind::Effect),
            Node::new("master", NodeKind::Mixer),
            Node::new("out", NodeKind::Output),
        ],
        connections: vec![
            Connection::new("synth", "verb"),
            Connection::new("verb", "master"),
            Connection::new("master", "out"),
        ],
    }
}
#[test]
fn compiles_topological_order() {
    let plan = demo().compile().unwrap();
    assert_eq!(plan.order, ["synth", "verb", "master", "out"]);
    assert_eq!(plan.output, "out");
}
#[test]
fn rejects_cycle_unknown_and_orphan() {
    let mut g = demo();
    g.connections.push(Connection::new("master", "synth"));
    assert!(g.compile().unwrap_err().0.contains("ciclo"));
    let mut g = demo();
    g.connections.push(Connection::new("fantasma", "out"));
    assert!(g.compile().unwrap_err().0.contains("desconocido"));
    let mut g = demo();
    g.nodes.push(Node::new("suelto", NodeKind::Effect));
    assert!(g.compile().unwrap_err().0.contains("no llega"));
}
#[test]
fn declared_feedback_compiles_and_gain_is_bounded() {
    let mut g = demo();
    g.connections
        .push(Connection::feedback("master", "verb", 0.5));
    let plan = g.compile().unwrap();
    assert_eq!(plan.feedback_edges.len(), 1);
    assert_eq!(plan.order, ["synth", "verb", "master", "out"]);
    let mut g = demo();
    g.connections
        .push(Connection::feedback("master", "verb", 1.2));
    assert!(g.compile().unwrap_err().0.contains("ganancia"));
    // Auto-feedback declarado sí; auto-conexión normal no.
    let mut g = demo();
    g.connections
        .push(Connection::feedback("verb", "verb", 0.4));
    assert!(g.compile().is_ok());
    let mut g = demo();
    g.connections.push(Connection::new("verb", "verb"));
    assert!(g.compile().unwrap_err().0.contains("auto-conexión"));
}
