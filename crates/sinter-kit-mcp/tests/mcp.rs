//! Pruebas de integración para `sinter-kit-mcp` sobre `SinterApp`.

use serde_json::{json, Value};
use sinter_kit_app::{
    AppBuilder, AudioEngineProvider, SinterApp, TransportProvider, UiBindingProvider,
};
use sinter_kit_mcp::{McpProvider, McpServer, ToolResult, MCP_PROTOCOL_VERSION};
use std::io::Cursor;

const PANEL: &str = "\
schema: 1
title: MCP Test
theme: classic
rows:
  - - id: k_cut
      kind: knob
      model: chicken_head
      label: CUTOFF
      bind: synth.cutoff
      value: 0.5
";

fn make_app() -> SinterApp {
    AppBuilder::new("McpDaw")
        .with(AudioEngineProvider::new())
        .with(TransportProvider::default().bpm(120.0))
        .with(UiBindingProvider::from_yaml(PANEL, None))
        .with(McpProvider)
        .build()
        .unwrap()
}

#[test]
fn mcp_initialize_lists_tools_and_controls_app_via_stdio() {
    let mut app = make_app();
    assert!(app.has_capability("mcp"));

    let mut server = McpServer::default();
    server.register_tool(
        "custom.echo",
        "Eco de prueba",
        json!({"type": "object"}),
        |_app, args| ToolResult::json_value(args),
    );

    let input = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}).to_string(),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}).to_string(),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"param.set","arguments":{"id":"synth.cutoff","value":0.85}}}).to_string(),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"transport.play","arguments":{}}}).to_string(),
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"transport.set_bpm","arguments":{"bpm":132.0}}}).to_string(),
        json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"project.undo","arguments":{}}}).to_string(),
        json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"custom.echo","arguments":{"ok":true}}}).to_string(),
    ]
    .join("\n");

    let mut out = Vec::new();
    server
        .serve_stdio(&mut app, Cursor::new(input.as_bytes()), &mut out)
        .unwrap();

    let lines: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 7);

    // 1. initialize
    assert_eq!(lines[0]["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);
    // 2. tools/list incluye herramientas base y custom.echo
    let tools = lines[1]["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().any(|t| t["name"] == "param.set"));
    assert!(tools.iter().any(|t| t["name"] == "custom.echo"));
    // 3. param.set aplicó 0.85
    assert!((app.params().get("synth.cutoff").unwrap() - 0.85).abs() < 1e-4);
    // 4. transport.play
    assert_eq!(format!("{:?}", app.transport().state()), "Playing");
    // 5+6. set_bpm(132) + undo vuelve a 120.0
    assert!((app.transport().tempo.bpm() - 120.0).abs() < 1e-4);
    // 7. custom.echo respondió sin error
    assert_eq!(lines[6]["result"]["isError"], false);
}
