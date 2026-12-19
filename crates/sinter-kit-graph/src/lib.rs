//! Grafo de audio declarativo: nodos, conexiones y parámetros descritos
//! en YAML o Rust, validados y compilados a un plan de ejecución que el
//! host mapea a motores del engine fino. El DSL declara; no programa.

#![forbid(unsafe_code)]

pub mod graph;
pub mod yaml;

pub use graph::{Connection, ExecutionPlan, Graph, GraphError, Node, NodeKind};
