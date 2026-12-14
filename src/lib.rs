//! rbump — 企业级版本管理工具（独立 Rust 实现）
//!
//! 企业级版本管理工具：版本递增、Git 集成、CHANGELOG 生成、Node/Rust 双生态发布。
//! 配置仅支持 TOML / YAML，不依赖 Node.js 与 npm 生态。

pub mod cli;
pub mod config;
pub mod core;
pub mod i18n;
pub mod types;
pub mod utils;
