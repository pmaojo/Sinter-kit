//! Modelos visuales de knob, fader y rocker (nombres DSL/YAML).

use crate::color::Color;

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
