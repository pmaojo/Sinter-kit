//! Herramientas MCP estándar conectadas a [`SinterApp`].

use crate::protocol::{ToolDef, ToolResult};
use serde_json::{json, Value};
use sinter_kit_app::{AppCommand, ParamOrigin, SinterApp};

/// Firma de un manejador de herramienta personalizada registrada por la app.
pub type ToolHandler = Box<dyn Fn(&mut SinterApp, &Value) -> ToolResult + Send + Sync>;

/// Catálogo de definiciones de las herramientas base del framework.
#[must_use]
pub fn builtin_defs() -> Vec<ToolDef> {
    vec![
        def(
            "app.info",
            "Devuelve nombre, capacidades y estado de transporte.",
            json!({"type": "object", "properties": {}}),
        ),
        def(
            "app.catalog",
            "Devuelve el catálogo JSON de dispositivos y parámetros.",
            json!({"type": "object", "properties": {}}),
        ),
        def(
            "param.list",
            "Lista todos los parámetros y su valor actual (0..=1).",
            json!({"type": "object", "properties": {}}),
        ),
        def(
            "param.get",
            "Lee el valor de un parámetro por id.",
            json!({
                "type": "object",
                "properties": { "id": { "type": "string" } },
                "required": ["id"]
            }),
        ),
        def(
            "param.set",
            "Ajusta un parámetro (0..=1) respetando gestos activos.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "value": { "type": "number" }
                },
                "required": ["id", "value"]
            }),
        ),
        def(
            "transport.play",
            "Inicia la reproducción del transporte.",
            json!({"type": "object", "properties": {}}),
        ),
        def(
            "transport.stop",
            "Detiene el transporte.",
            json!({"type": "object", "properties": {}}),
        ),
        def(
            "transport.set_bpm",
            "Cambia el tempo del proyecto (BPM) con soporte de undo.",
            json!({
                "type": "object",
                "properties": { "bpm": { "type": "number" } },
                "required": ["bpm"]
            }),
        ),
        def(
            "project.undo",
            "Deshace el último comando en el historial.",
            json!({"type": "object", "properties": {}}),
        ),
        def(
            "project.redo",
            "Rehace el último comando deshecho.",
            json!({"type": "object", "properties": {}}),
        ),
    ]
}

fn def(name: &str, description: &str, input_schema: Value) -> ToolDef {
    ToolDef {
        name: name.into(),
        description: description.into(),
        input_schema,
    }
}

/// Ejecuta una herramienta base si `name` coincide; devuelve `None` si no es base.
pub fn call_builtin(app: &mut SinterApp, name: &str, args: &Value) -> Option<ToolResult> {
    let res = match name {
        "app.info" => ToolResult::json_value(&json!({
            "name": app.name(),
            "capabilities": app.capabilities(),
            "bpm": app.transport().tempo.bpm(),
            "transport_state": format!("{:?}", app.transport().state()),
            "tracks": app.project().tracks.len(),
        })),
        "app.catalog" => ToolResult::text(app.catalog_json()),
        "param.list" => {
            let list: Vec<Value> = app
                .params()
                .iter()
                .map(|p| json!({ "id": p.id, "value": p.value, "default": p.default }))
                .collect();
            ToolResult::json_value(&Value::Array(list))
        }
        "param.get" => match args.get("id").and_then(Value::as_str) {
            Some(id) => match app.params().get(id) {
                Some(v) => ToolResult::json_value(&json!({ "id": id, "value": v })),
                None => ToolResult::error(format!("parámetro desconocido: {id}")),
            },
            None => ToolResult::error("falta argumento 'id'"),
        },
        "param.set" => {
            let Some(id) = args.get("id").and_then(Value::as_str) else {
                return Some(ToolResult::error("falta argumento 'id'"));
            };
            let Some(value) = args.get("value").and_then(Value::as_f64) else {
                return Some(ToolResult::error("falta argumento numérico 'value'"));
            };
            match app.dispatch(AppCommand::SetParam {
                id: id.into(),
                value: value as f32,
                origin: ParamOrigin::Api,
            }) {
                Ok(()) => ToolResult::json_value(&json!({
                    "id": id,
                    "value": app.params().get(id).unwrap_or(value as f32)
                })),
                Err(e) => ToolResult::error(e.to_string()),
            }
        }
        "transport.play" => dispatch_ok(app, AppCommand::Play, "playing"),
        "transport.stop" => dispatch_ok(app, AppCommand::Stop, "stopped"),
        "transport.set_bpm" => match args.get("bpm").and_then(Value::as_f64) {
            Some(bpm) => match app.dispatch(AppCommand::SetTempo(bpm)) {
                Ok(()) => ToolResult::json_value(&json!({ "bpm": app.transport().tempo.bpm() })),
                Err(e) => ToolResult::error(e.to_string()),
            },
            None => ToolResult::error("falta argumento numérico 'bpm'"),
        },
        "project.undo" => dispatch_ok(app, AppCommand::Undo, "undone"),
        "project.redo" => dispatch_ok(app, AppCommand::Redo, "redone"),
        _ => return None,
    };
    Some(res)
}

fn dispatch_ok(app: &mut SinterApp, cmd: AppCommand, status: &str) -> ToolResult {
    match app.dispatch(cmd) {
        Ok(()) => ToolResult::json_value(&json!({ "status": status })),
        Err(e) => ToolResult::error(e.to_string()),
    }
}
