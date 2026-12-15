# TODO

Refs: [`.context/qwik-*.md`](../../.context) (citations) > [`.upstream/qwik`](../../.upstream/qwik)
(truth) > [`temp/adaliszk-qwik`](../../temp/adaliszk-qwik) (old draft, shape only, has bugs
listed below).

## Tasks

Pulled top-down from the dx example in T1 outward: a task exists because getting that example
closer to compiling or running actually demanded it, not because of the dependency graph (`core`
<- `optimizer` <- `runtime` <- `topcoat`). Expect this order to reshuffle once a later task
reveals an earlier assumption was wrong. Each task: what/why + refs, steps, a dx example, and
which [Features](#features) concern(s) it covers.

## T1 - `macros`: pin the target dx

Before anything underneath exists, write the shape we're building toward as a filler macro: it
accepts the syntax, expands to a no-op. Everything downstream only gets pulled into its own task
once making this example compile or run actually needs it.

- [ ] filler `#[shard]` attribute: accepts the fn, no-op expansion
- [ ] filler `qwik! {}`: accepts the markup, no-op expansion
- [ ] filler `signal(cx, init)`: returns a stub value, no real state yet

```rust
#[shard]
fn counter(cx: Scope) -> impl View {
    let count = signal(cx, 0);
    qwik! { <button onClick$={move || count.set(count.get() + 1)}>{count.get()}</button> }
}
```

Touches: [Macro frontend intercept](#macro-frontend-intercept).

## T2 - `optimizer`: parse your first template

The optimizer needs a grammar-agnostic way to walk markup before it can extract anything.
`TemplateFrontend` is the seam that lets Topcoat plug in its own grammar later without touching
extraction logic. Qwik itself has no equivalent, it parses JSX straight with swc, see
[`parse.rs`](../../.upstream/qwik/packages/optimizer/core/src/parse.rs) for that side. Refs:
[`.context/qwik-parsing.md`](../../.context/qwik-parsing.md) for the AST shape we're after; old
draft's `temp/adaliszk-qwik/source/optimizer/client/rstml.rs` for a reference shape (bug-prone,
read don't copy).

- [ ] `TemplateFrontend` trait
- [ ] `TemplateAst`: Element/Text/Expr/ForLoop/If
- [ ] rstml-backed impl
- [ ] test: parse `<div>hi</div>` into the expected AST

```rust
let ast = RstmlFrontend.parse(quote! { <div>"hi"</div> })?;
assert!(matches!(ast, TemplateAst::Element { .. }));
```

Touches: [Grammar-agnostic markup](#grammar-agnostic-markup).

## T3 - `optimizer`: emit your first real JS

Once there's an AST, turn Rust expressions embedded in it into real JS text. This is the printer
the rest of the pipeline leans on for every handler/binding/task body, and for the occasional sync
handler that gets inlined instead of hoisted.

Refs: Qwik's own closest equivalent is [`render_expr`](../../.upstream/qwik/packages/optimizer/core/src/inlined_fn.rs#L188-L217),
a single swc `Expr` printed to a minified JS string with the same `swc_ecma_codegen` plumbing
we'd use. No isolated test either, it's exercised indirectly through the inlining it powers. Old
draft's `temp/adaliszk-qwik/source/optimizer/ecma.rs` as a floor, not a ceiling.

Alternative backend considered instead of writing this by hand: a text round-trip through
upstream's `qwik-core` crate. See [`../ROADMAP.md`](../ROADMAP.md#optimizer-backend-own-printerextractor-vs-upstream-qwik-core)
for why it's not a free wrapper (nightly-only, text in/text out, not on crates.io).

- [ ] `compile_expr` using swc's printer
- [ ] test: compile `count.get()` -> prints the expected JS string

```rust
let js = compile_expr(&parse_quote!(count.get()));
assert_eq!(js, "count.get()");
```

Touches: [Sync inline expr printing](#sync-inline-expr-printing).

## T4 - `optimizer`: handler extraction, captures included

Every `onClick$`-equivalent closure needs its free variables found before it can be hoisted into
its own chunk. This is the old draft's #1 bug (it assumed zero captures), fix it before writing
the happy path, not after.

Refs: [`transform.rs:5687-5700`](../../.upstream/qwik/packages/optimizer/core/src/transform.rs#L5687-L5700)
(`compute_scoped_idents`, the actual free-vs-declared-idents diff), built on the visitor at
[`collector.rs:403`](../../.upstream/qwik/packages/optimizer/core/src/collector.rs#L403)
(`IdentCollector`), written back out at [`code_move.rs:1404-1436`](../../.upstream/qwik/packages/optimizer/core/src/code_move.rs#L1404-L1436)
(`read_captures`). Test: [`test.rs:892-923`](../../.upstream/qwik/packages/optimizer/core/src/test.rs#L892-L923)
(`example_multi_capture`, an outer `arg0` captured by an inner handler).

Same alternative-backend note as T3 applies here: upstream's `qwik-core` already does this
capture analysis over swc's own AST, see [`../ROADMAP.md`](../ROADMAP.md#optimizer-backend-own-printerextractor-vs-upstream-qwik-core).

- [ ] `extract_handler`: walk closure w/ `syn::visit::Visit`, free idents not bound by `let`/params = `scoped_idents`
- [ ] test: a handler reading an outer var captures it by name

```rust
let handler = extract_handler(&parse_quote!(|| count.set(count.get() + 1)));
assert_eq!(handler.captures, ["count"]);
```

Touches: [Handler capture extraction](#handler-capture-extraction).

## T5 - `optimizer`: tasks, bindings, and the `core`/`optimizer` boundary

Tasks (`task$`) and reactive bindings (`{expr}`) extract the same way as handlers, but also need
their signal reads recorded so the runtime knows what to re-run on change. `Segment`/`Binding`/`Task`
also get their first real fields here, so this is where the `core`-vs-`optimizer` placement call
actually has something to decide between, not before.

Refs: [`dependency_analysis.rs:29-40`](../../.upstream/qwik/packages/optimizer/core/src/dependency_analysis.rs#L29-L40)
(`analyze_root_dependencies`, the closest Rust-side analog for tracking what a binding depends
on). `extract_server` has no clean Rust-optimizer equivalent, `server$` is handled at runtime in
TS, not by this transform, see [`.context/qwik-parsing.md`](../../.context/qwik-parsing.md)
reactive deps section for our own plan instead.

- [ ] `extract_task` (same shape as `extract_handler`)
- [ ] `reads_signal` / `compile_binding`
- [ ] `extract_server`
- [ ] decide: does `Segment`/`Binding`/`Task` live in `core` or `optimizer`, now that they have real fields; note the call here once made

```rust
let binding = compile_binding(&parse_quote!(count.get() + 1));
assert_eq!(binding.deps, ["count"]);
```

Touches: [Task extraction](#task-extraction), [Auto-tracked binding reads](#auto-tracked-binding-reads),
[Server function extraction](#server-function-extraction), [`core`/`optimizer` ownership boundary](#coreoptimizer-ownership-boundary).

## T6 - `core`: state survives a round trip

Now that a handler/binding actually needs something to read and write, prove the resumable-state
shape works by hand: a value goes in, comes back out as JSON, the same way qwik's own serialized
state would. Shape is yours, keep it minimal, later tasks will ask for more fields when they need
them. No upstream ref, this one's hand shape by design, see
[`.context/qwik-captures.md`](../../.context/qwik-captures.md) for what ends up serialized once
it's wired to a real component.

- [ ] a `Signal<T>` wrapper with get/set
- [ ] an `Instance` that can hold one or more signals and emit them as JSON
- [ ] test: set a signal, read the same value back from the emitted JSON

```rust
let instance = Instance::new();
let count = instance.signal(0);
count.set(1);
assert_eq!(count.get(), 1); // and: instance.state_json() contains it, shape is yours
```

Touches: [Signal state round trip](#signal-state-round-trip).

## T7 - `runtime`: assemble a real module

Extraction products (handlers/bindings/tasks) are inert until something assembles them into one
printable JS module, the shape a browser or qwikloader would actually load.

- [ ] `component_module()`: assemble bindings/tasks + handlers, call optimizer's printer
- [ ] test: print a full module for a 1-handler, 1-binding component

```rust
let module = component_module(&component);
println!("{module}"); // read it, it should look hand-written
```

Touches: [Module assembly from QRLs](#module-assembly-from-qrls).

## T8 - `runtime`: vendor the real runtime

The generated module imports `@qwik.dev/core`; that package has to land somewhere real before
anything runs in a browser. Follow Topcoat's own vendoring shape so the consuming `build.rs`
stays one line.

Refs: [`config.rs:18-43`](../../.upstream/topcoat/crates/topcoat-tailwind/src/build/config.rs#L18-L43)
(`BuildConfig::new()`), [`config.rs:169`](../../.upstream/topcoat/crates/topcoat-tailwind/src/build/config.rs#L169)
(`.render()`).

- [ ] vendor fetch: one-call `BuildConfig::new().render()` style
- [ ] decide: CDN rewrite (`@qwik.dev/*` -> jsdelivr `/+esm`) vs local vendor, can't mix

```rust
// build.rs
adaliszk_qwik_runtime::BuildConfig::new().render()?;
```

Touches: [Runtime vendoring](#runtime-vendoring).

## T9 - `runtime`: first manifest

qwikloader needs a manifest mapping symbol -> served chunk before it can lazy-load anything, and
that mapping needs a stable filename per symbol before it can exist. Start with the minimum
viable manifest: just enough to resolve one symbol.

Refs: [`transform.rs:441-453`](../../.upstream/qwik/packages/optimizer/core/src/transform.rs#L441-L453)
(hash the scope+path+display_name), [`transform.rs:5223-5226`](../../.upstream/qwik/packages/optimizer/core/src/transform.rs#L5223-L5226)
(base64 url-safe no-pad, `-`/`_` -> `0`); no isolated unit test upstream, determinism is only
proven indirectly, the generated symbol name (which embeds this hash) is part of every optimizer
snapshot, so a non-deterministic hash would make every snapshot test flaky. Manifest shape:
[`types.ts:10-48`](../../.upstream/qwik/packages/qwik-vite/src/types.ts#L10-L48)
(`QwikManifest`, the real schema, most fields filled later in T11), assembled by
[`manifest.ts:314-360`](../../.upstream/qwik/packages/qwik-vite/src/manifest.ts#L314-L360)
(`generateManifestFromBundles`). Test: [`manifest.unit.ts:6`](../../.upstream/qwik/packages/qwik-vite/src/manifest.unit.ts#L6)
(`describe('generateManifestFromBundles', ...)`). Also see
[`.context/qwik-bundler.md`](../../.context/qwik-bundler.md) for our own step-by-step recipe.

- [ ] `symbol_hash(parts) -> String`: SipHash `DefaultHasher` over scope+path+display_name -> u64 -> LE bytes -> base64 url-safe no-pad -> `-`/`_` to `0` -> 11 chars
- [ ] test: same input -> same hash, changing any part changes it
- [ ] chunk name = `{display_name}_{hash}`, no content-hash step
- [ ] manifest: `symbols` <- copy Segment/Symbol fields
- [ ] manifest: `mapping` <- exact served filename

```json
{ "symbols": { "App_onClick_abc12345678": {} }, "mapping": { "src/app.rs": "App_onClick_abc12345678.js" } }
```

Touches: [Deterministic symbol hashing](#deterministic-symbol-hashing), [Manifest symbol-to-chunk mapping](#manifest-symbol-to-chunk-mapping).

## T10 - `macros`: the macro, for real

T1's filler macro now has everything underneath it to wire for real: `signal`/`task`/`qwik!` route
through the actual pipeline and emit the exact attributes qwikloader expects, it fails silent when
they're wrong. Same dx example as T1, now expected to actually compile and run.

Refs: [`qwikloader.ts:148-171`](../../.upstream/qwik/packages/qwik/src/qwikloader.ts#L148-L171)
(`parseKebabEvent`/`isCaptureHandlerElement`, the real `scope:eventName` attribute contract,
e.g. `on:click`, plus the `q-<name>` capture marker) and
[`qwikloader.ts:321-326`](../../.upstream/qwik/packages/qwik/src/qwikloader.ts#L321-L326)
(`q:base` resolution). Test: [`qwikloader.behavior.unit.ts:202`](../../.upstream/qwik/packages/qwik/src/qwikloader.behavior.unit.ts#L202)
(`describe('qwikloader behavior', ...)`). Old draft's
`temp/adaliszk-qwik/macros/source/expand.rs` for the TokenTree-walk shape (bug-prone, read don't
copy).

- [ ] `signal(cx, init)` rewrite, real this time, wired to T6's `Instance`
- [ ] `task(cx, closure)` rewrite
- [ ] `qwik! {}` intercept, real this time (manual TokenTree walk, body stays valid Rust)
- [ ] emit attrs exactly right, our own equivalent of `on:click`/`q-<name>`/`q:base`
- [ ] test: beat old draft's one passing test (a counter that renders markup + handler + binding)

Touches: [qwikloader attribute contract](#qwikloader-attribute-contract).

## T11 - `runtime`: full manifest

Round out the manifest to match the real schema qwikloader/preloader expect, still no
entry-strategy grouping yet, that's future work. Same refs as T9:
[`types.ts:10-48`](../../.upstream/qwik/packages/qwik-vite/src/types.ts#L10-L48),
[`manifest.ts:314-360`](../../.upstream/qwik/packages/qwik-vite/src/manifest.ts#L314-L360),
test [`manifest.unit.ts:6`](../../.upstream/qwik/packages/qwik-vite/src/manifest.unit.ts#L6).
`computeTotals` (DFS reachability) is [`manifest.ts:241`](../../.upstream/qwik/packages/qwik-vite/src/manifest.ts#L241).

- [ ] manifest: `bundles` <- size/imports/symbols
- [ ] manifest: `bundles[*].total` <- DFS reachability
- [ ] manifest: `manifestHash` <- hash the body
- [ ] manifest: `injections` <- empty
- [ ] leave a group field on `Symbol` for future entry-strategy grouping

No new dx, same `q-manifest.json`, more fields filled in.

Touches: [Manifest bundle graph](#manifest-bundle-graph), [Manifest integrity hash](#manifest-integrity-hash).

## T12 - serve it through topcoat (`topcoat`, `topcoat/macros`)

Everything built so far is framework-neutral; this is the only task allowed to know about
Topcoat, wiring routes and a container around the unchanged optimizer/runtime output. Refs:
[`.context/topcoat-ssg.md`](../../.context/topcoat-ssg.md) for why the boundary matters.

- [ ] `topcoat`: routes: `/@qwik/{file}`, `/q-manifest.json`
- [ ] `topcoat/macros`: `#[qwik]`: topcoat grammar as frontend, reuse optimizer/runtime unchanged
- [ ] `topcoat`: container: bootstrap script before qwikloader script, order matters

```bash
curl localhost:PORT/@qwik/App_onClick_abc12345678.js
```

Touches: [Topcoat route serving](#topcoat-route-serving), [Container bootstrap ordering](#container-bootstrap-ordering).

## T13 - see it alive

No new code, pure verification: load the demo in a real browser and confirm resumability
actually works end to end.

- [ ] click the button, watch the counter move in a real browser

## gotchas (standing reference)

- captures touch T1-T10, sketch the whole path before coding any one layer in isolation
- qwikloader contract fails silent: wrong attr name / missing `q:base` / inlined script = dead, no error. See [`qwikloader.ts:148-171,321-326`](../../.upstream/qwik/packages/qwik/src/qwikloader.ts#L148-L171). Test in a real/headless browser starting at T10, not just at T13.

## Features

Technical concerns the tasks above exist to cover: the Rust translation of one upstream mechanism
per item. Not an implementation order, a task only claims one once the top-down walk actually
needs it.

### Deterministic symbol hashing

```ts
"test.tsx_Foo_component_HTDRsvUbLiE"
```

### Signal state round trip

```ts
const count = useSignal(0);
count.value++;
```

### Grammar-agnostic markup

```tsx
<div>{count.value}</div>
```

### Sync inline expr printing

```ts
onClick$={sync$((e: Event) => e.preventDefault())}
```

### Handler capture extraction

```ts
let _rawProps = _capturesObj._[0];
const fn = ({ aaa }) => aaa;
return <div>{_rawProps.foo}{fn()}{20}</div>;
```

### Auto-tracked binding reads

```tsx
<span>{count.value + 1}</span>
```

### Task extraction

```ts
useTask$(({ track }) => {
  track(() => store.count);
});
```

### Server function extraction

```ts
export const getTime = server$(() => Date.now());
```

### Module assembly from QRLs

```ts
const q_Foo_component_HTDRsvUbLiE = /*#__PURE__*/ qrl(
  () => import("./test.tsx_Foo_component_HTDRsvUbLiE"),
  "Foo_component_HTDRsvUbLiE"
);
export const Foo = /*#__PURE__*/ componentQrl(q_Foo_component_HTDRsvUbLiE);
```

### Runtime vendoring

```ts
import { componentQrl, qrl } from "@qwik.dev/core";
```

### Manifest symbol-to-chunk mapping

```ts
interface QwikManifest {
  symbols: { [symbolName: string]: QwikSymbol };
  mapping: { [symbolName: string]: string };
}
```

### Manifest bundle graph

```ts
interface QwikManifest {
  bundles: { [fileName: string]: QwikBundle };
}
```

### Manifest integrity hash

```ts
interface QwikManifest {
  manifestHash: string;
}
```

### qwikloader attribute contract

```ts
'q-e:click': "h3xaK9fL2bQ|./chunk#handler"
```

No TS mirror, our own call rather than an upstream mechanism:

### Macro frontend intercept

Rust-side only, `qwik! {}` parsing the markup itself.

### Topcoat route serving

Our own HTTP layer.

### Container bootstrap ordering

Our own script-tag emission order.

### `core`/`optimizer` ownership boundary

Architecture decision, not a mechanism.
