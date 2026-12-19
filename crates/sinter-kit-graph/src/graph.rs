//! Modelo y validación del grafo: sin ciclos no declarados, sin nodos
//! desconocidos, una sola salida. Compila a orden topológico de ejecución.
//!
//! La única realimentación permitida es la declarada con
//! [`Connection::feedback`]: su señal llega con un bloque de retardo (el
//! bloque preparado) y ganancia acotada a `|gain| <= 0.95`, para que el
//! lazo no pueda crecer sin cota por la propia arista. Todo ciclo que no
//! pase por una arista de feedback se rechaza al compilar.

/// Ganancia máxima de una arista de feedback declarada.
pub const MAX_FEEDBACK_GAIN: f32 = 0.95;

use std::collections::{HashMap, HashSet};

/// Tipo de nodo del grafo (categoría gruesa; el bloque concreto lo
/// elige `Node::engine`, ver el módulo `runtime`).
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

/// Nodo declarado: identidad, tipo y parámetros en unidades físicas
/// (Hz, segundos, ganancia lineal… según el bloque).
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    /// Bloque DSP (`osc`, `filter`, `delay`…) o nombre de un nodo
    /// externo registrado por la aplicación (p. ej. un adaptador NAM).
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
    /// Fija el bloque/motor del nodo (builder).
    #[must_use]
    pub fn engine(mut self, engine: &str) -> Node {
        self.engine = Some(engine.into());
        self
    }
    /// Añade un parámetro físico (builder).
    #[must_use]
    pub fn param(mut self, name: &str, value: f32) -> Node {
        self.params.push((name.into(), value));
        self
    }
}

/// Conexión dirigida de audio `from → to`.
///
/// Normal: la señal del bloque actual. Feedback declarada: la señal del
/// bloque anterior multiplicada por `gain`; es la única forma de cerrar
/// un ciclo, incluida la auto-conexión.
#[derive(Debug, Clone, PartialEq)]
pub struct Connection {
    pub from: String,
    pub to: String,
    pub feedback: bool,
    /// Solo para feedback; en conexiones normales vale 1 y se ignora.
    pub gain: f32,
}

impl Connection {
    #[must_use]
    pub fn new(from: &str, to: &str) -> Connection {
        Connection {
            from: from.into(),
            to: to.into(),
            feedback: false,
            gain: 1.0,
        }
    }
    /// Realimentación explícita con un bloque de retardo.
    #[must_use]
    pub fn feedback(from: &str, to: &str, gain: f32) -> Connection {
        Connection {
            from: from.into(),
            to: to.into(),
            feedback: true,
            gain,
        }
    }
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

/// Arista de feedback resuelta por índice, con su ganancia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeedbackEdge {
    pub from: usize,
    pub to: usize,
    pub gain: f32,
}

/// Plan compilado: orden de ejecución y conexiones resueltas por índice.
/// Las aristas normales siguen el orden topológico; las de feedback se
/// leen del bloque anterior y no participan en ese orden.
#[derive(Debug, Clone, PartialEq)]
pub struct ExecutionPlan {
    pub order: Vec<String>,
    /// Índices de nodo en orden de ejecución (mismo orden que `order`).
    pub order_idx: Vec<usize>,
    pub edges: Vec<(usize, usize)>,
    pub feedback_edges: Vec<FeedbackEdge>,
    pub output: String,
    pub output_idx: usize,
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
        let mut feedback_edges = Vec::new();
        let mut indegree = vec![0usize; self.nodes.len()];
        let mut outgoing: Vec<Vec<usize>> = vec![Vec::new(); self.nodes.len()];
        // Adyacencia inversa con todas las aristas, para huérfanos.
        let mut incoming: Vec<Vec<usize>> = vec![Vec::new(); self.nodes.len()];
        let mut seen_edges = HashSet::new();
        for conn in &self.connections {
            let from = *index.get(conn.from.as_str()).ok_or_else(|| {
                GraphError(format!("conexión desde nodo desconocido: '{}'", conn.from))
            })?;
            let to = *index
                .get(conn.to.as_str())
                .ok_or_else(|| GraphError(format!("conexión a nodo desconocido: '{}'", conn.to)))?;
            if from == to && !conn.feedback {
                return Err(GraphError(format!(
                    "auto-conexión en '{}': declárala feedback si es realimentación",
                    conn.from
                )));
            }
            if !seen_edges.insert((from, to, conn.feedback)) {
                return Err(GraphError(format!(
                    "conexión duplicada: '{}' → '{}'",
                    conn.from, conn.to
                )));
            }
            incoming[to].push(from);
            if conn.feedback {
                if !conn.gain.is_finite() || conn.gain.abs() > MAX_FEEDBACK_GAIN {
                    return Err(GraphError(format!(
                        "feedback '{}' → '{}': ganancia {} fuera de ±{MAX_FEEDBACK_GAIN}",
                        conn.from, conn.to, conn.gain
                    )));
                }
                feedback_edges.push(FeedbackEdge {
                    from,
                    to,
                    gain: conn.gain,
                });
            } else {
                edges.push((from, to));
                outgoing[from].push(to);
                indegree[to] += 1;
            }
        }
        // Kahn sobre aristas normales: orden estable por declaración.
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
                "ciclo de audio no declarado entre: {} (la realimentación se declara con Connection::feedback)",
                in_cycle.join(", ")
            )));
        }
        // Todo nodo debe llegar a la salida (también vale vía feedback);
        // un nodo huérfano es un error de declaración, no silencio sorpresa.
        let output_idx = index[outputs[0].id.as_str()];
        let mut reaches = vec![false; self.nodes.len()];
        let mut stack = vec![output_idx];
        reaches[output_idx] = true;
        while let Some(n) = stack.pop() {
            for &from in &incoming[n] {
                if !reaches[from] {
                    reaches[from] = true;
                    stack.push(from);
                }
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
            order_idx,
            edges,
            feedback_edges,
            output: outputs[0].id.clone(),
            output_idx,
        })
    }
}

#[cfg(test)]
#[path = "graph_tests.rs"]
mod tests;
