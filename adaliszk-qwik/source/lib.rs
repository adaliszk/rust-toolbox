//! Bootstrap scaffold, no implementation yet: see `ROADMAP.md`.
//!
//! The thin facade over the `adaliszk-qwik-*` family: always carries the
//! framework-neutral component vocabulary from `core`, and re-exports
//! `optimizer`/`runtime`/`topcoat` behind matching feature flags so a
//! consumer depends on one crate name. Nothing in `core`, `optimizer`,
//! `runtime`, or `topcoat` depends back on this crate, that direction is
//! what keeps the feature-gated re-exports from becoming a dependency
//! cycle; see `core/README.md`.

pub use adaliszk_qwik_core::*;
pub use adaliszk_qwik_optimizer as optimizer;
pub use adaliszk_qwik_runtime as runtime;

#[cfg(feature = "topcoat")]
pub use adaliszk_qwik_topcoat as topcoat;
