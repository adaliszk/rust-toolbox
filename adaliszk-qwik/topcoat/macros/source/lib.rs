//! Bootstrap scaffold, no implementation yet: see `../../ROADMAP.md`.
//!
//! This crate will hold the `#[adaliszk_qwik_topcoat::qwik]` attribute:
//! Topcoat's own view grammar (`topcoat-core-grammar`/`topcoat-view-grammar`,
//! the same crates Topcoat's `view!` macro parses with) reused as the
//! `qwik!` template's frontend, expanding into a Topcoat `#[component]`
//! plus the compiled module static. Extraction and transpilation live in
//! `adaliszk-qwik-optimizer`; chunk assembly lives in
//! `adaliszk-qwik-runtime`.
