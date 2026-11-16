//! The assistant: its setting, the link to Ollama, the vetted model list,
//! downloads, the model runner, a cloud model, Claude, tool servers and the
//! tool lines, proposals, masks, and chat.

pub mod actions;
pub mod assistant;
pub mod catalog;
pub mod chat;
pub mod claude;
pub mod cloud;
mod fetch;
pub(crate) mod machine;
pub(crate) mod marked;
pub mod mask;
pub mod models;
pub mod panel;
pub mod proposal;
pub(crate) mod runner;
pub(crate) mod stream;
pub mod tool_server;
pub mod tool_uses;
pub mod types;
