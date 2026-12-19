//! Modelo y validación del grafo: sin ciclos, sin nodos desconocidos,
//! una sola salida. Compila a orden topológico de ejecución.

use std::collections::{HashMap, HashSet};

/// Tipo de nodo del grafo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Instrument,
    Effect,
    Mixer,
    Output,
}

impl NodeKind {
    #[must_use]
    pub fn from_name(name: &str) -> Option<NodeKind> {
        match name {
            "instrument" => Some(Self::Instrument),
            "effect" => Some(Self::Effect),
            "mixer" => Some(Self::Mixer),
            "output" => Some(Self::Output),
            _ => None,
        }
    }
}

/// Nodo declarado: identidad, tipo y parámetros normalizados.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    /// Nombre del motor/efecto registrado en el host (escape hatch Rust).
    pub engine: Option<String>,
    pub params: Vec<(String, f32)>,
}

impl Node {
    #[must_use]
    pub fn new(id: &str, kind: NodeKind) -> Node {
        Node {
            id: id.into(),
            kind,
            engine: None,
            params: Vec::new(),
        }
    }
}

/// Conexión dirigida de audio `from → to`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    pub from: String,
    pub to: String,
}

/// Grafo declarado.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub connections: Vec<Connection>,
}

/// Error de validación legible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphError(pub String);

impl std::fmt::Display for GraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for GraphError {}

/// Plan compilado: orden de ejecución y conexiones resueltas por índice.
/// El host registra cada nodo en el engine fino y procesa en este orden;
/// el plan no conoce motores concretos.
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionPlan {
    pub order: Vec<String>,
    pub edges: Vec<(usize, usize)>,
    pub output: String,
}

impl Graph {
    /// Valida y compila a plan topológico.
    pub fn compile(&self) -> Result<ExecutionPlan, GraphError> {
        let mut index: HashMap<&str, usize> = HashMap::new();
        for (i, node) in self.nodes.iter().enumerate() {
            if node.id.is_empty() {
                return Err(GraphError("nodo sin id".into()));
            }
            if index.insert(node.id.as_str(), i).is_some() {
                return Err(GraphError(format!("id de nodo duplicado: '{}'", node.id)));
            }
            for (name, value) in &node.params {
                if !value.is_finite() {
                    return Err(GraphError(format!(
                        "parámetro '{name}' de '{}' no es finito: {value}",
                        node.id
                    )));
                }
            }
        }
        let outputs: Vec<&Node> = self
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Output)
            .collect();
        if outputs.len() != 1 {
            return Err(GraphError(format!(
                "el grafo necesita exactamente un nodo output; hay {}",
                outputs.len()
            )));
        }
        let mut edges = Vec::new();
        let mut indegree = vec![0usize; self.nodes.len()];
        let mut outgoing: Vec<Vec<usize>> = vec![Vec::new(); self.nodes.len()];
        let mut seen_edges = HashSet::new();
        for conn in &self.connections {
            let from = *index.get(conn.from.as_str()).ok_or_else(|| {
                GraphError(format!("conexión desde nodo desconocido: '{}'", conn.from))
            })?;
            let to = *index
                .get(conn.to.as_str())
                .ok_or_else(|| GraphError(format!("conexión a nodo desconocido: '{}'", conn.to)))?;
            if from == to {
                return Err(GraphError(format!("auto-conexión en '{}'", conn.from)));
            }
            if !seen_edges.insert((from, to)) {
                return Err(GraphError(format!(
                    "conexión duplicada: '{}' → '{}'",
                    conn.from, conn.to
                )));
            }
            edges.push((from, to));
            outgoing[from].push(to);
            indegree[to] += 1;
        }
        // Kahn: orden topológico estable por orden de declaración.
        let mut ready: Vec<usize> = (0..self.nodes.len())
            .filter(|&i| indegree[i] == 0)
            .collect();
        let mut order_idx = Vec::with_capacity(self.nodes.len());
        while let Some(&next) = ready.first() {
            ready.remove(0);
            order_idx.push(next);
            for &to in &outgoing[next] {
                indegree[to] -= 1;
                if indegree[to] == 0 {
                    let pos = ready.partition_point(|&i| i < to);
                    ready.insert(pos, to);
                }
            }
        }
        if order_idx.len() != self.nodes.len() {
            let in_cycle: Vec<&str> = (0..self.nodes.len())
                .filter(|&i| indegree[i] > 0)
                .map(|i| self.nodes[i].id.as_str())
                .collect();
            return Err(GraphError(format!(
                "ciclo de audio entre: {} (la realimentación exige un nodo delay explícito, aún no soportado)",
                in_cycle.join(", ")
            )));
        }
        // Todo nodo debe llegar a la salida; un nodo huérfano es un error
        // de declaración, no silencio sorpresa.
        let output_idx = index[outputs[0].id.as_str()];
        let mut reaches = vec![false; self.nodes.len()];
        reaches[output_idx] = true;
        for &i in order_idx.iter().rev() {
            if outgoing[i].iter().any(|&to| reaches[to]) {
                reaches[i] = true;
            }
        }
        if let Some(orphan) = (0..self.nodes.len()).find(|&i| !reaches[i]) {
            return Err(GraphError(format!(
                "el nodo '{}' no llega a la salida '{}'",
                self.nodes[orphan].id, outputs[0].id
            )));
        }
        Ok(ExecutionPlan {
            order: order_idx
                .iter()
                .map(|&i| self.nodes[i].id.clone())
                .collect(),
            edges,
            output: outputs[0].id.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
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
                Connection {
                    from: "synth".into(),
                    to: "verb".into(),
                },
                Connection {
                    from: "verb".into(),
                    to: "master".into(),
                },
                Connection {
                    from: "master".into(),
                    to: "out".into(),
                },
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
        g.connections.push(Connection {
            from: "master".into(),
            to: "synth".into(),
        });
        assert!(g.compile().unwrap_err().0.contains("ciclo"));
        let mut g = demo();
        g.connections.push(Connection {
            from: "fantasma".into(),
            to: "out".into(),
        });
        assert!(g.compile().unwrap_err().0.contains("desconocido"));
        let mut g = demo();
        g.nodes.push(Node::new("suelto", NodeKind::Effect));
        assert!(g.compile().unwrap_err().0.contains("no llega"));
    }
}
