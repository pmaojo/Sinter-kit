//! Controles de aplicación: menú contextual, diálogo modal, dropdown
//! y campo numérico editable. Estado de superficie en el núcleo; la
//! app lee `last_action`/`result`/`selected`/`value` tras el gesto.

/// Entrada de menú contextual (con atajo, marca y separador).
#[derive(Debug, Clone, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub shortcut: String,
    pub enabled: bool,
    pub checked: bool,
    pub separator: bool,
}

impl MenuItem {
    #[must_use]
    pub fn new(label: &str) -> Self {
        Self {
            label: label.into(),
            shortcut: String::new(),
            enabled: true,
            checked: false,
            separator: false,
        }
    }
    #[must_use]
    pub fn separator() -> Self {
        Self {
            label: String::new(),
            shortcut: String::new(),
            enabled: false,
            checked: false,
            separator: true,
        }
    }
}

/// Menú contextual: botón disparador + lista flotante en su celda.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextMenuDoc {
    pub items: Vec<MenuItem>,
    pub open: bool,
    pub highlighted: Option<usize>,
    /// Última acción elegida (la consume la app).
    pub last_action: Option<String>,
}

impl Default for ContextMenuDoc {
    fn default() -> Self {
        let item = |label: &str, shortcut: &str| MenuItem {
            shortcut: shortcut.into(),
            ..MenuItem::new(label)
        };
        Self {
            items: vec![
                item("Rename", "F2"),
                item("Duplicate", "Ctrl+D"),
                MenuItem {
                    checked: true,
                    ..item("Show in browser", "")
                },
                MenuItem::separator(),
                item("Freeze track", ""),
                MenuItem {
                    enabled: false,
                    ..item("Export…", "")
                },
                item("Delete", "Del"),
            ],
            open: true,
            highlighted: Some(1),
            last_action: None,
        }
    }
}

impl ContextMenuDoc {
    pub fn choose(&mut self, idx: usize) -> bool {
        match self.items.get(idx) {
            Some(item) if item.enabled && !item.separator => {
                self.last_action = Some(item.label.clone());
                self.open = false;
                true
            }
            _ => false,
        }
    }
    /// Resalta la siguiente entrada habilitada (flechas).
    pub fn move_highlight(&mut self, delta: i32) {
        if self.items.is_empty() {
            return;
        }
        let mut i = self.highlighted.map_or(0, |h| h as i32);
        for _ in 0..self.items.len() {
            i = (i + delta).rem_euclid(self.items.len() as i32);
            let item = &self.items[i as usize];
            if item.enabled && !item.separator {
                self.highlighted = Some(i as usize);
                return;
            }
        }
    }
}

/// Diálogo modal con botones; `result` = índice del botón pulsado.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogDoc {
    pub title: String,
    pub message: String,
    pub buttons: Vec<String>,
    pub open: bool,
    pub focused: usize,
    pub result: Option<usize>,
}

impl Default for DialogDoc {
    fn default() -> Self {
        Self {
            title: "Delete clip?".into(),
            message: "“Acid Line” will be removed from the session.".into(),
            buttons: vec!["Cancel".into(), "Delete".into()],
            open: true,
            focused: 0,
            result: None,
        }
    }
}

impl DialogDoc {
    pub fn press_button(&mut self, idx: usize) -> bool {
        if idx < self.buttons.len() {
            self.result = Some(idx);
            self.open = false;
            true
        } else {
            false
        }
    }
    pub fn reopen(&mut self) {
        self.open = true;
        self.result = None;
        self.focused = 0;
    }
}

/// Dropdown: campo cerrado + lista desplegable con resaltado.
#[derive(Debug, Clone, PartialEq)]
pub struct DropdownDoc {
    pub options: Vec<String>,
    pub selected: usize,
    pub open: bool,
    pub highlighted: usize,
}

impl Default for DropdownDoc {
    fn default() -> Self {
        Self {
            options: ["Saw", "Square", "Triangle", "Noise", "Wavetable"]
                .iter()
                .map(|s| (*s).into())
                .collect(),
            selected: 0,
            open: false,
            highlighted: 0,
        }
    }
}

impl DropdownDoc {
    pub fn choose(&mut self, idx: usize) -> bool {
        if idx < self.options.len() {
            self.selected = idx;
            self.highlighted = idx;
            self.open = false;
            true
        } else {
            false
        }
    }
    pub fn toggle_open(&mut self) {
        self.open = !self.open;
        if self.open {
            self.highlighted = self.selected;
        }
    }
    pub fn move_highlight(&mut self, delta: i32) {
        if self.options.is_empty() {
            return;
        }
        let next = (self.highlighted as i32 + delta).clamp(0, self.options.len() as i32 - 1);
        self.highlighted = next as usize;
    }
    /// Type-ahead: salta a la primera opción que empieza por la letra.
    pub fn type_ahead(&mut self, ch: char) -> bool {
        let needle = ch.to_lowercase().next().unwrap_or(ch);
        match self
            .options
            .iter()
            .position(|o| o.to_lowercase().starts_with(needle))
        {
            Some(i) => {
                self.highlighted = i;
                if !self.open {
                    self.selected = i;
                }
                true
            }
            None => false,
        }
    }
}
