//! Patchbay en YAML: módulos, puertos y cables declarados compilan al
//! mismo documento que el DSL Rust, con la misma validación del modelo
//! (dirección, señal, duplicados, entrada ocupada y ciclo de audio).

use crate::editors::EditorDoc;
use crate::patchbay::PatchBayDoc;
use serde::Deserialize;

/// Campo `patchbay:` de un componente YAML. Los tipos del modelo ya son
/// serializables: el YAML declara tal cual `modules`/`ports`/`cables`.
#[derive(Debug, Default, Deserialize)]
pub struct PatchBayFields {
    #[serde(flatten)]
    pub doc: PatchBayDoc,
}

/// Construye el documento validado; error legible si la declaración no
/// enchufa (puerto desconocido, señal incompatible, ciclo…).
pub fn build_patchbay(fields: Option<&PatchBayFields>) -> Result<EditorDoc, String> {
    let doc = fields.map(|f| f.doc.clone()).unwrap_or_default();
    doc.validate()
        .map_err(|e| format!("patchbay no válido: {e}"))?;
    Ok(EditorDoc::PatchBay(doc))
}
