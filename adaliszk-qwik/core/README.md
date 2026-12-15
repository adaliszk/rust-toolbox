# adaliszk-qwik-core

## What it provides

The framework-neutral Qwik component vocabulary: `Component`, `Symbol`,
`Signal`, `Instance`, and the `q-manifest.json` builder. Everything else in
the `adaliszk-qwik` family (`optimizer`, `runtime`, `topcoat`, the macros)
depends on this crate; it depends on nothing else here, which is what keeps
the facade crate's feature-gated re-exports from becoming a dependency
cycle.

See [`../ROADMAP.md`](../ROADMAP.md) for what's planned and
[`../../../.context/qwik-captures.md`](../../../.context/qwik-captures.md)
for the known correctness gaps to design around.

## License & Disclosure

Licensed under the MIT License.

Development was done with LLM as a search engine and debugger (meaning it is for learning
only), NO SOURCE LINES where generated or changed without direct human decisions and work.

Contributions are expected to follow the same **No-Automated-LLM Contributions** policy with
strict limitations to retain the quality and understanding!
