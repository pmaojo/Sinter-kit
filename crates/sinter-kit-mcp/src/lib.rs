//! Servidor MCP genérico (Model Context Protocol) sobre [`sinter_kit_app::SinterApp`].

#![forbid(unsafe_code)]

pub mod protocol;
pub mod server;
pub mod tools;

pub use protocol::{
    JsonRpcError, JsonRpcRequest, JsonRpcResponse, ToolDef, ToolResult, MCP_PROTOCOL_VERSION,
};
pub use server::{McpProvider, McpServer};
pub use tools::{builtin_defs, ToolHandler};
