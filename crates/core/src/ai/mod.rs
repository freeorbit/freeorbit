//! The assistant: its setting, the link to Ollama, the vetted model list,
//! downloads, the model runner, and chat.

pub mod assistant;
pub mod chat;
mod fetch;
pub mod models;
pub mod panel;
pub(crate) mod runner;
pub mod tools;
