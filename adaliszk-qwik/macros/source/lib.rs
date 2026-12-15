//! Bootstrap scaffold, no implementation yet: see `../ROADMAP.md`.
//!
//! This crate will hold the generic `#[shard]` attribute: the
//! framework-neutral Qwik pipeline that rewrites `signal(cx, init)` calls,
//! intercepts the `qwik!` template (parsed by the default rstml frontend),
//! and emits a plain fn plus the compiled module static. A host framework
//! with its own view grammar (Topcoat's `adaliszk-qwik-topcoat-macros`, for
//! instance) implements its own attribute macro the same way, reusing
//! `adaliszk-qwik-optimizer`/`adaliszk-qwik-runtime` unchanged.
