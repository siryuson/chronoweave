# chronoweave Language Specification

This document contains the current language-facing rules for chronoweave. It is normative where the wording is definitive, and explicitly marked when an area remains open.

## 1. DSL Surface

### 1.1 Module form

chronoweave modules are written as Rust free functions annotated with `#[module]`.

The attribute accepts an optional `name` parameter to specify the generated struct name:

```rust
#[module]                       // struct name = PascalCase of fn name
fn alpha(...) -> ... { ... }    // → struct Alpha

#[module(name = "AlphaFactor")] // struct name = explicit
fn alpha(...) -> ... { ... }    // → struct AlphaFactor
```

When `name` is omitted, the struct name is the PascalCase conversion of the function name. When provided, it is used verbatim. This mirrors the `#[primitive(name = "ema")]` convention.

Current v0.1 surface constraints:

- `fn` and `pub fn` are allowed.
- Generic parameters are not supported in v0.1 module declarations.
- Modules are free functions only.
- Parameters may be `Stream<T, D>` (stream) or any other type (scalar). The macro distinguishes them by type syntax.
- A module may return either:
  - a single `Stream<T, C>`, or
  - a flat tuple of `Stream<..., ...>` values.
- Nested tuple returns are not supported in v0.1.

Stream parameters are passed via `on::<C>(input)` at runtime. Scalar parameters are stored in the generated struct and passed via `new(...)` at construction time. In the DSL body, scalar parameters behave like domain-free values — they adopt the domain of their usage context.

The flat tuple return form is surface syntax for exporting multiple output ports. It does not imply a first-class tuple value in the core DSL semantics.

### 1.2 Call model

chronoweave keeps module calls and primitive calls surface-unified.

- Built-in primitives are called with ordinary Rust call syntax and snake_case DSL names, for example `lag::<3>(x)` and `window_sum::<Timer1s>(z)`.
- Composite modules are also called with ordinary Rust call syntax.
- The callee position must be a plain path, optionally with generic arguments. Method calls and arbitrary callee expressions are not supported.
- Inside `#[module]`, a callee must resolve to either:
  - a built-in primitive,
  - a future user-defined primitive, or
  - another visible `#[module]` module.
- Ordinary Rust free function calls are not part of the DSL. Calls that the macro can conclusively identify as ordinary Rust items are rejected during callable resolution; unresolved external paths may fall through to rustc after expansion.
- Closures are rejected inside `#[module]`.
- Recursive module calls are rejected in v0.1.

Primitive calls and module calls are both treated as DSL callables. The distinction is semantic and implementation-facing, not surface-syntactic.

### 1.2.1 Declaration-driven callable resolution

chronoweave should resolve callees through callable declarations, not through a hardcoded parser table and not through full Rust name resolution inside the proc macro.

The current design direction is:

- Every callable declaration contributes a callable namespace path visible to other `#[module]` bodies.
- A `#[module] fn alpha(...)` declaration contributes the callable name `alpha`.
- A user-defined primitive declaration such as `#[primitive(name = "ema")] struct Ema<...>;` contributes the callable name `ema`.
- Built-in primitives are library-provided callable declarations following the same model.

This makes the user-facing call syntax declaration-driven:

- what can be called is determined by which callable declarations are in scope
- `use`, re-export, and aliasing should work by the same Rust path-visibility rules that make the callable namespace path visible
- the imported name and the DSL call name stay aligned, because the callable name is the path being imported

This model intentionally separates:

- implementation item identity, for example runtime type `Ema<...>`
- DSL call identity, for example callable path `ema`

That separation is acceptable because it is mechanically coupled by the declaration macro rather than left to convention.

Arithmetic operators are not resolved through this path lookup. They are surface sugar that normalize into built-in callable forms before canonical IR construction.

### 1.2.2 Cross-module callable resolution

v0.1 supports calling one `#[module]` from inside another. Because Rust proc macros expand in isolation per item, the calling macro cannot inspect the callee's `#[module]` definition directly.

The resolution mechanism is:

1. Each `#[module]` expansion generates a struct that implements `Handles<C>` for each relevant domain and provides `new(...)` for its scalar constructor parameters.
2. When the macro encounters a call to a name that is not a built-in primitive, it treats the callee as an external module candidate and generates code that instantiates the callee's struct as a child field.
3. The macro infers the output domains of the child call by bidirectional domain propagation from the parent module's own return type annotation and primitive domain rules. No extra annotation is needed on the `let` binding at the call site.
4. If the macro can conclusively prove that the callee is not a DSL callable, it emits a callable-resolution error at macro time. Otherwise rustc validates after expansion that the callee struct implements the required `Handles<C>` traits with compatible input/output types; unresolved external candidates may therefore surface as standard Rust trait-bound errors.

The user imports external modules through standard Rust `use` paths. No additional attribute or declaration is required beyond making the callee's generated struct visible.

### 1.2.3 Domain analysis

The macro performs domain analysis (not Rust type checking) to determine which domain each internal node belongs to. This is a DSL-level concern handled entirely within the macro.

The domain analysis algorithm:

1. **Anchor extraction**: the macro parses `Stream<T, D>` syntax in parameter types and return types to extract domain tokens via token-level pattern matching. Type aliases are not resolved; the user must write the literal domain type name.
2. **Forward propagation**: for built-in primitive calls, the macro applies the domain rules from the primitive registry (e.g. `lag` preserves input domain, `hold::<To>` maps input domain to `To`).
3. **Backward propagation**: the macro uses the module's return type annotation as a domain anchor. Each return position maps to a known domain, and the macro propagates this information backward through the expression graph to determine domains of intermediate nodes including cross-module call outputs.
4. **Validation**: the macro verifies that all domain constraints are satisfied (e.g. arithmetic operands are same-domain) and reports domain errors with source spans.

Stream bindings are freely reusable. A stream name refers to a graph node, not an owned value; the same binding may be passed to multiple callables.

### 1.2.4 Generic parameter resolution

Built-in primitives accept both const generics and type generics in turbofish syntax. For example, `lag::<3>` uses a const generic while `hold::<Trade>` uses a type generic.

The macro resolves this by maintaining a built-in primitive registry where each primitive declares the kind (const or type) of each generic parameter. When parsing a call, the macro looks up the callee in this registry and interprets turbofish arguments accordingly. The macro rejects `lag::<0>` as a surface-subset validation error because `N` must be positive.

For calls to external modules, turbofish arguments are rejected in v0.1 because v0.1 module declarations do not support generic parameters. A surface-subset validation error is emitted if turbofish syntax appears on a non-primitive callee.

### 1.3 Supported expression subset

Current v0.1 surface is intentionally narrow:

- parameter references
- local `let` bindings
- flat tuple destructuring in `let`
- parenthesized expressions
- binary arithmetic operators `+`, `-`, `*`, `/`
- primitive calls
- module calls
- returning a single value or a flat tuple via tail expression

The following are currently out of scope:

- literal constants
- unary negation (`-x`)
- method calls
- closures
- ordinary function calls
- `if`, `match`, loops, or other control-flow syntax
- `return` statements (only tail expressions are accepted)
- nested destructuring
- mutable pattern bindings inside destructuring
- struct destructuring
- `.map`-style scalar lifting
- user-defined primitive declarations (`#[primitive]` is deferred to v2)

Multi-output binding is also intentionally narrow:

- `let (a, b, ...) = callable(...)` is allowed when the callable exposes the matching number of output ports.
- The binding count must match the callable's output arity exactly.
- Tuple values are not intended to flow through arbitrary expressions; this syntax exists only for output-port binding and module return export.

## 2. Core Semantic Model

### 2.1 `Stream<T, D>`

`Stream<T, D>` is a static DSL value representing a typed expression whose reactions are associated with domain set `D`.

Current invariants:

1. `Stream<T, D>` exists for DSL expression construction, not as a runtime stream object.
2. It does not imply buffering, subscription, or queue semantics by itself.
3. Every stream-valued result carries a domain set `D`.
4. A module may expose multiple stream results by exporting multiple output ports.

Current v0.1 restriction:

- `D` must be a singleton set containing exactly one atomic clock domain.

### 2.1.1 Rust representation

`Stream<T, D>` is defined as a phantom zero-sized type in the chronoweave library:

```rust
pub struct Stream<T, D> {
    _t: PhantomData<T>,
    _d: PhantomData<D>,
}
```

This type exists so that user code type-checks and IDE tooling recognizes `Stream` references before macro expansion. The `#[module]` proc macro intercepts the entire annotated function and replaces it with generated code. `Stream<T, D>` does not appear in any generated output.

### 2.1.3 IDE support and limits

chronoweave provides a `cfg(rust_analyzer)` editor-only stub surface so that rust-analyzer can:

- resolve primitive names such as `lag`, `ts_rank`, `hold`, and `select`
- understand turbofish syntax on built-in primitives
- type-check common arithmetic, rolling, and cross-domain call shapes inside `#[module]` bodies
- show reasonable hover information for parameters and intermediate bindings before macro expansion

These editor-only items are not part of the runtime execution model. They exist only for IDE analysis before the proc macro replaces the annotated function.

The current limit is that rust-analyzer still sees ordinary Rust operators before macro expansion. In particular:

- comparisons such as `close > lag::<1>(close)` are still analyzed as Rust `bool` expressions
- boolean combinations such as `a & b` and `!a` can be stubbed for typed `Stream<bool, D>` values, but intermediate comparison expressions are still subject to Rust's own operator typing
- hover text and expected-type hints may therefore be approximate for some intermediate expressions even when final macro expansion is correct

This is an editor tooling limitation, not a DSL semantic rule.

### 2.1.2 Type handling

The chronoweave macro does not perform type checking. It extracts type tokens from the surface syntax and passes them through to generated Rust code verbatim.

Type correctness is enforced by rustc after macro expansion, through trait bounds on generated code. For example, arithmetic operators generate code that requires the standard `Add`, `Sub`, `Mul`, or `Div` trait implementations, and stateful primitives generate code that requires `Default`, `Clone`, `AddAssign`, or similar bounds as specified by each primitive's runtime contract.

This means:

- the macro does not need a semantic type system or type inference engine
- type errors appear as standard Rust compiler errors on the generated code
- any `T` that satisfies the required trait bounds is valid, not just a fixed set of numeric types
- the compiler IR may carry type tokens (e.g. as opaque `TokenStream` fragments) for code generation purposes, but these are syntactic, not semantic

### 2.2 Atomic clock domains

Atomic clock domains are compile-time concepts such as `Trade`, `Book`, `Timer1s`, and `Timer100ms`. They are not runtime-selected tags.

In Rust, each atomic clock domain is a user-defined zero-sized type:

```rust
struct Trade;
struct Book;
struct Timer1s;
```

Domain types do not need to implement any chronoweave marker trait. They are used purely as type-level identifiers in generic positions (e.g. `Handles<Trade>`, `Stream<f64, Trade>`). Rustc enforces uniqueness through the type system itself.

Users are responsible for defining their domain types. The chronoweave library does not provide or constrain them beyond requiring that they are valid Rust types usable in generic positions.

### 2.3 Domain sets

A domain set is a set of atomic clock domains associated with a stream-valued port.

- Domain-set equality is extensional: order does not matter, duplicates do not matter.
- A domain set is always finite and non-empty.
- In v0.1, domain sets are singleton-only.
- Future versions may allow a stream-valued port to react on multiple atomic clock domains.
- Even when multi-domain streams are added, callable interfaces are still described per atomic clock domain.

The important semantic distinction is:

- `Stream<T, D>` carries one logical domain set `D`
- per-domain handler generation still projects that one logical port into atomic-domain slices only when lowering

### 2.4 Callables

chronoweave treats primitive operators and composite modules as semantically distinct but surface-unified DSL callables.

- Primitive operator
  A node that lowers directly to a runtime primitive or inline expression.

- Composite module
  A callable graph fragment written in the DSL and ultimately lowered into Rust code using the same runtime protocol.

The design goal is that this distinction should not force separate user-facing syntax.

### 2.5 Ports and exported streams

chronoweave models DSL wiring through callable ports.

- Every callable has an ordered list of input ports.
- Every callable has an ordered list of output ports.
- Each output port corresponds to a single `Stream<T, D>`.
- A module exports its results by listing output-port sources in order at the return site.

User-visible tuple syntax is only a shorthand for binding or exporting multiple output ports. It is not a first-class semantic tuple system.

### 2.6 Domain interfaces

For each callable and each atomic clock domain `C`, chronoweave may describe a `DomainInterface<C>`.

This interface is the direct boundary view of `on::<C>`. It says which callable ports participate in that domain-local interface.

It does not attempt to describe all internal execution dependencies of the callable.

The presence of `DomainInterface<C>` itself means that the callable participates in atomic domain `C`. No separate domain-relevance flag is required.

## 3. Global Invariants

The current design assumes these invariants:

### 3.1 DAG-only

The DSL graph is acyclic in v0.1. Explicit feedback paths are illegal unless a future cycle-breaking abstraction is introduced.

### 3.2 Stream outputs carry domain sets

Each output port that represents a `Stream<T, D>` carries a domain set `D`.

In v0.1, `D` is restricted to a singleton atomic-domain set.

This does not imply that a callable or module as a whole has a single output domain or a single domain set.

The singleton restriction is an MVP validation rule, not the intended long-term semantic shape of `Stream`.

### 3.3 Domain-local topological execution

When code is generated for a domain handler, the execution order must respect the topological dependency order of the relevant projected graph.

### 3.4 Relevant-domain-only runtime surface

No `Handles<C>` implementation should be generated for domains irrelevant to reachable module behavior.

Reachability here is semantic rather than purely local:

- a domain remains relevant if it participates in state transitions needed by any reachable exported output, even when that domain does not itself emit an exported value

## 4. Primitive Contracts

### 4.1 Arithmetic operators

`Add`, `Sub`, `Mul`, and `Div` are same-domain operators.

- Inputs must be same-domain.
- Output domain set equals the input domain set.
- Output type follows the corresponding Rust operator result type.
- Lowering form is `InlineExpr`.

Runtime-facing contract on atomic domain `C`:

- the operator accepts its two `C`-domain input values
- it returns the result of applying the corresponding arithmetic operator
- it does not retain state across events

### 4.2 `Lag<N>`

Rust struct: `Lag<C, T, N>` where `C` is the domain, `T` is the value type, `N` is the const generic depth.

- Input: one stream `x`
- Output domain set: `x.domain_set`
- Output type: `x.type`
- Active domains: `x.domain_set`
- Lowering form is `PrimitiveField`

Runtime-facing contract:

- `N` must be positive in v0.1; the macro rejects `N = 0` during surface-subset validation
- the primitive maintains the previous `N` observed values of `x`
- on each event in the input domain, it returns the value observed `N` activations earlier
- before enough history exists, missing history slots are filled with `T::default()`
- trait bounds: `T: Default + Clone`

`Handles<C>` implementation: `In = T`, `Out = T`.

This makes `Lag<N>` deterministic from the first event onward.

### 4.3 `Hold<To>`

Rust struct: `Hold<From, To, T>` where `From` is the input domain, `To` is the output domain, `T` is the value type.

- Input: one stream `x`
- If `x.domain_set = {From}`, output domain set is `{To}`
- Output type equals `x.type`
- Active domains are `{From, To}`
- Lowering form is `PrimitiveField`
- Trait bounds: `T: Default + Clone`

`Handles<C>` implementations:

- `Handles<From>`: `In = T`, `Out = ()` — stores the input value, produces no output
- `Handles<To>`: `In = ()`, `Out = T` — returns the currently held value

State semantics:

- the held state is initialized with `T::default()`
- on `From`, the held state is replaced by the new input value
- on `To`, the current held state is emitted without clearing it
- repeated `To` activations without an intervening `From` emit the same held value

This makes `Hold<To>` a deterministic latest-value transfer between domains.

### 4.4 `WindowSum<To>`

Rust struct: `WindowSum<From, To, T>` where `From` is the input domain, `To` is the output domain, `T` is the value type.

- Input: one stream `x`
- If `x.domain_set = {From}`, output domain set is `{To}`
- Output type equals `x.type`
- Active domains are `{From, To}`
- Lowering form is `PrimitiveField`
- Trait bounds: `T: Default + AddAssign`

`Handles<C>` implementations:

- `Handles<From>`: `In = T`, `Out = ()` — accumulates the input value, produces no output
- `Handles<To>`: `In = ()`, `Out = T` — emits the accumulated value and resets to `T::default()`

State semantics:

- the accumulated state is initialized with the additive identity `zero`
- on `From`, the input value is added into the accumulated state
- on `To`, the primitive emits the current accumulated value
- immediately after emitting on `To`, the accumulated state resets to `zero`

This makes `WindowSum<To>` a tumbling window whose boundary is the `To`-domain activation.

## 5. MVP Boundaries

The current MVP explicitly excludes:

- feedback loops
- conditional branch graph nodes
- dynamic graph structure
- runtime domain selection
- multi-output primitive nodes
- a standalone CLI or external compiler frontend
- polished compiler-grade diagnostics

Current v0.1 restriction for future compatibility:

- stream-valued ports must carry singleton domain sets only

## 6. Error Model

v0.1 does not promise polished diagnostics, but it does require deterministic error ownership and source mapping.

### 6.1 Stage ownership

Each invalid program should be rejected by the earliest compiler stage that can decide the issue conclusively.

The intended stages are:

1. surface-subset validation
2. normalization
3. callable resolution
4. binding and arity validation
5. type and domain inference
6. graph validation
7. lowering validation

Once an error is owned by one stage, later stages should assume that case has already been filtered out rather than re-diagnosing it.

### 6.2 Error classes

The minimum error classes are:

- surface syntax errors
  Unsupported constructs in `#[module]`, such as control flow, closures, method calls, nested destructuring, or non-path callees.

- callable resolution errors
  A call target is conclusively known by the macro not to be a visible DSL callable, or forms forbidden recursion in v0.1. External paths that the macro cannot conclusively classify may still fail later as rustc trait-bound errors on generated `Handles<C>` uses.

- binding and arity errors
  A destructuring pattern or module return shape does not match the callable output arity.

- type errors
  Primitive/operator type requirements are not satisfied.

- domain errors
  Domain constraints are violated, domain inference is not unique, or a v0.1 singleton-domain restriction is violated.

- graph validation errors
  The constructed callable graph violates global invariants, most importantly DAG-only constraints.

- lowering validation errors
  A graph is semantically valid but cannot be lowered under current v0.1 implementation boundaries.

### 6.3 Source-span guarantees

Every reported error must include at least one primary span pointing to original user-written Rust source.

The minimum guarantees are:

- call-related errors point to the callee path or operator syntax that introduced the callable application
- binding errors point to the `let` pattern or return expression that introduced the arity mismatch
- type/domain errors point to the smallest expression or call whose rule is violated
- graph errors point to at least one participating user-written call site; cycle errors should also mention the other participating sites when available
- lowering validation errors point to the first offending module item, port, or call site responsible for the unsupported lowering case

### 6.4 Provenance through normalization

Normalization may rewrite one surface form into another, but it must not destroy source provenance.

At minimum:

- every normalized callable application keeps the source span of the surface syntax that produced it
- every binding and export keeps the source span of its originating `let` pattern or return expression
- synthesized internal nodes may reuse an existing originating span when they do not correspond to independent user syntax

### 6.5 Non-goals

v0.1 does not require:

- perfect rustc-grade wording
- maximal multi-span explanation
- speculative recovery after an error

The only hard requirement is that diagnostics reliably identify the responsible source location and stage.
