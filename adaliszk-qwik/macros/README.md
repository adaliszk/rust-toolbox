# adaliszk-qwik-macros

## What it provides

The generic `#[shard]` attribute macro: the framework-neutral Qwik pipeline
that rewrites `signal(cx, init)` calls into instance-state registration,
intercepts the `qwik!` template (parsed by the default rstml-based
frontend), and emits a plain fn returning the rendered markup plus the
compiled module static.

A host framework with its own view grammar implements its own attribute
macro the same way, see [`../topcoat/macros/README.md`](../topcoat/macros/README.md),
reusing [`adaliszk-qwik-optimizer`](../optimizer/README.md) and
[`adaliszk-qwik-runtime`](../runtime/README.md) unchanged.

See [`../ROADMAP.md`](../ROADMAP.md) for what's planned.

## License & Disclosure

Licensed under the MIT License.

Development was done with LLM as a search engine and debugger (meaning it is for learning
only), NO SOURCE LINES where generated or changed without direct human decisions and work.

Contributions are expected to follow the same **No-Automated-LLM Contributions** policy with
strict limitations to retain the quality and understanding!
