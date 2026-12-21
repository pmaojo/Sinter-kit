//! Motor multipista de estudio (`StudioEngine`): pistas con `SynthEngine`,
//! cadena de insertos, compensación de latencia (PDC), buses auxiliares,
//! master bus, medidores atómicos y telemetría de carga del callback.
//!
//! Cero asignaciones y cero bloqueos en [`StudioEngine::process_block`].

use crate::callback_load::{CallbackLoad, LoadTimer};
use crate::denormal::enable_flush_to_zero;
use crate::insert::InsertChain;
use crate::level_meter::{BlockLevel, LevelMeter};
use crate::mixer::{mix_scaled, AuxBus, ChannelStrip, MasterBus, MAX_AUX_BUSES};
use crate::pdc::{DelayLine, MAX_COMPENSATION};
use sinter_kit_synth_api::{EngineEvent, EngineId, SynthEngine};
use std::sync::Arc;

/// Pista individual del motor de estudio.
pub struct StudioTrack {
    pub id: EngineId,
    pub name: String,
    pub engine: Box<dyn SynthEngine>,
    pub inserts: InsertChain,
    pub strip: ChannelStrip,
    pub meter: Arc<LevelMeter>,
    pdc: DelayLine,
}

impl StudioTrack {
    /// Latencia total introducida por la pista (instrumento + insertos activos).
    #[must_use]
    pub fn total_latency_samples(&self) -> usize {
        self.engine.latency_samples() + self.inserts.total_latency_samples()
    }
}

/// Motor multipista completo para DAWs y grooveboxes.
pub struct StudioEngine {
    tracks: Vec<StudioTrack>,
    buses: [AuxBus; MAX_AUX_BUSES],
    master: MasterBus,
    load: Arc<CallbackLoad>,
    scratch_l: Vec<f32>,
    scratch_r: Vec<f32>,
    routed: Vec<EngineEvent>,
    sample_rate: f32,
    max_block_size: usize,
}

impl Default for StudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl StudioEngine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            buses: [
                AuxBus::new("Aux 1"),
                AuxBus::new("Aux 2"),
                AuxBus::new("Aux 3"),
                AuxBus::new("Aux 4"),
            ],
            master: MasterBus::default(),
            load: Arc::new(CallbackLoad::default()),
            scratch_l: Vec::new(),
            scratch_r: Vec::new(),
            routed: Vec::new(),
            sample_rate: 48_000.0,
            max_block_size: 0,
        }
    }

    /// Añade una pista y devuelve su `EngineId` estable para eventos.
    pub fn add_track(
        &mut self,
        name: impl Into<String>,
        mut engine: Box<dyn SynthEngine>,
    ) -> EngineId {
        if self.max_block_size > 0 {
            engine.prepare(self.sample_rate, self.max_block_size);
        }
        let id = EngineId(self.tracks.len() as u32);
        let mut inserts = InsertChain::new();
        if self.max_block_size > 0 {
            inserts.prepare(self.sample_rate, self.max_block_size);
        }
        self.tracks.push(StudioTrack {
            id,
            name: name.into(),
            engine,
            inserts,
            strip: ChannelStrip::default(),
            meter: Arc::new(LevelMeter::new()),
            pdc: DelayLine::default(),
        });
        id
    }

    #[must_use]
    pub fn track_count(&self) -> usize {
        self.tracks.len()
    }

    pub fn track_mut(&mut self, id: EngineId) -> Option<&mut StudioTrack> {
        self.tracks.get_mut(id.0 as usize)
    }

    pub fn bus_mut(&mut self, index: usize) -> Option<&mut AuxBus> {
        self.buses.get_mut(index)
    }

    pub fn master_mut(&mut self) -> &mut MasterBus {
        &mut self.master
    }

    #[must_use]
    pub fn load(&self) -> Arc<CallbackLoad> {
        Arc::clone(&self.load)
    }

    #[must_use]
    pub fn master_meter(&self) -> Arc<LevelMeter> {
        Arc::clone(&self.master.meter)
    }

    #[must_use]
    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    /// Latencia total compensada del motor (pistas + buses + master).
    #[must_use]
    pub fn total_latency_samples(&self) -> usize {
        let max_track = self.max_track_latency();
        let max_bus = self.max_bus_latency();
        max_track + max_bus + self.master.inserts.total_latency_samples()
    }

    /// Preasigna todos los búferes de mezcla, PDC, insertos y buses.
    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize) {
        self.sample_rate = sample_rate;
        self.max_block_size = max_block_size;
        self.scratch_l = vec![0.0; max_block_size];
        self.scratch_r = vec![0.0; max_block_size];
        self.routed.reserve(1024);
        for track in &mut self.tracks {
            track.engine.prepare(sample_rate, max_block_size);
            track.inserts.prepare(sample_rate, max_block_size);
            track.pdc.reset();
        }
        for bus in &mut self.buses {
            bus.prepare(sample_rate, max_block_size);
        }
        self.master.prepare(sample_rate, max_block_size);
    }

    /// Silencia todas las pistas, insertos, buses y líneas de retardo PDC.
    pub fn reset(&mut self) {
        for track in &mut self.tracks {
            track.engine.reset();
            track.inserts.reset();
            track.pdc.reset();
        }
        for bus in &mut self.buses {
            bus.reset();
        }
        self.master.reset();
    }

    /// Renderiza un bloque estéreo completo (pistas → insertos → PDC → envíos
    /// → buses → master) sobrescribiendo `output_l`/`output_r`.
    ///
    /// Sin asignaciones ni bloqueos si `frames <= max_block_size` y los eventos
    /// caben en la capacidad reservada en [`Self::prepare`].
    pub fn process_block(
        &mut self,
        output_l: &mut [f32],
        output_r: &mut [f32],
        events: &[EngineEvent],
    ) {
        enable_flush_to_zero();
        let frames = output_l.len().min(output_r.len()).min(self.scratch_l.len());
        if frames == 0 {
            return;
        }
        let _timer = LoadTimer::start(&self.load, frames, self.sample_rate as u32);

        output_l[..frames].fill(0.0);
        output_r[..frames].fill(0.0);
        for bus in &mut self.buses {
            bus.buf_l[..frames].fill(0.0);
            bus.buf_r[..frames].fill(0.0);
        }

        let any_solo = self.tracks.iter().any(|t| t.strip.solo);
        let max_track_lat = self.max_track_latency();

        for track in &mut self.tracks {
            self.routed.clear();
            self.routed.extend(
                events
                    .iter()
                    .filter(|e| e.target == track.id || e.target == EngineId::BROADCAST),
            );
            let sl = &mut self.scratch_l[..frames];
            let sr = &mut self.scratch_r[..frames];
            sl.fill(0.0);
            sr.fill(0.0);

            track
                .engine
                .process_block(sl, sr, &self.routed, self.sample_rate);
            track.inserts.process(sl, sr, self.sample_rate);

            let comp = max_track_lat.saturating_sub(track.total_latency_samples());
            track.pdc.process(sl, sr, comp);

            let (gl, gr) = track.strip.effective_gains(any_solo);
            track.meter.accumulate(BlockLevel::measure(sl, sr, gl, gr));

            if gl != 0.0 || gr != 0.0 {
                mix_scaled(output_l, output_r, sl, sr, gl, gr, frames);
                for (b_idx, &send_lvl) in track.strip.sends.iter().enumerate() {
                    if send_lvl > 0.0 {
                        let bus = &mut self.buses[b_idx];
                        mix_scaled(
                            &mut bus.buf_l,
                            &mut bus.buf_r,
                            sl,
                            sr,
                            gl * send_lvl,
                            gr * send_lvl,
                            frames,
                        );
                    }
                }
            }
        }

        let max_bus_lat = self.max_bus_latency();
        self.master.dry_pdc.process(
            &mut output_l[..frames],
            &mut output_r[..frames],
            max_bus_lat,
        );

        for bus in &mut self.buses {
            let bl = &mut bus.buf_l[..frames];
            let br = &mut bus.buf_r[..frames];
            bus.inserts.process(bl, br, self.sample_rate);
            let comp = max_bus_lat.saturating_sub(bus.inserts.total_latency_samples());
            bus.pdc.process(bl, br, comp);
            let (gl, gr) = bus.strip.effective_gains(false);
            bus.meter.accumulate(BlockLevel::measure(bl, br, gl, gr));
            if gl != 0.0 || gr != 0.0 {
                mix_scaled(output_l, output_r, bl, br, gl, gr, frames);
            }
        }

        self.master.inserts.process(
            &mut output_l[..frames],
            &mut output_r[..frames],
            self.sample_rate,
        );
        let mg = self.master.gain.max(0.0);
        if (mg - 1.0).abs() > f32::EPSILON {
            for i in 0..frames {
                output_l[i] *= mg;
                output_r[i] *= mg;
            }
        }
        self.master.meter.accumulate(BlockLevel::measure(
            &output_l[..frames],
            &output_r[..frames],
            1.0,
            1.0,
        ));
    }

    fn max_track_latency(&self) -> usize {
        self.tracks
            .iter()
            .map(StudioTrack::total_latency_samples)
            .max()
            .unwrap_or(0)
            .min(MAX_COMPENSATION)
    }

    fn max_bus_latency(&self) -> usize {
        self.buses
            .iter()
            .map(|b| b.inserts.total_latency_samples())
            .max()
            .unwrap_or(0)
            .min(MAX_COMPENSATION)
    }
}
