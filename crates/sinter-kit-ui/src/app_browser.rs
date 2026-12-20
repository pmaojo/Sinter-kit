//! Navegador de la capa aplicación: árbol expandible con búsqueda,
//! selección y arrastre, y lista de presets con categorías y favorito.
//! Modelo plano con profundidad: simple de declarar en YAML y de filtrar.

/// Tipo de nodo del árbol (icono/color en el dibujo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrowserKind {
    #[default]
    Folder,
    Audio,
    Midi,
    Preset,
    Device,
}

impl BrowserKind {
    #[must_use]
    pub fn from_name(name: &str) -> Option<BrowserKind> {
        match name {
            "folder" => Some(Self::Folder),
            "audio" => Some(Self::Audio),
            "midi" => Some(Self::Midi),
            "preset" => Some(Self::Preset),
            "device" => Some(Self::Device),
            _ => None,
        }
    }
    #[must_use]
    pub fn glyph(self) -> &'static str {
        match self {
            Self::Folder => "▸",
            Self::Audio => "♪",
            Self::Midi => "♩",
            Self::Preset => "★",
            Self::Device => "▣",
        }
    }
}

/// Nodo del árbol: la jerarquía es la profundidad en la lista plana.
#[derive(Debug, Clone, PartialEq)]
pub struct BrowserNode {
    pub name: String,
    pub kind: BrowserKind,
    pub depth: u8,
    pub expanded: bool,
}

impl BrowserNode {
    #[must_use]
    pub fn new(name: &str, kind: BrowserKind, depth: u8) -> Self {
        Self {
            name: name.into(),
            kind,
            depth,
            expanded: kind == BrowserKind::Folder,
        }
    }
    #[must_use]
    pub fn is_folder(&self) -> bool {
        self.kind == BrowserKind::Folder
    }
}

/// Documento del navegador.
#[derive(Debug, Clone, PartialEq)]
pub struct BrowserDoc {
    pub nodes: Vec<BrowserNode>,
    pub query: String,
    /// Índice en `nodes` del seleccionado.
    pub selected: Option<usize>,
    /// Primera fila visible (scroll).
    pub scroll: usize,
    /// Nodo en arrastre y posición del fantasma (coords de panel).
    pub drag_node: Option<usize>,
    pub drag_pos: (f32, f32),
    pub dragging: bool,
}

impl Default for BrowserDoc {
    fn default() -> Self {
        let n = |name: &str, kind: BrowserKind, depth: u8| BrowserNode::new(name, kind, depth);
        Self {
            nodes: vec![
                n("Sounds", BrowserKind::Folder, 0),
                n("Drums", BrowserKind::Folder, 1),
                n("Kick 909.wav", BrowserKind::Audio, 2),
                n("Snare Room.wav", BrowserKind::Audio, 2),
                n("Bass", BrowserKind::Folder, 1),
                n("Acid Line.mid", BrowserKind::Midi, 2),
                n("Sub Bass.preset", BrowserKind::Preset, 2),
                n("Devices", BrowserKind::Folder, 0),
                n("Ladder Filter", BrowserKind::Device, 1),
                n("Tape Delay", BrowserKind::Device, 1),
            ],
            query: String::new(),
            selected: Some(2),
            scroll: 0,
            drag_node: None,
            drag_pos: (0.0, 0.0),
            dragging: false,
        }
    }
}

impl BrowserDoc {
    /// Índices visibles: respeta carpetas colapsadas; con búsqueda,
    /// muestra coincidencias y sus ancestros.
    #[must_use]
    pub fn visible_indices(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        let mut out = Vec::new();
        let mut hidden_below: Option<u8> = None;
        for (i, node) in self.nodes.iter().enumerate() {
            if let Some(d) = hidden_below {
                if node.depth > d {
                    continue;
                }
                hidden_below = None;
            }
            if q.is_empty()
                || node.name.to_lowercase().contains(&q)
                || self.has_matching_child(i, &q)
            {
                out.push(i);
            }
            if node.is_folder() && !node.expanded && q.is_empty() {
                hidden_below = Some(node.depth);
            }
        }
        out
    }
    fn has_matching_child(&self, idx: usize, q: &str) -> bool {
        let depth = self.nodes[idx].depth;
        self.nodes[idx + 1..]
            .iter()
            .take_while(|n| n.depth > depth)
            .any(|n| n.name.to_lowercase().contains(q))
    }
    pub fn toggle(&mut self, idx: usize) -> bool {
        match self.nodes.get_mut(idx) {
            Some(n) if n.is_folder() => {
                n.expanded = !n.expanded;
                true
            }
            _ => false,
        }
    }
    pub fn select(&mut self, idx: usize) -> bool {
        if idx < self.nodes.len() {
            self.selected = Some(idx);
            true
        } else {
            false
        }
    }
    /// Mueve la selección entre filas visibles (flechas).
    pub fn move_selection(&mut self, delta: i32) {
        let vis = self.visible_indices();
        if vis.is_empty() {
            return;
        }
        let pos = self
            .selected
            .and_then(|s| vis.iter().position(|&v| v == s))
            .unwrap_or(0) as i32;
        let next = (pos + delta).clamp(0, vis.len() as i32 - 1) as usize;
        self.selected = Some(vis[next]);
        self.scroll = self.scroll.min(next);
    }
    pub fn set_query(&mut self, query: &str) {
        self.query = query.into();
        self.scroll = 0;
        let vis = self.visible_indices();
        if self.selected.is_none_or(|s| !vis.contains(&s)) {
            self.selected = vis.first().copied();
        }
    }
}

/// Un preset de la lista.
#[derive(Debug, Clone, PartialEq)]
pub struct PresetItem {
    pub name: String,
    pub category: String,
    pub favorite: bool,
}

impl PresetItem {
    #[must_use]
    pub fn new(name: &str, category: &str) -> Self {
        Self {
            name: name.into(),
            category: category.into(),
            favorite: false,
        }
    }
}

/// Lista de presets con filtro por categoría y favorito.
#[derive(Debug, Clone, PartialEq)]
pub struct PresetListDoc {
    pub presets: Vec<PresetItem>,
    /// `None` = todas las categorías.
    pub category: Option<String>,
    pub selected: Option<usize>,
    pub scroll: usize,
}

impl Default for PresetListDoc {
    fn default() -> Self {
        let p = |n: &str, c: &str, f: bool| PresetItem {
            name: n.into(),
            category: c.into(),
            favorite: f,
        };
        Self {
            presets: vec![
                p("Warm Pad", "Pads", true),
                p("Glass Arp", "Arps", false),
                p("Acid Bass", "Bass", true),
                p("Sub Pressure", "Bass", false),
                p("Night Drive", "Leads", false),
                p("Soft Keys", "Keys", false),
            ],
            category: None,
            selected: Some(0),
            scroll: 0,
        }
    }
}

impl PresetListDoc {
    /// Categorías en orden de aparición, sin duplicar.
    #[must_use]
    pub fn categories(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for p in &self.presets {
            if !out.contains(&p.category) {
                out.push(p.category.clone());
            }
        }
        out
    }
    #[must_use]
    pub fn visible_indices(&self) -> Vec<usize> {
        self.presets
            .iter()
            .enumerate()
            .filter(|(_, p)| self.category.as_ref().is_none_or(|c| &p.category == c))
            .map(|(i, _)| i)
            .collect()
    }
    pub fn set_category(&mut self, category: Option<String>) {
        self.category = category;
        self.scroll = 0;
        let vis = self.visible_indices();
        if self.selected.is_none_or(|s| !vis.contains(&s)) {
            self.selected = vis.first().copied();
        }
    }
    pub fn toggle_favorite(&mut self, idx: usize) -> bool {
        match self.presets.get_mut(idx) {
            Some(p) => {
                p.favorite = !p.favorite;
                true
            }
            None => false,
        }
    }
    /// Prev/next dentro de lo visible (flechas de la barra de presets).
    pub fn step(&mut self, delta: i32) {
        let vis = self.visible_indices();
        if vis.is_empty() {
            return;
        }
        let pos = self
            .selected
            .and_then(|s| vis.iter().position(|&v| v == s))
            .unwrap_or(0) as i32;
        let next = (pos + delta).rem_euclid(vis.len() as i32) as usize;
        self.selected = Some(vis[next]);
    }
}
