# adaliszk-qwik-topcoat-macros

## What it provides

The `#[qwik]` attribute: Topcoat's own view grammar
(`topcoat-core-grammar`/`topcoat-view-grammar`, the same crates Topcoat's
own `view!` macro parses with) reused as the `qwik!` template's frontend,
expanding into a Topcoat `#[component]` plus the compiled module static.

Extraction and transpilation reuse [`adaliszk-qwik-optimizer`](../../optimizer/README.md)
unchanged; chunk assembly reuses [`adaliszk-qwik-runtime`](../../runtime/README.md)
unchanged. This mirrors [`../../macros/README.md`](../../macros/README.md)'s
generic `#[shard]`, just with Topcoat's grammar as the frontend instead of
rstml.

See [`../../ROADMAP.md`](../../ROADMAP.md) for what's planned.

## License & Disclosure

Licensed under the MIT License.

Development was done with LLM as a search engine and debugger (meaning it is for learning
only), NO SOURCE LINES where generated or changed without direct human decisions and work.

Contributions are expected to follow the same **No-Automated-LLM Contributions** policy with
strict limitations to retain the quality and understanding!
