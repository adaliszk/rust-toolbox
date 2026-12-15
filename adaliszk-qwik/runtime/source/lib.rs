//! Bootstrap scaffold, no implementation yet: see `../ROADMAP.md`.
//!
//! This crate will own the vendored Qwik runtime (`@qwik.dev/core` plus
//! `qwikloader.js`, downloaded and cached at build time through the real
//! npm registry, matching the one-call `BuildConfig::new().render()` shape
//! Topcoat's own `topcoat-tailwind` uses for its vendored CLI) and
//! served-module assembly: the per-component chunk builder and the
//! `q-manifest.json` writer. Depends on `adaliszk-qwik-core` (shared
//! vocabulary) and `adaliszk-qwik-optimizer` (the compiled bindings/tasks it
//! assembles into chunks); never on `topcoat` or the facade.
