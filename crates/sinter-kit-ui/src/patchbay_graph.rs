//! Mapeo del patchbay al grafo de audio y validación del documento.

use crate::patchbay::{PatchBayDoc, SignalKind};

impl PatchBayDoc {
    /// ¿La arista de audio `from → to` cerraría un ciclo entre módulos?
    pub(crate) fn audio_would_cycle(&self, from: &str, to: &str) -> bool {
        let (Some(src), Some(dst)) = (
            self.port(from).map(|p| p.module.clone()),
            self.port(to).map(|p| p.module.clone()),
        ) else {
            return false;
        };
        if src == dst {
            return true;
        }
        // DFS desde dst siguiendo aristas de audio existentes.
        let edges = self.graph_edges();
        let mut stack = vec![dst];
        let mut seen: Vec<String> = Vec::new();
        while let Some(m) = stack.pop() {
            if m == src {
                return true;
            }
            if seen.contains(&m) {
                continue;
            }
            seen.push(m.clone());
            for (f, t) in &edges {
                if *f == m {
                    stack.push(t.clone());
                }
            }
        }
        false
    }
    /// Aristas de audio `módulo → módulo` para `sinter-kit-graph`
    /// (`Connection { from, to }`), sin duplicados y en orden de cable.
    #[must_use]
    pub fn graph_edges(&self) -> Vec<(String, String)> {
        let mut edges: Vec<(String, String)> = Vec::new();
        for cable in &self.cables {
            let (Some(f), Some(t)) = (self.port(&cable.from), self.port(&cable.to)) else {
                continue;
            };
            if f.signal != SignalKind::Audio {
                continue;
            }
            let edge = (f.module.clone(), t.module.clone());
            if !edges.contains(&edge) {
                edges.push(edge);
            }
        }
        edges
    }
    /// Conexiones de modulación (CV/gate/MIDI) puerto a puerto: no son
    /// aristas del grafo de audio, alimentan la matriz de modulación.
    #[must_use]
    pub fn modulation_edges(&self) -> Vec<(String, String, SignalKind)> {
        self.cables
            .iter()
            .filter_map(|c| {
                let f = self.port(&c.from)?;
                (f.signal != SignalKind::Audio).then(|| (c.from.clone(), c.to.clone(), f.signal))
            })
            .collect()
    }
    /// Valida el documento entero (ids únicos, puertos y cables sanos).
    pub fn validate(&self) -> Result<(), String> {
        for (i, m) in self.modules.iter().enumerate() {
            if self.modules[..i].iter().any(|o| o.id == m.id) {
                return Err(format!("módulo duplicado: '{}'", m.id));
            }
        }
        for (i, p) in self.ports.iter().enumerate() {
            if self.ports[..i].iter().any(|o| o.id == p.id) {
                return Err(format!("puerto duplicado: '{}'", p.id));
            }
            if !self.modules.iter().any(|m| m.id == p.module) {
                return Err(format!(
                    "puerto '{}' de módulo desconocido '{}'",
                    p.id, p.module
                ));
            }
        }
        let mut probe = PatchBayDoc {
            modules: self.modules.clone(),
            ports: self.ports.clone(),
            ..Default::default()
        };
        for cable in &self.cables {
            probe.connect(&cable.from, &cable.to)?;
        }
        Ok(())
    }
}
