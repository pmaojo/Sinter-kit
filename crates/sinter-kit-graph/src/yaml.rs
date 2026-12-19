//! Cargador YAML del grafo (graph.yaml), mismo modelo que en Rust.

use crate::graph::{Connection, Graph, Node, NodeKind};
use serde::Deserialize;
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
struct GraphDoc {
    schema: u32,
    nodes: Vec<NodeDoc>,
    #[serde(default)]
    connections: Vec<ConnectionDoc>,
}

#[derive(Debug, Deserialize)]
struct NodeDoc {
    id: String,
    kind: String,
    #[serde(default)]
    engine: Option<String>,
    #[serde(default)]
    params: BTreeMap<String, f32>,
}

#[derive(Debug, Deserialize)]
struct ConnectionDoc {
    from: String,
    to: String,
    /// Realimentación declarada (un bloque de retardo).
    #[serde(default)]
    feedback: bool,
    #[serde(default)]
    gain: Option<f32>,
}

/// Parsea graph.yaml a modelo; la validación semántica es `Graph::compile`.
pub fn load_graph(text: &str) -> Result<Graph, String> {
    let doc: GraphDoc =
        serde_yaml::from_str(text).map_err(|e| format!("graph.yaml no válido: {e}"))?;
    if doc.schema != SCHEMA_VERSION {
        return Err(format!(
            "graph.yaml: esquema {} no soportado (esperado {SCHEMA_VERSION})",
            doc.schema
        ));
    }
    let mut graph = Graph::default();
    for n in doc.nodes {
        let kind = NodeKind::from_name(&n.kind).ok_or_else(|| {
            format!(
                "'{}': tipo de nodo desconocido '{}' (instrument|effect|mixer|output)",
                n.id, n.kind
            )
        })?;
        graph.nodes.push(Node {
            id: n.id,
            kind,
            engine: n.engine,
            params: n.params.into_iter().collect(),
        });
    }
    for c in doc.connections {
        graph.connections.push(if c.feedback {
            Connection::feedback(&c.from, &c.to, c.gain.unwrap_or(0.5))
        } else {
            Connection::new(&c.from, &c.to)
        });
    }
    Ok(graph)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loads_and_compiles_yaml_graph() {
        let graph = load_graph(
            "\
schema: 1
nodes:
  - id: synth
    kind: instrument
    engine: basic_synth
    params: { cutoff: 1800.0 }
  - id: out
    kind: output
connections:
  - from: synth
    to: out
  - from: out
    to: synth
    feedback: true
    gain: 0.3
",
        )
        .unwrap();
        let plan = graph.compile().unwrap();
        assert_eq!(plan.order, ["synth", "out"]);
        assert_eq!(plan.feedback_edges.len(), 1);
        assert!(load_graph("schema: 2\nnodes: []\n").is_err());
    }
}
