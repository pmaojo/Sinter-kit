//! Runtime en tiempo real del grafo: ejecuta el plan compilado por
//! bloques estéreo sin asignar ni bloquear en `process`.
//!
//! - Buffers por nodo y de feedback preasignados en `prepare`
//!   (defecto al construir: 48 kHz, bloque 512).
//! - Parámetros como atómicos compartidos: el hilo de control escribe
//!   con [`ParamHandle`]/[`GraphRuntime::set_param`], el de audio lee y
//!   suaviza una vez por bloque (10 ms; `wave`/`oversample` saltan).
//! - Feedback declarado: se lee la copia del bloque anterior con su
//!   ganancia; al cerrar el bloque se guarda la copia siguiente.
//! - Monofónico: una nota activa; los eventos se aplican al inicio del
//!   bloque (sin precisión de muestra, declarado).

use std::collections::HashMap;
use std::sync::Arc;

use sinter_kit_synth_api::AtomicF32;

use crate::block::{resolve, Block, BlockKind, ExternalNode};
use crate::graph::{ExecutionPlan, FeedbackEdge, Graph, GraphError};

/// Mando de parámetro para el hilo de control (UI/MIDI): escritura
/// atómica sin bloqueo, segura mientras el audio procesa.
#[derive(Debug, Clone)]
pub struct ParamHandle(Arc<AtomicF32>);

impl ParamHandle {
    pub fn set(&self, value: f32) {
        if value.is_finite() {
            self.0.store(value);
        }
    }
    #[must_use]
    pub fn get(&self) -> f32 {
        self.0.load()
    }
}

struct ParamSlot {
    name: String,
    value: Arc<AtomicF32>,
    smoothed: f32,
    min: f32,
    max: f32,
    snap: bool,
}

struct RuntimeNode {
    id: String,
    block: Block,
    params: Vec<ParamSlot>,
    values: Vec<f32>,
    has_input: bool,
    incoming: Vec<usize>,
    feedback_in: Vec<usize>,
}

struct FeedbackState {
    edge: FeedbackEdge,
    buf: [Vec<f32>; 2],
    len: usize,
}

/// Grafo compilado y listo para sonar; también es un
/// `sinter_kit_synth_api::SynthEngine`
/// para enchufarlo en el motor fino (`sinter-kit-engine`).
pub struct GraphRuntime {
    nodes: Vec<RuntimeNode>,
    plan: ExecutionPlan,
    buffers: Vec<[Vec<f32>; 2]>,
    feedback: Vec<FeedbackState>,
    sample_rate: f32,
    max_block: usize,
    note: Option<u8>,
}

impl GraphRuntime {
    /// Compila y construye con los bloques del SDK.
    pub fn build(graph: &Graph) -> Result<GraphRuntime, GraphError> {
        Self::with_externals(graph, Vec::new())
    }

    /// Como [`Self::build`], registrando nodos externos por nombre
    /// (el `engine` del nodo los referencia; p. ej. un adaptador NAM).
    pub fn with_externals(
        graph: &Graph,
        externals: Vec<(String, Box<dyn ExternalNode>)>,
    ) -> Result<GraphRuntime, GraphError> {
        let plan = graph.compile()?;
        let names: Vec<String> = externals.iter().map(|(n, _)| n.clone()).collect();
        let mut external_map: HashMap<String, Box<dyn ExternalNode>> =
            externals.into_iter().collect();
        let mut nodes = Vec::with_capacity(graph.nodes.len());
        for node in &graph.nodes {
            let kind = resolve(node, &names)?;
            let block = if kind == BlockKind::External {
                let name = node.engine.as_deref().unwrap_or_default();
                let ext = external_map.remove(name).ok_or_else(|| {
                    GraphError(format!(
                        "nodo '{}': externo '{name}' ya usado o ausente",
                        node.id
                    ))
                })?;
                Block::External(ext)
            } else {
                Block::new(kind, 48_000.0)
            };
            let params = build_params(node, kind)?;
            let values = params.iter().map(|p| p.smoothed).collect();
            nodes.push(RuntimeNode {
                id: node.id.clone(),
                block,
                params,
                values,
                has_input: false,
                incoming: Vec::new(),
                feedback_in: Vec::new(),
            });
        }
        for &(from, to) in &plan.edges {
            nodes[to].incoming.push(from);
            nodes[to].has_input = true;
        }
        let mut feedback = Vec::with_capacity(plan.feedback_edges.len());
        for (i, &edge) in plan.feedback_edges.iter().enumerate() {
            nodes[edge.to].feedback_in.push(i);
            nodes[edge.to].has_input = true;
            feedback.push(FeedbackState {
                edge,
                buf: [Vec::new(), Vec::new()],
                len: 0,
            });
        }
        let mut runtime = GraphRuntime {
            buffers: graph
                .nodes
                .iter()
                .map(|_| [Vec::new(), Vec::new()])
                .collect(),
            nodes,
            plan,
            feedback,
            sample_rate: 48_000.0,
            max_block: 512,
            note: None,
        };
        runtime.prepare(48_000.0, 512);
        Ok(runtime)
    }

    #[must_use]
    pub fn plan(&self) -> &ExecutionPlan {
        &self.plan
    }

    /// Mando atómico de un parámetro, para el hilo de control.
    #[must_use]
    pub fn param_handle(&self, node: &str, param: &str) -> Option<ParamHandle> {
        self.nodes
            .iter()
            .find(|n| n.id == node)?
            .params
            .iter()
            .find(|p| p.name == param)
            .map(|p| ParamHandle(Arc::clone(&p.value)))
    }

    /// Escribe un parámetro desde control; `false` si no existe.
    pub fn set_param(&self, node: &str, param: &str, value: f32) -> bool {
        match self.param_handle(node, param) {
            Some(handle) => {
                handle.set(value);
                true
            }
            None => false,
        }
    }

    /// Preasigna buffers y re-prepara bloques a `sr`/`max_block`.
    /// Fuera del hilo de audio: aquí sí se asigna. Los parámetros hacen
    /// snap (sin rampa), como en carga de preset.
    pub fn prepare(&mut self, sample_rate: f32, max_block: usize) {
        if sample_rate <= 0.0 || max_block == 0 {
            return;
        }
        self.sample_rate = sample_rate;
        self.max_block = max_block;
        for buf in &mut self.buffers {
            buf[0].resize(max_block, 0.0);
            buf[1].resize(max_block, 0.0);
        }
        for fb in &mut self.feedback {
            fb.buf[0].resize(max_block, 0.0);
            fb.buf[1].resize(max_block, 0.0);
            fb.buf[0].fill(0.0);
            fb.buf[1].fill(0.0);
            fb.len = 0;
        }
        for node in &mut self.nodes {
            node.block.prepare(sample_rate, max_block);
            for slot in &mut node.params {
                slot.smoothed = slot
                    .value
                    .load_finite(slot.smoothed)
                    .clamp(slot.min, slot.max);
            }
        }
    }
}

mod engine;

fn build_params(node: &crate::graph::Node, kind: BlockKind) -> Result<Vec<ParamSlot>, GraphError> {
    let mut slots: Vec<ParamSlot> = Vec::new();
    if kind == BlockKind::External {
        for (name, value) in &node.params {
            slots.push(ParamSlot {
                name: name.clone(),
                value: Arc::new(AtomicF32::new(*value)),
                smoothed: *value,
                min: f32::MIN,
                max: f32::MAX,
                snap: false,
            });
        }
        return Ok(slots);
    }
    for spec in kind.specs() {
        slots.push(ParamSlot {
            name: spec.name.into(),
            value: Arc::new(AtomicF32::new(spec.default)),
            smoothed: spec.default,
            min: spec.min,
            max: spec.max,
            snap: matches!(spec.name, "wave" | "oversample"),
        });
    }
    for (name, value) in &node.params {
        let Some(slot) = slots.iter_mut().find(|s| &s.name == name) else {
            let valid: Vec<&str> = kind.specs().iter().map(|s| s.name).collect();
            return Err(GraphError(format!(
                "nodo '{}': parámetro desconocido '{name}' (válidos: {})",
                node.id,
                valid.join(", ")
            )));
        };
        let clamped = value.clamp(slot.min, slot.max);
        slot.value.store(clamped);
        slot.smoothed = clamped;
    }
    Ok(slots)
}
