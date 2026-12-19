use core::fmt;

#[derive(Debug)]
pub enum NamError {
    Json(serde_json::Error),
    Io(std::io::Error),
    Unsupported(String),
    Invalid(String),
}

impl fmt::Display for NamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => write!(f, "JSON .nam inválido: {e}"),
            Self::Io(e) => write!(f, "no se pudo leer el modelo: {e}"),
            Self::Unsupported(s) => write!(f, "no soportado: {s}"),
            Self::Invalid(s) => write!(f, "modelo inválido: {s}"),
        }
    }
}
impl std::error::Error for NamError {}
impl From<serde_json::Error> for NamError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<std::io::Error> for NamError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
pub type Result<T> = core::result::Result<T, NamError>;
