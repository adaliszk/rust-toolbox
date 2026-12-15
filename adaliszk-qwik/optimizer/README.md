# adaliszk-qwik-optimizer

## What it provides

Rust-to-JS compilation for Qwik components: a generic `TemplateFrontend`
trait so a host grammar (the default rstml-based one, or Topcoat's own
`view!`) can parse a `qwik!` template without this crate depending on that
grammar, plus the swc-backed printer that compiles the supported Rust
expression subset (handler bodies, reactive bindings, tasks) to JS.

Depends only on [`adaliszk-qwik-core`](../core/README.md) for the shared
`Binding`/`Segment`/`Task` vocabulary and `hash11`. Never depends on
`runtime` or the top-level facade crate, that direction is what the facade's
feature-gated re-exports rely on staying acyclic.

See [`../ROADMAP.md`](../ROADMAP.md) for what's planned and
[`../../../.context/qwik-captures.md`](../../../.context/qwik-captures.md)
for the known correctness gap (QRL capture support) to design around first.

## License & Disclosure

Licensed under the MIT License.

Development was done with LLM as a search engine and debugger (meaning it is for learning
only), NO SOURCE LINES where generated or changed without direct human decisions and work.

Contributions are expected to follow the same **No-Automated-LLM Contributions** policy with
strict limitations to retain the quality and understanding!
