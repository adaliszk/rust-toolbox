# adaliszk-qwik-topcoat

## What it provides

Topcoat wiring for the Qwik client: serves the modules
[`adaliszk-qwik-runtime`](../runtime/README.md) assembles, the manifest it
builds, the container component, and the server-side signal state the
`#[qwik]` macro ([`macros/`](macros/README.md)) renders through, all wired
into Topcoat's own routes and rendering.

This is the only crate in the `adaliszk-qwik` family meant to depend on the
real `topcoat` crate. `core`, `optimizer`, and `runtime` deliberately know
nothing about Topcoat, see [`../../../.context/topcoat-ssg.md`](../../../.context/topcoat-ssg.md)
for why that boundary matters (SSG and any future serving target can be
added without touching them). The facade crate's `topcoat` feature re-exports
this crate; this crate never depends back on the facade.

See [`../ROADMAP.md`](../ROADMAP.md) for what's planned.

## License & Disclosure

Licensed under the MIT License.

Development was done with LLM as a search engine and debugger (meaning it is for learning
only), NO SOURCE LINES where generated or changed without direct human decisions and work.

Contributions are expected to follow the same **No-Automated-LLM Contributions** policy with
strict limitations to retain the quality and understanding!
