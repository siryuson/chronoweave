# Architecture Decisions

This document records the closed design decisions for chronoweave. These are normative — implementation must follow them.

## Versioning

chronoweave follows semver starting from `0.x`. The `0.x` series is the development phase where the API may change. `v1.0` will be the first release with a reasonably complete feature set and stable API.

## Crate Structure

```text
chronoweave/              workspace root
└── crates/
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

The same rule applies across module boundaries. Child module calls use direct `()`, bare values, or flat tuples; the code generator does not introduce per-call aggregation structs.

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
- A generated module constructor takes exactly the module's scalar parameters in declaration order. Modules with no scalar parameters therefore expose `new() -> Self`.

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

## Validation Corpus

chronoweave uses a registry-first quantitative validation corpus.

- Alpha101 and Alpha191 are the canonical public factor families for automated validation.
- Every factor ID from those families should exist in the repository's factor registry, even if the current implementation cannot execute it yet.
- Unsupported factors remain registered as `blocked` entries until the missing DSL/runtime features or formula transcription work is completed.
- The green automated baseline should come from runnable factors plus registry completeness checks, not from leaving permanently failing tests in the suite.
- The canonical synthetic test domains are `Bar1d`, `Trade`, and `DayClose`.

## Extension Roadmap

These features are designed for addition after the v0.1 core pipeline is stable, in this order:

### v0.2: Expression and primitive expansion

- **Scalar literals**: domain-free literals inferred from usage context (`close / lag::<1>(close) - 1.0`)
- **Unary negation**: `-x` desugars to `0.0 - x` (depends on literal support)
- **Type casting**: `stream as Type` syntax — `up as f64` converts `Stream<bool, C>` to `Stream<f64, C>`, `volume as f64` converts `Stream<u64, C>` to `Stream<f64, C>`. InlineExpr, generates `value as Type`.
- **Unary math primitives**: `abs`, `log`, `sign`, `sqrt`, `floor`, `ceil` — stateless same-domain InlineExpr
- **Binary math**: `pow(x, y)` dual-input operator, `min(x, y)`, `max(x, y)` pointwise (NOT rolling)
- **Convenience aliases** (macro-expanded): `delta::<N>(x)` → `x - lag::<N>(x)`, `returns::<N>(x)` → `(x - lag::<N>(x)) / lag::<N>(x)`
- **Same-domain rolling**: `ts_sum`, `ts_mean`, `ts_std`, `ts_min`, `ts_max`, `ts_rank`, `ts_product` — PrimitiveField with const generic window size
- **Decay-weighted**: `ema::<N>(x)` (alpha = 2/(1+N)), `ts_decay_linear::<N>(x)` (linearly weighted MA)
- **Rolling position**: `ts_argmax::<N>(x)`, `ts_argmin::<N>(x)` — returns position of extremum
- **Cumulative**: `cum_sum(x)`, `cum_prod(x)`, `cum_min(x)`, `cum_max(x)` — unbounded running aggregates
- **Cross-domain expansion**: `window_mean`, `window_std`, etc. following the existing `window_xxx::<To>` pattern

### v0.3: Conditional logic and NaN handling

- **Comparison operators**: `>`, `<`, `>=`, `<=`, `==`, `!=` producing `Stream<bool, C>` — same-domain InlineExpr
- **Boolean operators**: `&` (AND), `|` (OR), `!` (NOT) on `Stream<bool, C>` — same-domain InlineExpr
- **Boolean function aliases**: `and(a, b)`, `or(a, b)`, `not(a)` as alternatives to `&`, `|`, `!` to avoid operator-precedence traps (see design decisions below)
- **`select(cond, a, b)` primitive**: pointwise conditional selection — all three inputs must share the same domain, both branches are always evaluated (no short-circuit, no `if/else` sugar — this is a value multiplexer, not control flow)
- **Multi-input rolling**: `ts_corr::<N>(x, y)`, `ts_cov::<N>(x, y)` — PrimitiveField with multiple input ports
- **Multi-output rolling**: `ts_regression::<N>(y, x)` → `(slope, intercept, residual)`
- **NaN handling**: `fills(x)` (forward-fill), `is_nan(x)` → `Stream<bool, C>`, `coalesce(x, y)` (if x is NaN then y)
- **Higher moments**: `ts_skewness::<N>(x)`, `ts_kurtosis::<N>(x)` (lower priority)

### v0.4+: Closures and stream binding

- **`zip(a, b, ...)`**: binds multiple same-domain streams into a tuple stream. `zip(a, b)` → `Stream<(T1, T2), C>`. Tuple streams can flow into any primitive that satisfies trait bounds.
- **`map(stream, |v| expr)`**: applies a Rust closure to each scalar value. Always single stream input (use `zip` first for multi-input). The closure body is **opaque Rust** — the macro does not parse it; any valid Rust expression including method calls is allowed inside.
- **`scan(x, init, |acc, val| expr)`**: general fold/accumulation. Same-domain, PrimitiveField. The closure body is also opaque Rust.
- **Closure availability**: closures are allowed ONLY as arguments to primitives that explicitly accept them (`map`, `scan`, and future extensions). Closures are NOT allowed as standalone DSL expressions.
- **`trace(x, "label")`**: debug observation — identity passthrough with side-effect log.

### Design decisions for future syntax

- **No `if/else` expression sugar**: following Faust and Halide, conditional selection uses `select()` only. `if/else` implies control flow (one branch not evaluated), which is misleading in a dataflow graph where both branches always exist and execute.
- **Boolean operator precedence trap**: in Rust, `&` and `|` have lower precedence than comparison operators. `a > b & c > d` parses as `a > (b & c) > d`, which is wrong. Users must parenthesize: `(a > b) & (c > d)`. The function aliases `and()`, `or()`, `not()` avoid this trap entirely.
- **`pow` is a dual-input operator**, not a const-generic primitive. `pow(x, 2.0)` and `pow(x, y)` both work.
- **`zip` + `map` separation**: `zip` is pure binding (many → one tuple stream), `map` is pure scalar transform (one stream → one stream). Together they handle all multi-input transform cases.
- **No method-call syntax at all**. All DSL operations use function-call syntax to keep the callable model uniform.
- **`as` for type casting**: `stream as Type` is InlineExpr. Works for bool→numeric, integer→float, and other Rust `as` conversions.
- **Duplicate inline primitive calls are deduplicated**: the compiler performs CSE (common subexpression elimination) — same callee with same inputs produces one shared instance.

### Semantic precision for rolling primitives

- **NaN propagation**: NaN propagates by default. Any input containing NaN produces NaN output in rolling aggregates. Users handle NaN explicitly with `fills`/`coalesce`.
- **`ts_std`**: uses **sample standard deviation** (divide by N-1), consistent with pandas default.
- **`ts_rank`**: returns the **fractional rank** of the current value — the proportion of window values strictly less than the current value. Ties use average rank. Output in [0, 1].
- **`ema` warmup**: the first output is initialized to the first input value (standard TA-Lib convention), not `T::default()`.
- **`window_mean`/`window_std` with zero accumulated events**: returns `NaN` (division by zero). Users handle with `coalesce`.
- **`window_sum` with zero accumulated events**: returns `T::default()` (0.0 for f64) — sum of empty set is zero.
- **`cum_sum`/`cum_prod` precision**: these accumulate without bound. `f64` will lose precision for very large sums. Users should prefer windowed variants for long-running streams.
