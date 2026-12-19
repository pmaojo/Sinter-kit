use super::VoiceMode;

/// Pila de notas pulsadas de tamaño fijo para los modos mono/legato (prioridad a la última).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteStack {
    notes: [u8; 16],
    len: usize,
}

impl Default for NoteStack {
    fn default() -> Self {
        Self::new()
    }
}

impl NoteStack {
    /// Pila vacía.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            notes: [0; 16],
            len: 0,
        }
    }

    /// Añade `note` arriba de la pila (si ya estaba, la sube). Con la pila llena descarta la
    /// más antigua. Devuelve `true` si había otra nota pulsada antes (nota ligada).
    pub fn press(&mut self, note: u8) -> bool {
        let held = self.len > 0 && !(self.len == 1 && self.notes[0] == note);
        self.release_inner(note);
        if self.len == self.notes.len() {
            self.notes.copy_within(1.., 0);
            self.len -= 1;
        }
        self.notes[self.len] = note;
        self.len += 1;
        held
    }

    fn release_inner(&mut self, note: u8) {
        if let Some(pos) = self.notes[..self.len].iter().position(|&n| n == note) {
            self.notes.copy_within(pos + 1..self.len, pos);
            self.len -= 1;
        }
    }

    /// Quita `note`. Devuelve la nota que debe seguir sonando si era la de arriba y quedan
    /// otras debajo (para volver a ella en mono/legato), o `None`.
    pub fn release(&mut self, note: u8) -> Option<u8> {
        let was_top = self.top() == Some(note);
        self.release_inner(note);
        if was_top {
            self.top()
        } else {
            None
        }
    }

    /// Nota de arriba (la sonante).
    #[must_use]
    pub fn top(&self) -> Option<u8> {
        self.len.checked_sub(1).map(|i| self.notes[i])
    }

    /// `true` si no hay ninguna nota pulsada.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Vacía la pila.
    pub const fn clear(&mut self) {
        self.len = 0;
    }
}

/// Qué hacer con el grupo monofónico al soltar una tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupRelease {
    /// La tecla no era la que sonaba: no cambia nada.
    Nothing,
    /// Volver a esta nota, que sigue pulsada.
    Return(u8),
    /// No queda ninguna tecla: soltar el grupo.
    ReleaseAll,
}

impl NoteStack {
    /// Quita `note` y dice qué debe hacer el grupo mono/legato/unísono.
    pub fn release_action(&mut self, note: u8) -> GroupRelease {
        match self.release(note) {
            Some(prev) => GroupRelease::Return(prev),
            None if self.is_empty() => GroupRelease::ReleaseAll,
            None => GroupRelease::Nothing,
        }
    }
}

/// Decide qué hace una nota nueva con las envolventes en modo mono: `true` = redisparar.
#[must_use]
pub const fn retriggers(mode: VoiceMode, legato_held: bool) -> bool {
    !(matches!(mode, VoiceMode::Legato) && legato_held)
}
