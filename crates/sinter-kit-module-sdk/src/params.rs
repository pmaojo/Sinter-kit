#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamKind {
    Range {
        min: f32,
        max: f32,
        default: f32,
    },
    Bool {
        default: bool,
    },
    Enum {
        variants: &'static [&'static str],
        default: u16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamDescriptor {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: ParamKind,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamValue {
    Float(f32),
    Bool(bool),
    Index(u16),
}
