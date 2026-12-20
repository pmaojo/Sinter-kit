//! Modelo de componentes y panel: lo que el DSL declara y el dibujo consume.

use crate::color::Color;
use crate::editors::EditorDoc;
use crate::param::ParamSpec;

pub use crate::component_models::{FaderModel, KnobModel, RockerModel};

/// Tipo de componente con su modelo visual.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ComponentKind {
    Knob(KnobModel),
    Fader(FaderModel),
    /// VU doble crema, bisel negro, zona roja. Valor = posición aguja L.
    VuTwin,
    Button(Color),
    /// Interruptor balancín on/off; valor 0 o 1.
    Rocker(RockerModel),
    /// LED indicador con glow; valor = brillo 0..=1. No interactivo.
    Led(Color),
    /// Botón pulsador con LED integrado; valor 0 o 1.
    LedButton(Color),
    /// Palanca metálica (bat toggle) on/off; valor 0 o 1.
    BatToggle,
    /// Membrana táctil sellada con LED; momentáneo, valor 0 o 1.
    MembraneButton(Color),
    /// Selector con enclavamiento: enclavado queda hundido; valor 0 o 1.
    LatchingButton(Color),
    /// Selector rotativo de N posiciones; valor cuantizado 0..=1.
    RotarySwitch(u8),
    /// Jack hembra con tuerca hexagonal. No interactivo (conexión).
    Jack,
    /// Banana jack de color con tuerca y agujero. No interactivo.
    BananaJack(Color),
    Lcd, // LCD retroiluminado; texto en `Component::text`
    /// Display LED rojo (texto en `text`) / preset coloreado (1 = elegido).
    LedDisplay,
    PresetButton(Color),
    /// Dial grande de programa; categorías en `text` separadas por `|`.
    ProgramDial(u8),
    /// Botón translúcido retroiluminado; valor 0 o 1, glow al encender.
    BacklitButton(Color),
    /// Mini LCD a color con gráfica; título en `text`, curva por valor/aux.
    MiniLcd,
    /// Pad de batería; valor = velocidad del golpe, 0 en reposo.
    Pad(Color),
    /// Fila de 16 pasos; patrón en `Component::steps`, playhead en `aux`.
    StepRow,
    /// Pad XY; valor = X, `value_r` = Y.
    XyPad,
    /// Slider horizontal; valor 0..=1.
    HSlider,
    /// Medidor LED de barra; valor = nivel, `aux` = peak hold.
    LedMeter,
    /// Teclado de piano de 2 octavas; valor = nota 0..=1 (24 semitonos).
    Piano,
    /// Rueda de pitch bend con retorno a centro (0.5) al soltar.
    PitchBend,
    /// Rueda de modulación; valor 0..=1 sin retorno.
    ModWheel,
    /// Editor piano roll; documento en `Component::editor`.
    PianoRoll,
    /// Editor timeline/arranger; documento en `Component::editor`.
    Timeline,
    /// Editor de forma de onda; documento en `Component::editor`.
    Waveform,
    /// Canal de mezclador compuesto; documento en `Component::editor`.
    MixerStrip,
    /// Editor de envolvente AHDSR; documento en `Component::editor`.
    Envelope,
    /// Curva EQ paramétrica; documento en `Component::editor`.
    EqCurve,
    /// Barra de transporte DAW; documento en `Component::editor`.
    TransportBar,
    /// Patchbay de cables entre jacks; documento en `Component::editor`.
    PatchBay,
    /// Matriz de clips de sesión; documento en `Component::editor`.
    SessionGrid,
    /// Lane de automatización; documento en `Component::editor`.
    AutomationLane,
    /// Árbol navegador con búsqueda; documento en `Component::editor`.
    Browser,
    /// Lista de presets; documento en `Component::editor`.
    PresetList,
    /// Menú contextual; documento en `Component::editor`.
    ContextMenu,
    /// Diálogo modal; documento en `Component::editor`.
    ModalDialog,
    /// Dropdown; documento en `Component::editor`.
    Dropdown,
    /// Campo numérico editable; documento en `Component::editor`.
    NumberField,
    /// Cadena de dispositivos; documento en `Component::editor`.
    DeviceChain,
    /// Campo de parámetro tecleable/scrub; documento en `editor`.
    ParameterField,
    SliderField,
    ChoiceField,
    SwitchField,
    SelectField,
    RangeField,
    TextField,
    ColorField,
    ActionField,
    /// Lectura formateada de un valor; documento en `editor`.
    ValueDisplay,
    /// Analizador de espectro en vivo con picos; documento en `editor`.
    SpectrumAnalyzer,
    /// Afinador con aguja en cents; documento en `editor`.
    Tuner,
    /// Rejilla de pads con velocity y choke; documento en `editor`.
    PadGrid,
    /// Tira de seek/scrub con cues y loop; documento en `editor`.
    Scrubber,
    /// Rack: cadenas paralelas + 8 macros; documento en `editor`.
    Rack,
    /// Device browser por estanterías; documento en `editor`.
    DeviceBrowser,
    /// Mesa completa: canales, retornos y master; documento en `editor`.
    Mixer,
    /// Lectura viva de sonido con peak hold; documento en `editor`.
    SoundReadout,
    /// Menú de escala (raíz + tipo); documento en `editor`.
    ScaleMenu,
    /// Menú de edición de notas; documento en `editor`.
    NoteEditMenu,
    /// Búsqueda de notas; documento en `editor`.
    NoteFind,
    /// Plot genérico (curva/barras); documento en `editor`.
    Plot,
}

/// Un componente declarado: identidad, etiqueta, binding y valor.
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub id: String,
    pub label: String,
    /// Ruta del parámetro enlazado, p. ej. `filter.cutoff`.
    pub binding: Option<String>,
    pub kind: ComponentKind,
    /// Valor normalizado 0..=1 (en VU: posición de la aguja izquierda).
    pub value: f32,
    /// Segundo canal en VU doble.
    pub value_r: f32,
    pub default: f32,
    pub param: ParamSpec,
    /// Texto del LCD (o vacío en el resto).
    pub text: String,
    /// Patrón de pasos de StepRow: bit i = paso i activo.
    pub steps: u32,
    /// Auxiliar: playhead (StepRow) o peak hold (LedMeter), 0..=1.
    pub aux: f32,
    /// Documento si es un editor (piano roll/timeline/onda).
    pub editor: Option<EditorDoc>,
}

impl Component {
    #[must_use]
    pub fn new(id: &str, kind: ComponentKind) -> Component {
        let editor = match kind {
            ComponentKind::PianoRoll => Some(EditorDoc::PianoRoll(Default::default())),
            ComponentKind::Timeline => Some(EditorDoc::Timeline(Default::default())),
            ComponentKind::Waveform => Some(EditorDoc::Waveform(
                crate::waveform::WaveformDoc::new(Vec::new(), 44_100),
            )),
            ComponentKind::MixerStrip => Some(EditorDoc::Mixer(Default::default())),
            ComponentKind::Envelope => Some(EditorDoc::Envelope(Default::default())),
            ComponentKind::EqCurve => Some(EditorDoc::Eq(Default::default())),
            ComponentKind::TransportBar => Some(EditorDoc::Transport(Default::default())),
            ComponentKind::PatchBay => Some(EditorDoc::PatchBay(Default::default())),
            ComponentKind::SessionGrid => Some(EditorDoc::SessionGrid(Default::default())),
            ComponentKind::AutomationLane => Some(EditorDoc::AutomationLane(Default::default())),
            ComponentKind::Browser => Some(EditorDoc::Browser(Default::default())),
            ComponentKind::PresetList => Some(EditorDoc::PresetList(Default::default())),
            ComponentKind::ContextMenu => Some(EditorDoc::ContextMenu(Default::default())),
            ComponentKind::ModalDialog => Some(EditorDoc::ModalDialog(Default::default())),
            ComponentKind::Dropdown => Some(EditorDoc::Dropdown(Default::default())),
            ComponentKind::NumberField => Some(EditorDoc::NumberField(Default::default())),
            ComponentKind::DeviceChain => Some(EditorDoc::DeviceChain(Default::default())),
            ComponentKind::ParameterField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Parameter,
            ))),
            ComponentKind::SliderField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Slider,
            ))),
            ComponentKind::ChoiceField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Choice,
            ))),
            ComponentKind::SwitchField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Switch,
            ))),
            ComponentKind::SelectField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Select,
            ))),
            ComponentKind::RangeField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Range,
            ))),
            ComponentKind::TextField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Text,
            ))),
            ComponentKind::ColorField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Color,
            ))),
            ComponentKind::ActionField => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::Action,
            ))),
            ComponentKind::ValueDisplay => Some(EditorDoc::Field(crate::fields::FieldDoc::new(
                crate::fields::FieldKind::ValueDisplay,
            ))),
            ComponentKind::SpectrumAnalyzer => Some(EditorDoc::Spectrum(Default::default())),
            ComponentKind::Tuner => Some(EditorDoc::Tuner(Default::default())),
            ComponentKind::PadGrid => Some(EditorDoc::PadGrid(Default::default())),
            ComponentKind::Scrubber => Some(EditorDoc::Scrubber(Default::default())),
            ComponentKind::Rack => Some(EditorDoc::Rack(Default::default())),
            ComponentKind::DeviceBrowser => Some(EditorDoc::DeviceBrowser(Default::default())),
            ComponentKind::Mixer => Some(EditorDoc::MixerDesk(Default::default())),
            ComponentKind::SoundReadout => Some(EditorDoc::SoundReadout(Default::default())),
            ComponentKind::ScaleMenu => Some(EditorDoc::ScaleMenu(Default::default())),
            ComponentKind::NoteEditMenu => Some(EditorDoc::NoteEditMenu(Default::default())),
            ComponentKind::NoteFind => Some(EditorDoc::NoteFind(Default::default())),
            ComponentKind::Plot => Some(EditorDoc::Plot(Default::default())),
            _ => None,
        };
        let rest = match kind {
            ComponentKind::PitchBend => 0.5,
            ComponentKind::Led(_)
            | ComponentKind::LedButton(_)
            | ComponentKind::MembraneButton(_)
            | ComponentKind::LatchingButton(_)
            | ComponentKind::PresetButton(_)
            | ComponentKind::BacklitButton(_)
            | ComponentKind::BatToggle
            | ComponentKind::Rocker(_)
            | ComponentKind::Button(_)
            | ComponentKind::Pad(_)
            | ComponentKind::ModWheel
            | ComponentKind::LedMeter => 0.0,
            _ => 0.5,
        };
        Component {
            id: id.into(),
            label: id.to_uppercase(),
            binding: None,
            kind,
            value: rest,
            value_r: 0.5,
            default: rest,
            param: ParamSpec::default(),
            text: String::new(),
            steps: 0,
            aux: 0.0,
            editor,
        }
    }
    /// Ángulo del indicador de knob: -135°..=+135°.
    #[must_use]
    pub fn knob_angle(&self) -> f32 {
        -135.0 + self.value.clamp(0.0, 1.0) * 270.0
    }
}
