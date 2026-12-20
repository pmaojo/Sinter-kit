//! Device browser por estanterías (shelves): filas temáticas de
//! tarjetas de dispositivo con búsqueda que filtra cruzando
//! estanterías y arrastre hacia la cadena/rack. Complementa el
//! árbol de `app_browser`: aquí se navega por colecciones, no rutas.

use crate::color::Color;

/// Tarjeta de dispositivo en una estantería.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfItem {
    pub name: String,
    /// Tipo visible: FILTER, DELAY, SYNTH…
    pub kind: String,
    pub color: Color,
    pub tags: Vec<String>,
    pub favorite: bool,
}

impl ShelfItem {
    #[must_use]
    pub fn new(name: &str, kind: &str, color: Color) -> Self {
        Self {
            name: name.into(),
            kind: kind.into(),
            color,
            tags: Vec::new(),
            favorite: false,
        }
    }
    fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.name.to_lowercase().contains(query)
            || self.kind.to_lowercase().contains(query)
            || self.tags.iter().any(|t| t.to_lowercase().contains(query))
    }
}

/// Estantería temática del browser.
#[derive(Debug, Clone, PartialEq)]
pub struct Shelf {
    pub name: String,
    pub items: Vec<ShelfItem>,
}

impl Shelf {
    #[must_use]
    pub fn new(name: &str, items: Vec<ShelfItem>) -> Self {
        Self {
            name: name.into(),
            items,
        }
    }
}

/// Documento del device browser por estanterías.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceBrowserDoc {
    pub shelves: Vec<Shelf>,
    pub query: String,
    /// Seleccionado `(estantería, ítem)`.
    pub selected: Option<(usize, usize)>,
    /// Ítem en arrastre y posición del fantasma (coords de panel).
    pub drag_item: Option<(usize, usize)>,
    pub drag_pos: (f32, f32),
    pub dragging: bool,
}

impl Default for DeviceBrowserDoc {
    fn default() -> Self {
        let item = |n: &str, k: &str, c: Color, tags: &[&str]| ShelfItem {
            tags: tags.iter().map(|t| (*t).into()).collect(),
            ..ShelfItem::new(n, k, c)
        };
        Self {
            shelves: vec![
                Shelf::new(
                    "Instruments",
                    vec![
                        item(
                            "Analog Keys",
                            "SYNTH",
                            Color::rgb(238, 106, 32),
                            &["bass", "lead"],
                        ),
                        item("Wavetable", "SYNTH", Color::rgb(48, 140, 220), &["pad"]),
                        item("Drum Rack", "DRUMS", Color::rgb(62, 204, 92), &["kit"]),
                        item("Sampler", "SAMPLE", Color::rgb(196, 84, 220), &["loop"]),
                    ],
                ),
                Shelf::new(
                    "Audio Effects",
                    vec![
                        item("Ladder", "FILTER", Color::rgb(238, 106, 32), &["acid"]),
                        item("Glue", "COMP", Color::rgb(62, 204, 92), &["mix"]),
                        item("Tape Echo", "DELAY", Color::rgb(48, 140, 220), &["dub"]),
                        item("Hall", "REVERB", Color::rgb(196, 84, 220), &["space"]),
                        item("Saturator", "DRIVE", Color::rgb(220, 80, 60), &["warm"]),
                    ],
                ),
                Shelf::new(
                    "MIDI Effects",
                    vec![
                        item("Arpeggiator", "ARP", Color::rgb(240, 190, 60), &["pattern"]),
                        item("Chord", "CHORD", Color::rgb(90, 200, 200), &["harmony"]),
                        item("Scale", "SCALE", Color::rgb(160, 160, 240), &["key"]),
                    ],
                ),
            ],
            query: String::new(),
            selected: Some((0, 0)),
            drag_item: None,
            drag_pos: (0.0, 0.0),
            dragging: false,
        }
    }
}

impl DeviceBrowserDoc {
    /// Ítems visibles por estantería según la búsqueda; las
    /// estanterías sin coincidencias desaparecen de la vista.
    #[must_use]
    pub fn visible(&self) -> Vec<(usize, Vec<usize>)> {
        let q = self.query.trim().to_lowercase();
        self.shelves
            .iter()
            .enumerate()
            .filter_map(|(s, shelf)| {
                let items: Vec<usize> = shelf
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| item.matches(&q))
                    .map(|(i, _)| i)
                    .collect();
                (!items.is_empty()).then_some((s, items))
            })
            .collect()
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.into();
        let vis = self.visible();
        let still = self
            .selected
            .is_some_and(|(s, i)| vis.iter().any(|(vs, items)| *vs == s && items.contains(&i)));
        if !still {
            self.selected = vis.first().map(|(s, items)| (*s, items[0]));
        }
    }

    pub fn select(&mut self, shelf: usize, item: usize) -> bool {
        if self
            .shelves
            .get(shelf)
            .is_some_and(|s| item < s.items.len())
        {
            self.selected = Some((shelf, item));
            true
        } else {
            false
        }
    }

    /// Navega por lo visible: `dx` dentro de la estantería, `dy`
    /// entre estanterías (conservando la columna si existe).
    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        let vis = self.visible();
        if vis.is_empty() {
            return;
        }
        let (shelf, item) = self.selected.unwrap_or((vis[0].0, vis[0].1[0]));
        let row = vis.iter().position(|(s, _)| *s == shelf).unwrap_or(0) as i32;
        let row = (row + dy).clamp(0, vis.len() as i32 - 1) as usize;
        let (next_shelf, items) = &vis[row];
        let col = items.iter().position(|&i| i == item).unwrap_or(0) as i32;
        let col = (col + dx).clamp(0, items.len() as i32 - 1) as usize;
        self.selected = Some((*next_shelf, items[col]));
    }

    pub fn toggle_favorite(&mut self, shelf: usize, item: usize) -> bool {
        match self
            .shelves
            .get_mut(shelf)
            .and_then(|s| s.items.get_mut(item))
        {
            Some(it) => {
                it.favorite = !it.favorite;
                true
            }
            None => false,
        }
    }

    /// Ítem seleccionado, si lo hay.
    #[must_use]
    pub fn selected_item(&self) -> Option<&ShelfItem> {
        let (s, i) = self.selected?;
        self.shelves.get(s)?.items.get(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_crosses_shelves_and_navigation() {
        let mut doc = DeviceBrowserDoc::default();
        doc.set_query("delay");
        let vis = doc.visible();
        assert_eq!(vis.len(), 1);
        assert_eq!(doc.selected_item().unwrap().name, "Tape Echo");
        doc.set_query("");
        doc.select(0, 0);
        doc.move_selection(1, 0);
        assert_eq!(doc.selected, Some((0, 1)));
        doc.move_selection(0, 1);
        assert_eq!(doc.selected, Some((1, 1)));
        assert!(doc.toggle_favorite(1, 1));
        assert!(doc.shelves[1].items[1].favorite);
    }
}
