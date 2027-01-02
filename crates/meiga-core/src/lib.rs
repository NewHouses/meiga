//! Platform-independent core of meiga.
//!
//! This crate holds the logic that does not depend on Windows: the window and
//! tab model, the terminal facade, input encoding, the explorer of folders,
//! search, configuration and the saved session.
//! It must stay free of `unsafe` code and of platform APIs, so that it is easy
//! to test and fast to compile.

#![forbid(unsafe_code)]

pub mod color;
pub mod config;
pub mod damage;
pub mod environment;
pub mod explorer;
pub mod geometry;
pub mod grapheme;
pub mod input;
pub mod language;
pub mod link;
pub mod model;
pub mod mouse;
pub mod pacing;
pub mod paste;
pub mod profile;
pub mod prompt;
pub mod saved;
pub mod search;
pub mod settings;
pub mod shell;
pub mod shortcut;
pub mod sort;
pub mod term;
pub mod text;
pub mod theme;
pub mod ui;
pub mod wsl;
