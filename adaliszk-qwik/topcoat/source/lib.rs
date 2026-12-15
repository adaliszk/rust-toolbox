//! Bootstrap scaffold, no implementation yet: see `../ROADMAP.md`.
//!
//! This crate will serve the modules `adaliszk-qwik-runtime` assembles, the
//! manifest it builds, the container component, and the server-side signal
//! state the `#[qwik]` macro (`adaliszk-qwik-topcoat-macros`) renders
//! through, all wired into Topcoat's own routes and rendering. It is the
//! only crate in this family allowed to depend on the real `topcoat` crate;
//! `adaliszk-qwik-core`/`-optimizer`/`-runtime` deliberately know nothing
//! about it, so a different serving target can be added later without
//! touching them.
