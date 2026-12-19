//! Patch modular de referencia y puente desde el patchbay de la UI:
//! `PatchBayDoc::graph_edges()` entrega pares `módulo → módulo`; aquí se
//! convierten en conexiones del grafo sin que el grafo dependa de la UI.

use crate::graph::{Connection, Graph, Node, NodeKind};

/// Grafo desde nodos declarados y aristas estilo patchbay
/// (`graph_edges()` de `sinter-kit-ui`), todas normales.
#[must_use]
pub fn graph_from_patchbay_edges(nodes: Vec<Node>, edges: &[(String, String)]) -> Graph {
    Graph {
        nodes,
        connections: edges
            .iter()
            .map(|(from, to)| Connection::new(from, to))
            .collect(),
    }
}

/// Patch modular representativo: osc → env → LFO (tremolo) → filtro →
/// drive → delay → reverb → mixer → salida, con feedback declarado de
/// la reverb al delay (un bloque de retardo, ganancia 0,25).
///
/// Es el patch de la medición de coste y del ejemplo offline.
#[must_use]
pub fn modular_patch() -> Graph {
    let nodes = vec![
        Node::new("osc", NodeKind::Instrument)
            .engine("osc")
            .param("wave", 1.0)
            .param("level", 0.55),
        Node::new("env", NodeKind::Effect)
            .engine("env")
            .param("attack", 0.004)
            .param("decay", 0.3)
            .param("sustain", 0.55)
            .param("release", 0.35),
        Node::new("lfo", NodeKind::Effect)
            .engine("lfo")
            .param("rate", 4.5)
            .param("depth", 0.35),
        Node::new("filter", NodeKind::Effect)
            .engine("filter")
            .param("cutoff", 1_600.0)
            .param("resonance", 0.45),
        Node::new("drive", NodeKind::Effect)
            .engine("drive")
            .param("drive", 2.2)
            .param("level", 0.8),
        Node::new("delay", NodeKind::Effect)
            .engine("delay")
            .param("time", 0.375)
            .param("feedback", 0.32)
            .param("mix", 0.22),
        Node::new("verb", NodeKind::Effect)
            .engine("reverb")
            .param("size", 0.72)
            .param("mix", 0.28),
        Node::new("mixer", NodeKind::Mixer)
            .engine("gain")
            .param("level", 0.8),
        Node::new("out", NodeKind::Output),
    ];
    // Cableado tal como lo entregaría el patchbay (módulo → módulo).
    let edges: Vec<(String, String)> = [
        ("osc", "env"),
        ("env", "lfo"),
        ("lfo", "filter"),
        ("filter", "drive"),
        ("drive", "delay"),
        ("delay", "verb"),
        ("verb", "mixer"),
        ("mixer", "out"),
    ]
    .iter()
    .map(|(a, b)| ((*a).into(), (*b).into()))
    .collect();
    let mut graph = graph_from_patchbay_edges(nodes, &edges);
    graph
        .connections
        .push(Connection::feedback("verb", "delay", 0.25));
    graph
}
