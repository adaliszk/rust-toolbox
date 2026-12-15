# adaliszk-qwik-runtime

## What it provides

The vendored Qwik runtime (`@qwik.dev/core` plus `qwikloader.js`, downloaded
and cached at build time through the real npm registry) and served-module
assembly: the per-component chunk builder and the `q-manifest.json` writer.

Named after what it vendors rather than a generic "bundler", matching the
convention `.upstream/topcoat`'s own `topcoat-tailwind` uses for its vendored
CLI: a one-call `BuildConfig::new().render()` shape keeps the consuming
`build.rs` trivial, backed by a shared build-cache helper
(`topcoat_core::cache::cache_dir`). Worth copying that ergonomic here even
though we don't have an equivalent shared cache helper yet, we only vendor
one thing today.

Depends on [`adaliszk-qwik-core`](../core/README.md) for the shared
vocabulary and [`adaliszk-qwik-optimizer`](../optimizer/README.md) for the
compiled bindings and tasks it assembles into chunks. Never depends on
`topcoat` or the top-level facade crate.

See [`../ROADMAP.md`](../ROADMAP.md) for what's planned, in particular the
entry-strategy/bundle-graph grouping and preloader gaps described in
[`../../../.context/qwik-captures.md`](../../../.context/qwik-captures.md).

## License & Disclosure

Licensed under the MIT License.

Development was done with LLM as a search engine and debugger (meaning it is for learning
only), NO SOURCE LINES where generated or changed without direct human decisions and work.

Contributions are expected to follow the same **No-Automated-LLM Contributions** policy with
strict limitations to retain the quality and understanding!
