//! Servidor MCP genérico sobre [`SinterApp`] y [`McpProvider`] para `AppBuilder`.

use crate::protocol::{JsonRpcRequest, JsonRpcResponse, ToolDef, ToolResult, MCP_PROTOCOL_VERSION};
use crate::tools::{builtin_defs, call_builtin, ToolHandler};
use serde_json::{json, Value};
use sinter_kit_app::{AppError, BuildContext, Provider, SinterApp};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};

struct CustomTool {
    def: ToolDef,
    handler: ToolHandler,
}

/// Servidor MCP sin dependencias de red: procesa peticiones JSON-RPC en
/// memoria o sobre cualquier par `BufRead` / `Write` (p. ej. `stdin`/`stdout`).
pub struct McpServer {
    server_name: String,
    server_version: String,
    custom_tools: BTreeMap<String, CustomTool>,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new("sinter-kit-mcp", env!("CARGO_PKG_VERSION"))
    }
}

impl McpServer {
    #[must_use]
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            server_name: name.into(),
            server_version: version.into(),
            custom_tools: BTreeMap::new(),
        }
    }

    /// Registra una herramienta MCP específica del producto.
    pub fn register_tool<F>(
        &mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        input_schema: Value,
        handler: F,
    ) where
        F: Fn(&mut SinterApp, &Value) -> ToolResult + Send + Sync + 'static,
    {
        let name = name.into();
        let def = ToolDef {
            name: name.clone(),
            description: description.into(),
            input_schema,
        };
        self.custom_tools.insert(
            name,
            CustomTool {
                def,
                handler: Box::new(handler),
            },
        );
    }

    /// Lista todas las herramientas disponibles (base + personalizadas).
    #[must_use]
    pub fn tool_defs(&self) -> Vec<ToolDef> {
        let mut defs = builtin_defs();
        defs.extend(self.custom_tools.values().map(|t| t.def.clone()));
        defs
    }

    /// Procesa una petición JSON-RPC 2.0 y devuelve respuesta si tenía `id`
    /// (las notificaciones sin `id` devuelven `None`).
    pub fn handle_request(
        &self,
        app: &mut SinterApp,
        req: &JsonRpcRequest,
    ) -> Option<JsonRpcResponse> {
        let id = req.id.clone()?;
        let resp = match req.method.as_str() {
            "initialize" => JsonRpcResponse::ok(
                id,
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": self.server_name,
                        "version": self.server_version
                    }
                }),
            ),
            "ping" => JsonRpcResponse::ok(id, json!({})),
            "tools/list" => JsonRpcResponse::ok(id, json!({ "tools": self.tool_defs() })),
            "tools/call" => self.handle_tool_call(app, id, &req.params),
            other => JsonRpcResponse::err(id, -32601, format!("método no soportado: {other}")),
        };
        Some(resp)
    }

    /// Procesa una línea JSON-RPC cruda y devuelve la respuesta serializada.
    pub fn handle_line(&self, app: &mut SinterApp, line: &str) -> Option<String> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }
        let resp = match serde_json::from_str::<JsonRpcRequest>(trimmed) {
            Ok(req) => self.handle_request(app, &req)?,
            Err(e) => JsonRpcResponse::err(Value::Null, -32700, format!("JSON inválido: {e}")),
        };
        serde_json::to_string(&resp).ok()
    }

    /// Bucle stdio línea a línea (NDJSON) estándar de MCP.
    pub fn serve_stdio<R: BufRead, W: Write>(
        &self,
        app: &mut SinterApp,
        reader: R,
        mut writer: W,
    ) -> std::io::Result<()> {
        for line in reader.lines() {
            let line = line?;
            if let Some(reply) = self.handle_line(app, &line) {
                writeln!(writer, "{reply}")?;
                writer.flush()?;
            }
        }
        Ok(())
    }

    fn handle_tool_call(&self, app: &mut SinterApp, id: Value, params: &Value) -> JsonRpcResponse {
        let Some(name) = params.get("name").and_then(Value::as_str) else {
            return JsonRpcResponse::err(id, -32602, "falta params.name");
        };
        let args = params.get("arguments").unwrap_or(&Value::Null);
        let result = if let Some(custom) = self.custom_tools.get(name) {
            (custom.handler)(app, args)
        } else if let Some(builtin) = call_builtin(app, name, args) {
            builtin
        } else {
            return JsonRpcResponse::err(id, -32602, format!("herramienta desconocida: {name}"));
        };
        JsonRpcResponse::ok(id, serde_json::to_value(result).unwrap_or(Value::Null))
    }
}

/// Service Provider para declarar soporte MCP en `AppBuilder`.
#[derive(Debug, Clone, Default)]
pub struct McpProvider;

impl Provider for McpProvider {
    fn name(&self) -> &'static str {
        "mcp"
    }

    fn register(&self, ctx: &mut BuildContext) -> Result<(), AppError> {
        ctx.enable_capability(self.name());
        Ok(())
    }
}
