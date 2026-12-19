//! Pruebas del editor sin DAW ni pantalla: gesto → automatización
//! saliente, automatización entrante → panel y raster software.

use super::super::params::DynamicParams;
use super::raster;
use super::surface::PanelSurface;
use crate::HostParam;
use nice_plug::context::gui::{GuiContext, GuiContextInner};
use nice_plug::context::PluginApi;
use nice_plug::params::internals::ParamPtr;
use nice_plug::params::Param;
use nice_plug::plugin::PluginState;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const PANEL: &str = "schema: 1\ntitle: TEST\ntheme: classic\nrows:\n  - - id: cutoff\n      kind: knob\n      model: chicken_head\n      label: CUTOFF\n      bind: filter.cutoff\n      value: 0.5\n    - id: level\n      kind: fader\n      model: mixer_concave\n      label: LEVEL\n      bind: amp.level\n      value: 0.5\n";
const PARAMS: &[HostParam] = &[
    HostParam::normalized("filter.cutoff", "Cutoff", 0.5),
    HostParam::normalized("amp.level", "Level", 0.5),
];

#[derive(Debug, Clone, PartialEq)]
enum HostCall {
    Begin,
    Set(f32),
    End,
}

/// Host falso: graba la automatización y la aplica al parámetro,
/// como hace el wrapper real tras `ParamSetter`.
struct RecordingHost {
    calls: Arc<Mutex<Vec<HostCall>>>,
}

impl GuiContextInner for RecordingHost {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }
    unsafe fn raw_begin_set_parameter(&self, _param: ParamPtr) {
        self.calls.lock().unwrap().push(HostCall::Begin);
    }
    unsafe fn raw_set_parameter_normalized(&self, param: ParamPtr, normalized: f32) {
        self.calls.lock().unwrap().push(HostCall::Set(normalized));
        // SAFETY: el puntero viene de DynamicParams vivo en el test.
        unsafe { param._internal_set_normalized_value(normalized) };
    }
    unsafe fn raw_end_set_parameter(&self, _param: ParamPtr) {
        self.calls.lock().unwrap().push(HostCall::End);
    }
    fn get_state(&self) -> PluginState {
        PluginState {
            version: String::new(),
            params: BTreeMap::new(),
            fields: BTreeMap::new(),
        }
    }
    fn set_state(&self, _state: PluginState) {}
    fn request_restart(&self) {}
}

fn surface() -> (PanelSurface, Arc<DynamicParams>, Arc<Mutex<Vec<HostCall>>>) {
    let params = Arc::new(DynamicParams::new(PARAMS, Arc::new(Mutex::new(Vec::new()))));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let gui = GuiContext::new(Arc::new(RecordingHost {
        calls: Arc::clone(&calls),
    }));
    let surface = PanelSurface::new(PANEL, None, PARAMS, Arc::clone(&params), gui).unwrap();
    (surface, params, calls)
}

fn knob_center() -> (f32, f32) {
    let (panel, _) = sinter_kit_ui::yaml::load_panel(PANEL, None).unwrap();
    let center = panel.layout()[0].center();
    (center.x, center.y)
}

#[test]
fn gesture_emits_begin_set_end_automation() {
    let (mut surface, params, calls) = surface();
    let (x, y) = knob_center();
    surface.pointer_down(x, y, 0);
    surface.pointer_move(x, y - 120.0, false);
    surface.pointer_up();
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.first(), Some(&HostCall::Begin), "{calls:?}");
    assert_eq!(calls.last(), Some(&HostCall::End), "{calls:?}");
    let sets: Vec<f32> = calls
        .iter()
        .filter_map(|c| match c {
            HostCall::Set(v) => Some(*v),
            _ => None,
        })
        .collect();
    assert!(sets.len() >= 2, "{calls:?}");
    assert!(*sets.last().unwrap() > 0.9, "drag arriba sube: {sets:?}");
    // El host aplicó el valor: el parámetro refleja el gesto.
    assert!(params.value(0) > 0.9);
}

#[test]
fn wheel_change_is_wrapped_as_gesture() {
    let (mut surface, _params, calls) = surface();
    let (x, y) = knob_center();
    surface.wheel(x, y, 1.0, false);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert_eq!(calls[0], HostCall::Begin);
    assert!(matches!(calls[1], HostCall::Set(v) if v > 0.5));
    assert_eq!(calls[2], HostCall::End);
}

#[test]
fn host_automation_is_reflected_in_panel() {
    let (mut surface, params, _calls) = surface();
    surface.mark_clean();
    let before = raster::render(&surface.display_list(), 640, 320).unwrap();
    // Automatización entrante: el host mueve el parámetro.
    // SAFETY: puntero de DynamicParams vivo durante el test.
    unsafe {
        params
            .param(0)
            .as_ptr()
            ._internal_set_normalized_value(0.05)
    };
    surface.sync_from_host();
    assert!(surface.is_dirty(), "el panel debe repintar");
    let after = raster::render(&surface.display_list(), 640, 320).unwrap();
    assert_ne!(before.data(), after.data(), "el knob debe moverse");
}

#[test]
fn raster_paints_panel_not_blank() {
    let (surface, _params, _calls) = surface();
    let pixmap = raster::render(&surface.display_list(), 800, 400).unwrap();
    let mut colors = std::collections::HashSet::new();
    let mut painted = 0usize;
    for px in pixmap.pixels() {
        colors.insert((px.red(), px.green(), px.blue()));
        if (px.red(), px.green(), px.blue()) != (24, 24, 26) {
            painted += 1;
        }
    }
    assert!(colors.len() > 30, "solo {} colores", colors.len());
    assert!(
        painted > pixmap.pixels().len() / 4,
        "panel casi vacío: {painted}"
    );
}
