//! Bootstrap scaffold, no implementation yet: see `../ROADMAP.md`.
//!
//! This crate will hold the generic `TemplateFrontend` trait (so a host
//! grammar, Topcoat's own `view!` among them, can parse a `qwik!` template
//! without this crate knowing about it) plus the swc-backed printer that
//! compiles the supported Rust expression subset to JS. Depends only on
//! `adaliszk-qwik-core` for the shared vocabulary (`Binding`, `Segment`,
//! `Task`, `hash11`), never on `runtime` or the facade.
