# Architecture Decisions

This document records the closed design decisions for chronoweave. These are normative — implementation must follow them.

## Versioning

chronoweave follows semver starting from `0.x`. The `0.x` series is the development phase where the API may change. `v1.0` will be the first release with a reasonably complete feature set and stable API.

## Crate Structure

```text
chronoweave/              workspace root
├── chronoweave/          facade crate (re-exports runtime + macro)
├── chronoweave-macros/   proc macro crate (#[module] expansion, depends on syn/quote)
└── chronoweave-runtime/  runtime traits + built-in primitives
```

The macros crate generates code referencing runtime types by path — it does not depend on `chronoweave-runtime` at compile time.

## Core Decisions

### Stream representation

`Stream<T, D>` is a phantom ZST defined in the runtime crate. The `#[module]` proc macro replaces the entire annotated function; `Stream` does not appear in generated output.

### Runtime protocol

Primitives and modules share the same `Handles<C>` trait. Multi-domain primitives implement `Handles<C>` for each active domain; non-output domains return `()`.

### Aggregation

`InputOf<C>::In` and `OutputOf<C>::Out` use tuple-like forms:

- arity 0 → `()`
- arity 1 → bare type
- arity N≥2 → flat tuple in port order

### Cross-module calls

The macro infers child output domains through bidirectional domain propagation anchored by the parent module's return type annotation. No extra type annotation is needed on `let` bindings at the call site.

### Type handling

The macro does not perform Rust type checking. It extracts type tokens from surface syntax and passes them through verbatim. Rustc validates trait bounds after expansion.

### Domain extraction

The macro pattern-matches `Stream<T, D>` at the token level to extract domain identifiers. Type aliases are not resolved; the user must write the literal domain type name.

### Generic parameter resolution

A built-in primitive registry declares each generic parameter as const or type. The macro looks up the callee to interpret turbofish arguments. Turbofish on module calls is rejected in v0.x.

### Primitive struct generics

Domain parameters come first, then value type, then const generics:

- `Lag<C, T, N>`
- `Hold<From, To, T>`
- `WindowSum<From, To, T>`

### Scalar parameters

Module parameters may be either `Stream<T, D>` (stream) or any other type (scalar). The macro distinguishes them by pattern-matching the type syntax.

- Stream parameters participate in domain analysis and are passed via `on::<C>(input)` at runtime.
- Scalar parameters are stored as fields in the generated struct and passed via `new(...)` at construction time.
- In the DSL body, scalar parameters behave like domain-free values (same as literals) — they adopt the domain of their usage context.
- When a module calls a child module, scalar arguments are forwarded to the child's `new()`, not to `on()`.

```rust
#[module]
fn custom_ema(x: Stream<f64, Trade>, decay: f64) -> Stream<f64, Trade> {
    scan(x, 0.0, |acc, val| decay * acc + (1.0 - decay) * val)
}

// → struct CustomEma { decay: f64, scan_0: ... }
// → CustomEma::new(decay: f64)
// → ema.on::<Trade>(100.5)  // decay not passed here
```

## Primitive naming conventions

Same-domain and cross-domain rolling primitives use distinct name families:

- Same-domain rolling: `ts_xxx::<N>(x)` — const generic `N` for window size, output domain = input domain
- Cross-domain tumbling: `window_xxx::<To>(x)` — type generic `To` for target domain, output domain = `To`

Examples:

- `ts_sum::<20>(close)` — same-domain rolling sum over 20 events
- `ts_mean::<20>(close)` — same-domain rolling mean
- `window_sum::<Timer1s>(z)` — cross-domain tumbling sum triggered by `Timer1s`

Multi-input rolling primitives (e.g. `ts_corr::<20>(x, y)`) are allowed for common statistic operations. General-purpose multi-value combination via `map`/closures is deferred.

## v0.1 Scope Exclusions

The following are explicitly deferred beyond v0.1:

- feedback loops
- dynamic graph structure
- runtime domain selection
- `return` statements (only tail expressions)
- user-defined primitive declarations (`#[primitive]`)
- method calls and `.map`-style scalar lifting
- polished compiler-grade diagnostics

## Permanent Scope Exclusions

- cross-sectional operators (`cs_rank`, `scale`, industry neutralization) — cross-sectional results should be injected as event streams from external systems, not computed inside the framework

## Extension Roadmap

These features are designed for addition after the v0.1 core pipeline is stable, in this order:

### v0.2: Expression and primitive expansion

- **Scalar literals**: domain-free literals inferred from usage context (`close / lag::<1>(close) - 1.0`)
- **Unary negation**: `-x` desugars to `0.0 - x` (depends on literal support)
- **Unary math primitives**: `abs`, `log`, `sign` — stateless same-domain InlineExpr
- **`pow(x, y)`**: dual-input same-domain operator, second arg can be literal or stream
- **Same-domain rolling primitives**: `ts_sum`, `ts_mean`, `ts_std`, `ts_min`, `ts_max`, `ts_rank` — PrimitiveField with const generic window size
- **Cross-domain rolling expansion**: `window_mean`, `window_std`, etc. following the existing `window_xxx::<To>` pattern

### v0.3: Conditional logic

- **Comparison operators**: `>`, `<`, `>=`, `<=`, `==`, `!=` producing `Stream<bool, C>` — same-domain InlineExpr
- **Boolean operators**: `&` (AND), `|` (OR), `!` (NOT) on `Stream<bool, C>` — same-domain InlineExpr
- **`select(cond, a, b)` primitive**: pointwise conditional selection — all three inputs must share the same domain, both branches are always evaluated (no short-circuit, no `if/else` sugar — this is a value multiplexer, not control flow)
- **Multi-input rolling primitives**: `ts_corr::<N>(x, y)`, `ts_cov::<N>(x, y)` — PrimitiveField with multiple input ports

### v0.4+: Scalar transforms and stream binding

- **`zip(a, b, ...)`**: binds multiple same-domain streams into a tuple stream. `zip(a, b)` → `Stream<(T1, T2), C>`. Tuple streams can flow into any primitive that satisfies trait bounds (e.g. `lag::<3>(zip(a, b))` works if `(T1, T2): Default + Clone`).
- **`map(stream, |v| expr)`**: applies a Rust closure to each scalar value. Always takes a single stream input (use `zip` first for multi-input). The closure sees plain `T` (or `(T1, T2)` for tuple streams), not `Stream<T, C>`.
- **Combined pattern**: `map(zip(bid, ask), |(b, a)| (b + a) / 2.0)` — zip binds, map transforms.
- **No method-call syntax in the DSL**. `map` and `zip` are both function calls, consistent with all other primitives.

### Design decisions for future syntax

- **No `if/else` expression sugar**: following Faust and Halide, conditional selection uses `select()` only. `if/else` implies control flow (one branch not evaluated), which is misleading in a dataflow graph where both branches always exist and execute.
- **Boolean operators use `&` `|` `!`**, not `&&` `||`. `&&`/`||` imply short-circuit evaluation, which does not exist in stream computation.
- **`pow` is a dual-input operator**, not a const-generic primitive. `pow(x, 2.0)` and `pow(x, y)` both work.
- **`zip` + `map` separation**: `zip` is pure binding (many → one tuple stream), `map` is pure scalar transform (one stream → one stream). Together they handle all multi-input transform cases. No method calls needed.
- **No method-call syntax at all**. All DSL operations use function-call syntax to keep the callable model uniform.
