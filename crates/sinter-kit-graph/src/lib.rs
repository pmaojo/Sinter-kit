//! Grafo de audio declarativo con runtime en tiempo real: nodos,
//! conexiones y parámetros descritos en YAML o Rust, validados,
//! compilados a un plan y ejecutados por bloques sin asignar en
//! `process`. El DSL declara; no programa.
//!
//! Bloques (`Node::engine`): `osc`, `synth`/`basic_synth`, `filter`,
//! `vca`, `env`, `lfo`, `delay`, `reverb`, `drive`, `noise`, `gain`,
//! `chorus`, `compressor`, `output`; sin `engine`, el tipo manda
//! (instrument→osc, mixer→gain, output→output). Parámetros en unidades
//! físicas (Hz, s, ganancia), actualizables desde el hilo de control
//! con [`ParamHandle`]. Lo demás (p. ej. NAM) entra como
//! [`ExternalNode`] registrado por la aplicación, sin acoplar el grafo
//! a ese crate. La realimentación solo existe declarada
//! ([`Connection::feedback`], un bloque de retardo, |gain| ≤ 0,95);
//! cualquier otro ciclo se rechaza al compilar.
//!
//! [`GraphRuntime`] es un `SynthEngine`: se enchufa tal cual en el
//! motor fino (`sinter-kit-engine`). Ejemplo:
//! `cargo run -p sinter-kit-graph --example graph_offline`.

#![forbid(unsafe_code)]

pub mod block;
pub mod graph;
pub mod preset;
pub mod runtime;
pub mod yaml;

pub use block::{BlockKind, ExternalNode, ParamSpec};
pub use graph::{
    Connection, ExecutionPlan, FeedbackEdge, Graph, GraphError, Node, NodeKind, MAX_FEEDBACK_GAIN,
};
pub use preset::{graph_from_patchbay_edges, modular_patch};
pub use runtime::{GraphRuntime, ParamHandle};
