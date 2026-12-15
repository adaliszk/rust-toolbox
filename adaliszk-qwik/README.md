# adaliszk-qwik

Framework-neutral Qwik integration for Rust: server-authored components
compiled to resumable JS plus a manifest. A thin facade crate over the
sub-packages below, each nested here rather than laid out as flat sibling
crates.

## Sub-packages

| Name | Purpose |
|:-----|:--------|
| [`core`](core/README.md) | Component/Signal/Instance/Symbol vocabulary, manifest. Depends on nothing. |
| [`optimizer`](optimizer/README.md) | Template frontend trait plus the swc-backed Rust-to-JS printer. |
| [`runtime`](runtime/README.md) | Vendors `@qwik.dev/core`, assembles served modules, writes `q-manifest.json`. |
| [`macros`](macros/README.md) | The generic `#[shard]` attribute and the `qwik!` template. |
| [`topcoat`](topcoat/README.md) | Topcoat routes/rendering wiring; the only crate here allowed to depend on `topcoat`. |
| [`topcoat/macros`](topcoat/macros/README.md) | The `#[qwik]` attribute: Topcoat's own grammar as the `qwik!` frontend. |
| [`demo`](demo/README.md) | Minimal app exercising the Topcoat integration, run via the `qwik` CLI. |
| `router` | Reserved name for a future custom router, same job as `topcoat`, not yet started. |

Dependencies only point downward (`core` ← `optimizer` ← `runtime` ← `topcoat`),
never back up to this facade crate, that's what lets the facade depend on and
re-export all of them behind feature flags without a dependency cycle. See
each sub-package's own README for why it's separate.

## License & Disclosure

Licensed under the MIT License.

Development was done with LLM as a search engine and debugger (meaning it is for learning
only), NO SOURCE LINES where generated or changed without direct human decisions and work.

Contributions are expected to follow the same **No-Automated-LLM Contributions** policy with
strict limitations to retain the quality and understanding!
