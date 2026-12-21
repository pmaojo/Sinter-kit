//! Registro público de extensiones del ecosistema Sinter Kit:
//! permite a paquetes de terceros registrar componentes de UI declarativos
//! y nodos DSP externos para `sinter-kit-graph` sin tocar los crates base.

use sinter_kit_graph::ExternalNode;
use std::collections::BTreeMap;

/// Especificación de un componente UI aportado por un paquete externo.
#[derive(Debug, Clone, PartialEq)]
pub struct UiComponentSpec {
    pub kind: String,
    pub label: String,
    pub default_value: f32,
}

/// Fábrica de un nodo DSP externo para `sinter-kit-graph`.
pub type GraphNodeFactory = Box<dyn Fn() -> Box<dyn ExternalNode> + Send + Sync>;

/// Especificación registrada de un nodo de grafo externo.
pub struct GraphNodeEntry {
    pub id: String,
    pub params: Vec<String>,
    factory: GraphNodeFactory,
}

impl GraphNodeEntry {
    #[must_use]
    pub fn instantiate(&self) -> Box<dyn ExternalNode> {
        (self.factory)()
    }
}

/// Registro central de extensiones UI + nodos DSP de terceros.
#[derive(Default)]
pub struct ExtensionRegistry {
    ui_components: BTreeMap<String, UiComponentSpec>,
    graph_nodes: BTreeMap<String, GraphNodeEntry>,
}

impl ExtensionRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra un tipo de control UI externo (p. ej. `"xy_pad"`, `"vu_bar"`).
    pub fn register_ui_component(&mut self, spec: UiComponentSpec) {
        self.ui_components.insert(spec.kind.clone(), spec);
    }

    #[must_use]
    pub fn ui_component(&self, kind: &str) -> Option<&UiComponentSpec> {
        self.ui_components.get(kind)
    }

    #[must_use]
    pub fn ui_component_kinds(&self) -> Vec<&str> {
        self.ui_components.keys().map(String::as_str).collect()
    }

    /// Registra un nodo DSP externo con su lista de parámetros y fábrica.
    pub fn register_graph_node<F>(&mut self, id: impl Into<String>, params: Vec<String>, factory: F)
    where
        F: Fn() -> Box<dyn ExternalNode> + Send + Sync + 'static,
    {
        let id = id.into();
        self.graph_nodes.insert(
            id.clone(),
            GraphNodeEntry {
                id,
                params,
                factory: Box::new(factory),
            },
        );
    }

    #[must_use]
    pub fn graph_node(&self, id: &str) -> Option<&GraphNodeEntry> {
        self.graph_nodes.get(id)
    }

    #[must_use]
    pub fn instantiate_graph_node(&self, id: &str) -> Option<Box<dyn ExternalNode>> {
        self.graph_nodes.get(id).map(GraphNodeEntry::instantiate)
    }

    #[must_use]
    pub fn graph_node_ids(&self) -> Vec<&str> {
        self.graph_nodes.keys().map(String::as_str).collect()
    }
}
