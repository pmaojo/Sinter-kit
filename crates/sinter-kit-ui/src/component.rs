//! Modelo de componentes y panel: lo que el DSL declara y el dibujo consume.

use crate::color::Color;
use crate::editors::EditorDoc;
use crate::param::ParamSpec;

/// Modelos de knob pedidos por Pelayo (referencias 2026-12-18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobModel {
    ChickenHead,
    KnurledAlu,
    Skirted,
    StarBakelite,
    MiniColor(Color),
    FacetedSkirt,
    FacetedAluTop,
    WedgePointer,
    /// Cilíndrico estriado fino, tapa plana con marca.
    FineRibbed,
    /// Falda cónica estriada con tapa grande de aluminio.
    ConicalSkirtAlu,
    Winged,
    /// Estrecho y alto, estriado, tapa plateada.
    RibbedSilverTop,
    /// Falda cromada ancha y cuerpo moleteado oscuro.
    ChromeSkirt,
    SmoothMatte,
    SolidAlu,
    /// Aluminio con falda y triángulo índice.
    AluSkirtTriangle,
    /// Metal moleteado total con ranura diametral.
    KnurledMetalSlot,
    BoneFaceted,
}

impl KnobModel {
    /// Nombre en el DSL/YAML.
    #[must_use]
    pub fn from_name(name: &str, color: Option<Color>) -> Option<KnobModel> {
        match name {
            "chicken_head" => Some(Self::ChickenHead),
            "knurled_alu" => Some(Self::KnurledAlu),
            "skirted" => Some(Self::Skirted),
            "star_bakelite" => Some(Self::StarBakelite),
            "mini_color" => Some(Self::MiniColor(color.unwrap_or(Color::rgb(210, 52, 44)))),
            "faceted_skirt" => Some(Self::FacetedSkirt),
            "faceted_alu_top" => Some(Self::FacetedAluTop),
            "wedge_pointer" => Some(Self::WedgePointer),
            "fine_ribbed" => Some(Self::FineRibbed),
            "conical_skirt_alu" => Some(Self::ConicalSkirtAlu),
            "winged" => Some(Self::Winged),
            "ribbed_silver_top" => Some(Self::RibbedSilverTop),
            "chrome_skirt" => Some(Self::ChromeSkirt),
            "smooth_matte" => Some(Self::SmoothMatte),
            "solid_alu" => Some(Self::SolidAlu),
            "alu_skirt_triangle" => Some(Self::AluSkirtTriangle),
            "knurled_metal_slot" => Some(Self::KnurledMetalSlot),
            "bone_faceted" => Some(Self::BoneFaceted),
            _ => None,
        }
    }
}

/// Modelos de fader pedidos por Pelayo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaderModel {
    /// Cap cóncavo estriado de mesa de mezclas.
    MixerConcave,
    /// Cap robusto negro con línea de color.
    ChunkyColor(Color),
    /// Banco de panel F1-F4 / slider fino de poli con línea de color.
    PanelBank,
    SlimColor(Color),
}

impl FaderModel {
    #[must_use]
    pub fn from_name(name: &str, color: Option<Color>) -> Option<FaderModel> {
        match name {
            "mixer_concave" => Some(Self::MixerConcave),
            "chunky_color" => Some(Self::ChunkyColor(color.unwrap_or(Color::rgb(232, 140, 48)))),
            "panel_bank" => Some(Self::PanelBank),
            "slim_color" => Some(Self::SlimColor(color.unwrap_or(Color::rgb(244, 110, 28)))),
            _ => None,
        }
    }
}

/// Variantes de color del interruptor balancín (rocker).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RockerModel {
    Orange,
    Teal,
    Custom(Color),
}

impl RockerModel {
    #[must_use]
    pub fn color(self) -> Color {
        match self {
            Self::Orange => Color::rgb(238, 106, 32),
            Self::Teal => Color::rgb(62, 143, 138),
            Self::Custom(c) => c,
        }
    }
    #[must_use]
    pub fn from_name(name: &str, color: Option<Color>) -> Option<RockerModel> {
        match name {
            "orange" => Some(Self::Orange),
            "teal" => Some(Self::Teal),
            "custom" => Some(Self::Custom(color.unwrap_or(Color::rgb(238, 106, 32)))),
            _ => None,
        }
    }
}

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
