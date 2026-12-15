# Roadmap

Status: bootstrap scaffold only. Every sub-package compiles as an empty
crate; no real logic has been written yet. Nothing here was ever committed
to the previous attempt, so this roadmap reflects the plan, not a snapshot
of deleted work.

## Architecture

```
adaliszk-qwik/            facade: always core, optimizer/runtime/topcoat behind features
├── core/                 Component/Signal/Instance/Symbol/manifest, depends on nothing
├── optimizer/            TemplateFrontend trait + swc-backed Rust-to-JS printer
├── runtime/              vendors @qwik.dev/core, assembles modules, writes the manifest
├── macros/               #[shard]: generic pipeline, rstml frontend by default
├── topcoat/              Topcoat routes/rendering wiring, only crate allowed to depend on topcoat
│   └── macros/           #[qwik]: Topcoat's own grammar as the qwik! frontend
└── demo/                 minimal app exercising the Topcoat integration
```

Dependencies point strictly downward: `core` <- `optimizer` <- `runtime` <-
`topcoat`. Nothing depends back on the facade; that's what lets it
feature-gate and re-export all four without a cycle.

`router` is a reserved name for a future custom router that does the same
job as `topcoat`, not wrapping it, a from-scratch alternative. Not started.

## Known gaps to design around once implementation starts

From `.context/qwik-captures.md`, ranked by practical impact:

- **QRL capture support.** Upstream assumes handlers close over local scope
  by default; the previous design assumed the opposite (no captures at all).
  Any real component whose handler reads anything besides a declared signal
  needs this.
- **Entry-strategy / bundle-graph grouping.** `runtime`'s manifest should not
  be one flat registry; upstream groups render segments from event-handler
  segments per root, and ships a bundle graph a preloader can walk.
- **Preloader / prefetch.** No equivalent planned yet; depends on the
  bundle-graph gap above being fixed first.

## Considered alternatives

### `optimizer` backend: own printer/extractor vs. upstream `qwik-core`

T3/T4's `compile_expr`/`extract_handler` can be backed two ways, an implementation choice inside
`optimizer`, not an architecture change:

- (a) the planned syn-based printer/extractor: parse Rust expressions directly, print JS by hand.
- (b) a text round-trip through upstream's own Rust optimizer crate (`qwik-core`, at
  [`.upstream/qwik/packages/optimizer/core`](../../.upstream/qwik/packages/optimizer/core),
  pinned at `ac0b865228ed97094c4f53a8bee9f3ac37b8677b`): print the parsed Rust shape back out as
  a synthetic JSX-shaped source string, call its one public fn
  [`transform_modules`](../../.upstream/qwik/packages/optimizer/core/src/lib.rs#L77)
  (`TransformModuleInput { path, dev_path, code: String }` in, `TransformOutput` out), then map
  its segments/captures onto this crate's own `Segment`/`Binding`/`Task`.

(b) is not an AST handoff: `qwik-core`'s `transform`/`parse` modules (home of `QwikTransform` and
all swc AST types) are private, text in/text out is the only public contract. (b) also requires
`#![feature(box_patterns)]` (nightly, forces the whole workspace's toolchain even though crates
like `core` need nothing unstable in their own source), isn't published on crates.io under any
current version (the only release there is an abandoned, unrelated 0.1.0 from Nov 2021, predating
the v2 rewrite), and upstream's own `AGENTS.md` package table calls it "kept for parity
comparison", the TS optimizer is upstream's primary path now.

Either way, `optimizer`'s public surface stays exactly `Segment`/`Binding`/`Task`; which engine
sits behind it must never leak to `macros`/`runtime`/`topcoat`/the facade.

Same seam would eventually host real `.tsx`-file input (parsing actual `.tsx` source, not Rust
macros through `qwik!`/`#[shard]`) as a third, parallel path. `TemplateFrontend` is grammar-agnostic
over frontends that produce Rust-expression-shaped markup (rstml, Topcoat's grammar), not over
source languages, and `.tsx` files never pass through `rustc`, so that path needs its own
out-of-band driver (`build.rs` or the future `qwik` CLI) feeding `runtime`'s module/manifest
assembly directly, sharing `core`'s vocabulary and `runtime` but none of the extraction code.
Not started, no task claims it yet.

## Also planned, tracked separately

- A standalone Deno-replacement TS/npm tool (`deno_graph`-based module
  resolution, swc TS->JS compile, npm publish), independent of this crate
  family except for sharing swc. Not nested under `adaliszk-qwik`.
- The `qwik` Runtime CLI (compilation, LSP, a Lume-style dev/build/SSG loop):
  placeholder binary only (`source/bin/qwik.rs`), no real implementation.
