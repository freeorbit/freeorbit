//! The assistant: its setting, the link to Ollama, the vetted model list,
//! downloads, the model runner, and chat.

pub mod assistant;
pub mod chat;
mod fetch;
pub mod models;
pub mod panel;
pub mod proposal;
pub(crate) mod runner;
pub mod tool_server;
pub mod tools;
