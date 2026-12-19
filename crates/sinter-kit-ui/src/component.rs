//! Modelo de componentes y panel: lo que el DSL declara y el dibujo consume.

use crate::color::Color;
use crate::editors::EditorDoc;
use crate::param::ParamSpec;

/// Modelos de knob pedidos por Pelayo (referencias 2026-12-18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobModel {
    /// Puntero clásico negro con línea blanca.
    ChickenHead,
    /// Cilíndrico moleteado, tapa de aluminio cepillado.
    KnurledAlu,
    /// Falda graduada 0-10 de aluminio.
    Skirted,
    /// Estrella de baquelita grande con línea blanca.
    StarBakelite,
    /// Mini con cap de color intercambiable.
    MiniColor(Color),
    /// Facetado bajo con falda circular.
    FacetedSkirt,
    /// Facetado alto tipo pedal, tapa de aluminio y línea lateral.
    FacetedAluTop,
    /// Cuña puntero ancha tipo amplificador.
    WedgePointer,
    /// Cilíndrico estriado fino, tapa plana con marca.
    FineRibbed,
    /// Falda cónica estriada con tapa grande de aluminio.
    ConicalSkirtAlu,
    /// Cuerpo con dos alas laterales de agarre.
    Winged,
    /// Estrecho y alto, estriado, tapa plateada.
    RibbedSilverTop,
    /// Falda cromada ancha y cuerpo moleteado oscuro.
    ChromeSkirt,
    /// Cilindro liso mate con línea fina.
    SmoothMatte,
    /// Aluminio macizo cepillado con línea grabada.
    SolidAlu,
    /// Aluminio con falda y triángulo índice.
    AluSkirtTriangle,
    /// Metal moleteado total con ranura diametral.
    KnurledMetalSlot,
    /// Facetado blanco hueso.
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
    /// Banco de panel: cuatro faders con serigrafía F1-F4.
    PanelBank,
}

impl FaderModel {
    #[must_use]
    pub fn from_name(name: &str, color: Option<Color>) -> Option<FaderModel> {
        match name {
            "mixer_concave" => Some(Self::MixerConcave),
            "chunky_color" => Some(Self::ChunkyColor(color.unwrap_or(Color::rgb(232, 140, 48)))),
            "panel_bank" => Some(Self::PanelBank),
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
    /// Display LCD retroiluminado; texto en `Component::text`.
    Lcd,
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
            _ => None,
        };
        let rest = match kind {
            ComponentKind::PitchBend => 0.5,
            ComponentKind::Led(_)
            | ComponentKind::LedButton(_)
            | ComponentKind::MembraneButton(_)
            | ComponentKind::LatchingButton(_)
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
    /// Tamaño de celda de layout según el tipo.
    #[must_use]
    pub fn cell_size(&self) -> (f32, f32) {
        match self.kind {
            ComponentKind::Knob(KnobModel::MiniColor(_)) => (74.0, 104.0),
            ComponentKind::Knob(KnobModel::StarBakelite) => (132.0, 150.0),
            ComponentKind::Knob(_) => (112.0, 134.0),
            ComponentKind::Fader(FaderModel::PanelBank) => (210.0, 196.0),
            ComponentKind::Fader(_) => (84.0, 196.0),
            ComponentKind::VuTwin => (300.0, 150.0),
            ComponentKind::Button(_) | ComponentKind::Rocker(_) => (84.0, 104.0),
            ComponentKind::Led(_) => (64.0, 92.0),
            ComponentKind::LedButton(_) | ComponentKind::BatToggle => (84.0, 104.0),
            ComponentKind::MembraneButton(_) => (104.0, 104.0),
            ComponentKind::LatchingButton(_) => (84.0, 104.0),
            ComponentKind::RotarySwitch(_) => (112.0, 134.0),
            ComponentKind::Jack | ComponentKind::BananaJack(_) => (84.0, 104.0),
            ComponentKind::Lcd => (280.0, 104.0),
            ComponentKind::Pad(_) => (104.0, 116.0),
            ComponentKind::StepRow => (560.0, 96.0),
            ComponentKind::XyPad => (196.0, 196.0),
            ComponentKind::HSlider => (280.0, 84.0),
            ComponentKind::LedMeter => (84.0, 196.0),
            ComponentKind::Piano => (560.0, 150.0),
            ComponentKind::PitchBend | ComponentKind::ModWheel => (72.0, 196.0),
            ComponentKind::PianoRoll => (880.0, 320.0),
            ComponentKind::Timeline => (880.0, 280.0),
            ComponentKind::Waveform => (880.0, 240.0),
            ComponentKind::MixerStrip => (205.0, 600.0),
            ComponentKind::Envelope => (430.0, 300.0),
            ComponentKind::EqCurve => (430.0, 300.0),
            ComponentKind::TransportBar => (1040.0, 116.0),
            ComponentKind::PatchBay => (1040.0, 520.0),
        }
    }
    /// Ángulo del indicador de knob: -135°..=+135°.
    #[must_use]
    pub fn knob_angle(&self) -> f32 {
        -135.0 + self.value.clamp(0.0, 1.0) * 270.0
    }
}
