//! Prueba extremo a extremo del meta-crate fachada `sinter-kit` con `--features full`:
//! ensambla un mini-DAW con `AppBuilder`, `PluginHostProvider`, `McpProvider`,
//! `StaticArena` y `SceneSequencer` desde una sola importación `sinter_kit::prelude::*`.

#![cfg(feature = "full")]

use sinter_kit::prelude::*;

#[test]
fn facade_prelude_assembles_daw_with_plugins_mcp_and_embedded_primitives() {
    let mut app = AppBuilder::new("FacadeDaw")
        .with(AudioEngineProvider::new())
        .with(TransportProvider::default().bpm(125.0))
        .with(MidiProvider::default().with_learn())
        .with(PersistenceProvider::versioned(1))
        .with(PluginHostProvider::new().sandbox(true))
        .with(McpProvider)
        .build()
        .unwrap();

    assert!(app.has_capability("audio-engine"));
    assert!(app.has_capability("plugin-host"));
    assert!(app.has_capability("mcp"));

    let server = McpServer::default();
    let reply = server
        .handle_line(
            &mut app,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"transport.play","arguments":{}}}"#,
        )
        .unwrap();
    assert!(reply.contains("playing"));

    let arena: StaticArena<32> = StaticArena::new();
    let slot = arena.place(7u32).unwrap();
    assert_eq!(*slot, 7);

    let seq = SceneSequencer::new(125);
    assert_eq!(seq.bpm, 125);
}
