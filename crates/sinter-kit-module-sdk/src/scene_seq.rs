//! Secuenciador de pasos/escenas `#![no_std]` sin asignaciones para hardware
//! embebido y dispositivos con pantalla LCD.

/// Máximo de canales seguidos para limpieza automática de `NoteOff`.
pub const MAX_SCENE_CHANNELS: usize = 15;
/// Máximo de notas simultáneas sostenidas por canal (p. ej. un acorde).
pub const MAX_NOTES_PER_CHANNEL: usize = 6;

/// Disparo individual dentro de una escena.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneStep {
    pub channel: u8,
    pub step: u8,
    pub note: u8,
    pub velocity: u8,
}

/// Definición estática de una escena reproducible sin heap.
#[derive(Debug, Clone, Copy)]
pub struct SceneDef {
    pub name: &'static [u8],
    pub bpm: u16,
    pub length_steps: u8,
    pub steps: &'static [SceneStep],
}

/// Secuenciador determinista `no_alloc` con cambio de escena cuantizado al
/// inicio de compás y soporte de canales sostenidos (pads).
pub struct SceneSequencer {
    pub bpm: u16,
    pub active_scene: usize,
    pub current_step: u8,
    pub playing: bool,
    /// Escena en cola que entra al volver al paso 0.
    pub pending_scene: Option<usize>,
    /// Bit por canal: mantiene notas hasta que el canal dispara otra o expira `sustain_len`.
    pub sustain_mask: u16,
    pub sustain_len: [u8; MAX_SCENE_CHANNELS],
    held_age: [u8; MAX_SCENE_CHANNELS],
    release_sustain: bool,
    started: bool,
    sample_acc: u32,
    active_notes: [[Option<u8>; MAX_NOTES_PER_CHANNEL]; MAX_SCENE_CHANNELS],
}

impl SceneSequencer {
    #[must_use]
    pub const fn new(bpm: u16) -> Self {
        Self {
            bpm,
            active_scene: 0,
            current_step: 0,
            playing: true,
            pending_scene: None,
            sustain_mask: 0,
            sustain_len: [u8::MAX; MAX_SCENE_CHANNELS],
            held_age: [0; MAX_SCENE_CHANNELS],
            release_sustain: false,
            started: false,
            sample_acc: 0,
            active_notes: [[None; MAX_NOTES_PER_CHANNEL]; MAX_SCENE_CHANNELS],
        }
    }

    pub fn set_scene(&mut self, scenes: &[SceneDef], idx: usize) {
        if scenes.is_empty() {
            return;
        }
        self.pending_scene = None;
        self.active_scene = idx % scenes.len();
        self.bpm = scenes[self.active_scene].bpm.clamp(40, 240);
        self.current_step = 0;
        self.started = false;
        self.sample_acc = 0;
    }

    pub fn queue_scene(&mut self, idx: usize) {
        self.pending_scene = Some(idx);
    }

    pub fn release_all(&mut self, mut emit: impl FnMut(u8, u8, f32, bool)) {
        for (ch, slots) in self.active_notes.iter_mut().enumerate() {
            for slot in slots.iter_mut() {
                if let Some(note) = slot.take() {
                    emit(ch as u8, note, 0.0, false);
                }
            }
        }
        self.started = false;
        self.sample_acc = 0;
    }

    /// Avanza `frames` muestras a `sample_rate`, invocando `emit(ch, note, vel, down)`.
    pub fn advance_block(
        &mut self,
        scenes: &[SceneDef],
        frames: u32,
        sample_rate: f32,
        mut emit: impl FnMut(u8, u8, f32, bool),
    ) {
        if !self.playing || sample_rate <= 0.0 {
            return;
        }
        let (mut steps, mut len_steps) = if scenes.is_empty() {
            (&[][..], 16u8)
        } else {
            let scene = &scenes[self.active_scene % scenes.len()];
            (scene.steps, scene.length_steps.max(1))
        };
        let bpm = u32::from(self.bpm.clamp(40, 240));
        let sr = (sample_rate as u32).max(1);
        let samples_per_step = (sr.saturating_mul(15) / bpm).max(1);

        if !self.started {
            self.started = true;
            self.trigger_step(steps, self.current_step, &mut emit);
        }

        self.sample_acc = self.sample_acc.saturating_add(frames);
        while self.sample_acc >= samples_per_step {
            self.sample_acc -= samples_per_step;
            self.current_step = (self.current_step + 1) % len_steps;
            if self.current_step == 0 {
                if let Some(p) = self.pending_scene.take() {
                    if !scenes.is_empty() {
                        self.active_scene = p % scenes.len();
                        self.bpm = scenes[self.active_scene].bpm.clamp(40, 240);
                        steps = scenes[self.active_scene].steps;
                        len_steps = scenes[self.active_scene].length_steps.max(1);
                        self.release_sustain = true;
                    }
                }
            }
            self.trigger_step(steps, self.current_step, &mut emit);
        }
    }

    fn trigger_step(
        &mut self,
        steps: &[SceneStep],
        step_idx: u8,
        emit: &mut impl FnMut(u8, u8, f32, bool),
    ) {
        for (ch, slots) in self.active_notes.iter_mut().enumerate() {
            let mut held = !self.release_sustain
                && self.sustain_mask & (1 << ch) != 0
                && !steps
                    .iter()
                    .any(|s| s.step == step_idx && usize::from(s.channel) == ch);
            if held {
                self.held_age[ch] = self.held_age[ch].saturating_add(1);
                held = self.held_age[ch] < self.sustain_len[ch];
            }
            if held {
                continue;
            }
            for slot in slots.iter_mut() {
                if let Some(prev_note) = slot.take() {
                    emit(ch as u8, prev_note, 0.0, false);
                }
            }
        }
        self.release_sustain = false;
        for s in steps {
            if s.step == step_idx {
                let ch = s.channel as usize;
                let vel = f32::from(s.velocity.min(127)) / 127.0;
                emit(s.channel, s.note, vel, true);
                if ch < MAX_SCENE_CHANNELS {
                    self.held_age[ch] = 0;
                    if let Some(free) = self.active_notes[ch].iter_mut().find(|n| n.is_none()) {
                        *free = Some(s.note);
                    }
                }
            }
        }
    }
}
