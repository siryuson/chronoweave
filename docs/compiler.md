# chronoweave Compiler Design

This document describes the current compiler-facing model for chronoweave.

## 1. Crate Structure

chronoweave is organized as a Rust workspace with three crates:

```
chronoweave/              (workspace root)
└── crates/
    ├── chronoweave/          (main facade crate, re-exports everything)
    ├── chronoweave-macros/   (proc macro crate: #[module] expansion)
    └── chronoweave-runtime/  (runtime traits and built-in primitives)
```

### chronoweave-runtime

Defines the public runtime protocol and built-in primitives:

- `Stream<T, D>` phantom type
- `InputOf<C>`, `OutputOf<C>`, `Handles<C>` traits
- Runtime primitive structs: `Lag`, `Hold`, `WindowSum`
- `cfg(rust_analyzer)` IDE-only primitive stubs for editor analysis before macro expansion

This crate has no dependency on the proc macro crate.

### chronoweave-macros

The proc macro crate providing `#[module]`. It:

- parses the constrained Rust subset inside annotated functions
- builds the internal IR (not exposed publicly)
- generates Rust code that references types and traits from `chronoweave-runtime`

This crate depends on `syn`, `quote`, and `proc-macro2`. It does not depend on `chronoweave-runtime` at compile time — it generates code that references runtime types by path.

### chronoweave

The facade crate that users depend on. It re-exports:

- `chronoweave::Stream` from runtime
- `chronoweave::module` (the proc macro attribute) from macros
- `chronoweave::{InputOf, OutputOf, Handles}` from runtime
- Built-in primitive types from runtime
- `cfg(rust_analyzer)` editor stubs from runtime, both as flat primitive names and as `chronoweave::ide`

Users write `use chronoweave::*;` and everything is available.

### 1.1 IDE support boundary

The editor experience is intentionally split from the real compiler pipeline:

- rust-analyzer sees the source function before `#[module]` expansion
- `chronoweave-runtime` exposes editor-only stub functions and trait impls under `cfg(rust_analyzer)`
- the facade crate re-exports those stubs so primitive names, turbofish syntax, and common expression shapes resolve in the editor

This improves completions and hover information, but it does not let rust-analyzer fully emulate the DSL.

Known limit:

- Rust operators are still typed by Rust before macro expansion, so comparison expressions remain editor-visible as `bool` even though the DSL later lowers them into same-domain boolean streams

The proc macro remains the only source of truth for final DSL semantics.

## 2. Compiler Pipeline

The macro pipeline is:

1. Parse `#[module]` input in a constrained Rust subset.
2. Normalize surface syntax into a smaller callable-oriented form.
3. Resolve DSL callables and module-local bindings.
4. Build a hierarchical module-internal call graph.
5. Derive callable summaries recursively.
6. Infer callable interfaces, domain participation, and lowering form.
7. Generate Rust structs and per-domain runtime trait implementations.

## 3. Core IR Direction

chronoweave is moving toward an instance-centric hierarchical IR rather than a primitive-only flattened graph.

### 3.1 Callable definitions

Primitive operators and modules should both expose a callable-definition summary.

Conceptually, a callable definition must provide:

- ordered input ports
- ordered output ports
- a callable summary consumable by parent modules
- per-atomic-domain interface summaries
- type/domain inference rules
- lowering kind: primitive or module

Output ports may have compiler-internal stable names or ids, but user-facing syntax continues to destructure by position only.

Each output port should carry a stream shape whose domain component is a domain set.

In v0.1:

- every output-port domain set must be a singleton atomic-domain set

Future versions may lift that restriction without changing the per-atomic-domain interface model.

### 3.1.0 Domain-set representation

The semantic notion of a domain set should lower to a canonical IR value rather than remaining an informal mathematical concept.

Conceptually:

```rust
AtomicDomainId

DomainSet {
    atoms: [AtomicDomainId],
}
```

Normalization rules:

- `atoms` is sorted by stable `AtomicDomainId` order
- duplicates are removed
- the set is non-empty
- equality and hashing are defined on this normalized representation

Required operations:

- `contains(C)`
- `iter()`
- `len()`
- construction from one or more atomic domains with normalization

Design rules:

- `DomainSet` is the representation attached to every stream-valued port summary
- v0.1 keeps the representation general but validates that every stream-valued port has `len() == 1`
- future multi-domain support reuses the same representation rather than introducing a second kind of port-domain model
- one logical port still carries one `DomainSet`; the compiler must not split the semantic port into separate per-domain ports in canonical IR

This is intentionally a compiler IR decision, not a new user-facing language construct.

### 3.1.1 Callable summary boundary

Parent modules should not need direct access to child internals.

The intended recursive contract is:

```rust
CallableSummary {
    input_ports: [PortSummary],
    output_ports: [PortSummary],
    domain_interfaces: Map<AtomicDomain, DomainInterfaceSummary>,
    output_dependencies: Map<PortId, [PortId]>,
    lowering_kind: LoweringKind,
}

PortSummary {
    port_id: PortId,
    value_ty: ValueTy,
    domain_set: DomainSet,
}

DomainInterfaceSummary {
    input_ports: [PortId],
    output_ports: [PortId],
}
```

This is now the intended minimum summary boundary rather than a placeholder sketch.

Key rules:

- a child computes its own summary first
- a parent reasons about child instances through that summary
- hierarchy is preserved unless a later lowering stage has a specific reason to inline or flatten
- domain relevance is the key set of `domain_interfaces`; no separate `relevant_domains` field is required
- port direction is carried structurally by `input_ports` versus `output_ports`, not by an extra enum inside `PortSummary`
- a `PortId` is stable within one callable definition
- `output_dependencies[o]` lists the callable input ports that may affect output port `o`, including cross-domain stateful influence

This boundary is intentionally small. It carries only what parent modules need in order to:

- validate call arity and bindings
- infer stream shapes through child outputs
- compute semantic liveness without inspecting child internals
- project the child onto one atomic domain
- plan later Rust aggregation and handler generation

### 3.1.2 Callable namespace anchors

Callable resolution should be declaration-driven.

The architecture now assumes that every callable declaration exposes two linked identities:

- an implementation identity used for runtime lowering
- a callable namespace anchor used for DSL call resolution

Examples:

- `#[module] fn alpha(...)` exposes callable anchor `alpha`
- `#[primitive(name = "ema")] struct Ema<...>;` exposes callable anchor `ema`
- built-in primitives expose library-provided callable anchors such as `lag`, `hold`, and `window_sum`

The important compiler consequence is that the parser only needs to preserve the surface callee path. It does not need to perform full Rust name resolution.

Resolution preserves the referenced path and checks whatever can be decided locally against callable anchors generated by `#[module]`, `#[primitive]`, or the built-in prelude; paths that remain undecidable at macro time are validated later by rustc through the generated `Handles<C>` uses.

This model is chosen because it:

- keeps primitive and module calls on one surface syntax
- lets `use`, re-export, and aliasing work without inventing a separate DSL import system
- avoids depending on proc macros to reproduce rustc's full name-resolution behavior
- keeps user-defined primitives and built-ins in one registry model

### 3.1.3 Cross-module resolution mechanism

Because Rust proc macros expand in isolation per item, one `#[module]` expansion cannot inspect another's definition.

The chosen resolution mechanism is:

1. Each `#[module]` expansion generates a struct with `Handles<C>` implementations for each relevant domain, and an inherent `fn new(...) -> Self` constructor whose parameters are exactly the module's scalar parameters in declaration order. A zero-scalar module therefore has `fn new() -> Self`.
2. When the expanding macro encounters a call to a name not in the built-in primitive registry, it treats the callee as an external module reference candidate.
3. The macro infers the output domains of the child call through bidirectional domain propagation (see spec.md 1.2.3), using the parent module's own return type annotation and primitive domain rules as anchors.
4. The generated code instantiates the callee's struct as a child field via `Callee::new(child_scalar_args...)` and calls `child.on::<C>(...)` for each relevant domain. Primitive fields continue to use their own zero-argument `new()`.

The generated struct carries child modules as fields, named by snake_case callee name plus a counter suffix (`alpha_0`, `alpha_1`). The same naming convention applies to primitive fields (`lag_0`, `hold_0`).

Cross-module input/output aggregation uses the same runtime forms as every other `Handles<C>` boundary: `()`, bare type, or flat tuple in domain-interface order. No per-call aggregation struct is introduced for child module calls.

```rust
// Parent beta calls alpha on Trade domain:
let z = self.alpha_0.on::<Trade>(trade);   // single output -> bare type
// for multi-output domains, generated code destructures the returned flat tuple directly
```

Callee struct name is derived by PascalCase conversion of the call-site name (`alpha` → `Alpha`). The user must import the callee's struct via standard `use` paths.

Callable resolution ownership is split by what the proc macro can decide conclusively:

- the proc macro never needs to read another macro's output
- calls that are provably non-callable from local macro context are rejected during callable resolution
- unresolved external-module candidates may still surface later as standard Rust trait-bound errors on `Handles<C>`
- the user imports external modules through ordinary `use` paths
- `#[diagnostic::on_unimplemented]` can be applied to `Handles<C>` to improve error messages

### 3.1.4 Arithmetic normalization

Binary arithmetic expressions `x + y`, `x - y`, `x * y`, `x / y` normalize into `CallInstance` nodes in the IR. Each arithmetic operator maps to a conceptual built-in callable (`add`, `sub`, `mul`, `div`) with:

- two input ports (lhs, rhs)
- one output port
- `LowerForm = InlineExpr`

The generated code emits inline Rust expressions (e.g. `lhs + rhs`) rather than method calls. The IR still models them as `CallInstance` nodes for uniform domain analysis and liveness computation.

Parenthesized sub-expressions like `(x + y) * w` produce a synthetic intermediate binding in the IR. The macro assigns internal names (e.g. `__expr_0`) to anonymous intermediate values; these names do not appear in user-facing output.

### 3.1.5 Generic parameter resolution

The proc macro must distinguish const generics from type generics in turbofish syntax. For example, `lag::<3>` passes a const, while `hold::<Trade>` passes a type.

The macro maintains a built-in primitive registry where each primitive declares the kind of each generic parameter:

```rust
// Conceptual registry entries:
// lag       -> generics: [Const(usize)]
// hold      -> generics: [Type]          // target domain
// window_sum -> generics: [Type]          // target domain
```

When parsing a call, the macro looks up the callee in this registry and interprets turbofish arguments according to the declared parameter kinds.

For calls to external modules, turbofish arguments are rejected in v0.1 because v0.1 module declarations do not support generic parameters.

### 3.1.6 Type handling

The macro does not perform type checking internally. It extracts type tokens from the surface syntax and passes them through to generated Rust code.

Specifically:

- `PortSummary.value_ty` in the compiler IR is an opaque token-level representation (e.g. a `TokenStream` fragment), not a resolved semantic type. It exists to carry type syntax through to code generation, not to support type inference or checking.
- type correctness is enforced by rustc after expansion, through trait bounds on generated structs and `Handles<C>` implementations
- any `T` satisfying the required bounds (`Default`, `Clone`, `Add`, `AddAssign`, etc.) is valid

### 3.2 Module-internal instance graph

The canonical module-internal representation should be instance-centric.

Conceptually:

```rust
ModuleGraph {
    inputs: [ModuleInput],
    instances: [CallInstance],
    exports: [ModuleExport],
}

CallInstance {
    instance_id: InstanceId,
    callee: CallableRef,
    input_bindings: [InputBinding],
    span: SpanId,
}

InputBinding {
    dst_port: PortId,
    src: SourceRef,
}

ModuleExport {
    output_index: OutputIndex,
    src: SourceRef,
}
```

Where:

- `ModuleInput` is a source available inside the module
- `CallInstance` is one primitive or module invocation
- `InputBinding` connects one callee input port to one source
- `SourceRef` is either a module input or a specific instance output port
- `ModuleExport` records which source is exported as each module output port

Even if future stream-valued ports span multiple atomic domains, the module graph still wires ports by source reference rather than by pre-flattening domains into separate graph nodes.

### 3.3 Binding model

Current intended binding semantics:

- Each module parameter becomes a module input source.
- `let x = call(...)` binds `x` to output port `0` of that call instance.
- `let (a, b, ...) = call(...)` binds names positionally to output ports of that call instance.
- The binding count must match the callable output arity exactly.
- A module return expression exports one or more `SourceRef`s in order.

This means multi-output syntax is a binding/export convenience, not a first-class tuple-value system inside core IR.

### 3.4 Edge view

The main representation should stay instance-centric, but the compiler may derive a port-level edge view for:

- reachability analysis
- diagnostics
- topological sorting
- domain projection

That derived edge view should not replace the canonical instance graph.

## 4. Domain Interfaces

For each callable definition and each atomic clock domain `C`, the compiler may expose a `DomainInterface<C>`.

This interface is not a full execution summary. It is only the direct boundary interface for `on::<C>`.

Conceptually:

```rust
DomainInterface<C> {
    input_ports: [PortId],
    output_ports: [PortId],
}
```

Key rules:

- `DomainInterface<C>` is sliced by atomic clock domain, not by domain set.
- The ports referenced inside `DomainInterface<C>` are stable callable-definition port ids.
- These port lists describe only the direct interface of `on::<C>`, not all internal execution dependencies.
- Rust `InputOf<C>::In` and `OutputOf<C>::Out` are later lowering projections of these port lists.
- the presence of `DomainInterface<C>` means the callable participates in atomic domain `C`
- a `DomainInterface<C>` must not be simultaneously empty on both `input_ports` and `output_ports`

For future multi-domain ports:

- one logical port remains one `PortId`
- the same `PortId` may appear in multiple `DomainInterface<C>` slices
- the port's value type remains uniform across its whole domain set
- membership of `C` in a port's domain set is tested through the canonical `DomainSet` representation

## 5. Domain Projection and Scheduling

The current scheduling rule is narrower than a full execution semantics, but it is now directionally fixed.

### 5.1 Semantic liveness

Per-domain pruning should be driven by semantic liveness, not by local output presence alone.

The guiding rule is:

- a node or port is semantically live only if it may contribute, directly or indirectly, to at least one observable module export

This includes cross-domain stateful updates.

Example:

- `hold::<Trade>(book)` must remain live on `Book` if its `Trade` output is live, even though its `Book`-domain interface emits no output

The compiler should therefore derive module-local liveness before per-domain projection.

Conceptually:

```rust
LiveSet {
    live_module_inputs: Set<PortId>,
    live_instance_inputs: Set<(InstanceId, PortId)>,
    live_instance_outputs: Set<(InstanceId, PortId)>,
    live_exports: Set<OutputIndex>,
}
```

Backward propagation rule:

1. seed liveness from all module exports
2. if export `k` is live and exports source `s`, mark `s` live
3. if instance output `(i, o)` is live, consult the callee summary of `i` and mark every input port in `output_dependencies[o]` as live on instance `i`
4. if instance input `(i, p)` is live and is bound to source `s`, mark `s` live
5. if a live source is a module input, mark that module input live
6. repeat to a fixed point

This is the semantic rule that decides what may be pruned. It is intentionally independent from later code-shape optimizations.

### 5.2 Projected domain graph

The compiler should derive a per-domain projection from the canonical module graph after semantic liveness is known.

Conceptually:

```rust
ProjectedDomainGraph {
    domain: AtomicDomain,
    live_module_inputs: [PortId],
    live_instances: [ProjectedInstance],
    live_exports: [ProjectedExport],
    edges: [ProjectedEdge],
}

ProjectedInstance {
    instance_id: InstanceId,
    input_ports: [PortId],
    output_ports: [PortId],
}

ProjectedEdge {
    src: SourceRef,
    dst_instance: InstanceId,
    dst_port: PortId,
}

ProjectedExport {
    output_index: OutputIndex,
    src: SourceRef,
}
```

Construction rule for atomic domain `C`:

1. include every live call instance whose callee summary contains `DomainInterface<C>`
2. for each included instance, keep only the live ports that also appear in the callee's `DomainInterface<C>`
3. keep only those bindings whose destination is one of those kept live input ports
4. treat a live binding source as `C`-visible only if it is:
   - a module input whose domain set contains `C`, or
   - an instance output whose producing port appears in that producer's `DomainInterface<C>.output_ports`
5. keep live module exports whose exported source is `C`-visible

This projection is intentionally syntax-local:

- semantic liveness has already decided what is required
- projection only slices the already-live graph by atomic domain
- it does not need child internals
- it is sufficient to derive a valid local dependency order for code generation

### 5.3 Domain handler relevance

A module should generate `Handles<C>` exactly when `ProjectedDomainGraph<C>` is non-empty in the semantic sense.

Concretely, `Handles<C>` is required if at least one of the following remains after liveness pruning:

- a live module input visible in `C`
- a live instance participating in `C`
- a live exported source visible in `C`

No `Handles<C>` should be generated for domains outside that set.

### 5.4 Scheduling rule

For a parent module and an atomic clock domain `C`:

1. derive semantic `LiveSet`
2. derive `ProjectedDomainGraph<C>`
3. topologically order `live_instances` by `edges`
4. generate the parent's `on::<C>` by evaluating those instance calls in order
5. assemble the domain-local outputs from `live_exports`

Additional execution rule:

- if a live instance participates in `C` only through interface inputs and has no `C`-local outputs, it must still be scheduled on `C`

This preserves cross-domain state transitions needed for future observable behavior.

Important non-rules:

- the parent does not inspect child internals while scheduling
- the parent does not add extra cross-domain ordering constraints beyond the local `C` projection
- state carried across domains is a property of child runtime state, not a reason to fuse all domains into one schedule
- later optimization may further simplify the already-live projected graph, but it must preserve semantic liveness

### 5.5 Module summary derivation

A composite module must derive its own `CallableSummary` from its internal graph and the summaries of its child instances.

In particular, the module's `output_dependencies` are computed by the same backward liveness logic:

1. seed from each module export port
2. walk backward through instance bindings
3. when crossing a child instance, expand through that child's `output_dependencies`
4. collect the module input ports that can affect each exported module output port

This gives parent modules enough information to preserve stateful cross-domain behavior without exposing child internals.

## 6. Lowering Categories

The current lowering categories are:

```rust
enum LowerForm {
    InlineExpr,
    PrimitiveField,
    InputNode,
}
```

Current interpretation:

- `InlineExpr`
  The value is emitted inline in generated handler logic.

- `PrimitiveField`
  The node lowers to stored runtime state on the generated module struct.

- `InputNode`
  The node comes from a module boundary input.

## 7. Runtime Protocol Target

Current code generation targets a per-domain runtime protocol:

```rust
trait InputOf<C> {
    type In;
}

trait OutputOf<C> {
    type Out;
}

trait Handles<C>: InputOf<C> + OutputOf<C> {
    fn on(&mut self, x: <Self as InputOf<C>>::In) -> <Self as OutputOf<C>>::Out;
}
```

The general direction is clear:

- each relevant domain gets domain-local input and output types
- generated modules implement `Handles<C>` only where semantically needed
- primitive runtimes and generated modules share this protocol surface

### 7.0 User-facing call convention

Each generated struct includes an inherent `on<C>` method that delegates to the trait implementation:

```rust
impl Alpha {
    pub fn on<C>(&mut self, input: <Self as InputOf<C>>::In) -> <Self as OutputOf<C>>::Out
    where
        Self: Handles<C>,
    {
        <Self as Handles<C>>::on(self, input)
    }
}
```

This lets users specify the domain via turbofish on the method itself:

```rust
let mut alpha = Alpha::new();

let z = alpha.on::<Trade>(1.5);
alpha.on::<Book>(2.0);
let w = alpha.on::<Timer1s>(());
```

When `InputOf<C>::In` is unique across all implemented domains, turbofish may be omitted and rustc infers the domain. When ambiguous (e.g. multiple domains with `In = f64`), turbofish is required.

The `Handles<C>` trait remains available for generic programming (e.g. writing functions generic over any module that handles a given domain).

### 7.1 Generated struct and namespace conventions

Each `#[module]` generates a primary struct. The struct name is determined by:

- `#[module(name = "AlphaFactor")]` — uses the provided name verbatim
- `#[module]` without `name` — PascalCase conversion of the function name (e.g. `fn alpha` → `struct Alpha`, `fn order_router` → `struct OrderRouter`)

The generated struct and all associated items (trait impls) are placed inside a private module to avoid name collisions with user code:

```rust
// For #[module] fn alpha(...)
mod __chronoweave_alpha {
    pub struct Alpha { ... }
    // ... trait impls ...
}
pub use __chronoweave_alpha::Alpha;
```

The private module name uses a `__chronoweave_` prefix to minimize collision risk. Only the primary struct is re-exported at the original scope.

The struct is public if the original function was `pub fn`, otherwise it inherits the original visibility token verbatim (including `pub(crate)`, `pub(super)`, etc.).

The primary struct carries:

- one field per `PrimitiveField`-lowered call instance (stateful primitives)
- one field per child module instance (hierarchical composition)
- no fields for `InlineExpr` or `InputNode` nodes

Field naming: snake_case callee name plus counter suffix (`lag_0`, `hold_0`, `alpha_0`).

Construction: the generated struct has an inherent `fn new(...) -> Self` whose parameters are the module's scalar parameters in declaration order. The constructor stores those scalars on `Self`, initializes primitive fields with `Primitive::new()`, and initializes child modules with `Child::new(child_scalar_args...)`. If the module has no scalar parameters, this reduces to `fn new() -> Self`.

### 7.2 Aggregation form

Per-domain runtime aggregation uses Rust tuple-like forms.

For any ordered list of direct interface ports on atomic domain `C`:

- arity `0` lowers to `()`
- arity `1` lowers to the bare port value type
- arity `N >= 2` lowers to a flat Rust tuple in interface order

This rule applies to both `InputOf<C>::In` and `OutputOf<C>::Out`.

This keeps the runtime interface minimal and makes cross-module composition straightforward: callers directly pass values or tuples without any generated per-call aggregation structs.

### 7.3 Aggregation ordering

The ordering rule must be stable and syntax-derived.

For generated modules:

- `InputOf<C>::In` follows the module input-port order restricted to ports present in the module's `DomainInterface<C>.input_ports`
- `OutputOf<C>::Out` follows the module output-port order restricted to ports present in the module's `DomainInterface<C>.output_ports`

For child callable invocation inside generated module code:

- child input aggregation follows that child's `DomainInterface<C>.input_ports` order
- child output destructuring follows that child's `DomainInterface<C>.output_ports` order and uses the same `() / bare / flat tuple` rule as `OutputOf<C>::Out`

### 7.4 Zero-port domains

- if a relevant domain `C` has no direct module inputs, then `InputOf<C>::In = ()`
- if a relevant domain `C` has no direct exported outputs, then `OutputOf<C>::Out = ()`

This is especially important for stateful cross-domain primitives:

- a module may need `Handles<C>` with `In = ()` in order to schedule live child state transitions on `C`
- a module may need `Handles<C>` with `Out = ()` when `C` only updates state needed by another domain

### 7.5 Examples

If a module `Alpha` has direct `Trade`-domain input `trade: f64` and one `Trade`-domain export `z: f64`:

```rust
impl InputOf<Trade> for Alpha {
    type In = f64;
}

impl OutputOf<Trade> for Alpha {
    type Out = f64;
}
```

If a relevant domain `Book` has input `book: f64` but no direct boundary outputs:

```rust
impl InputOf<Book> for Alpha {
    type In = f64;
}

impl OutputOf<Book> for Alpha {
    type Out = ();
}
```

## 8. v0.1 Implementation Notes

### 8.1 Source spans and diagnostic attachment

Compiler stages own errors as follows:

- surface-subset validation owns unsupported Rust syntax inside `#[module]`
- normalization owns malformed sugar rewrites that fail before graph construction
- callable resolution owns callees that the macro can conclusively classify as unresolved or non-callable from local context
- binding validation owns output-arity mismatches in `let` and return forms
- type/domain inference owns primitive/operator contract failures
- graph validation owns DAG and semantic-structure violations
- lowering validation owns remaining v0.1 implementation-boundary failures

Source provenance rules:

- every normalized callable application must keep an originating source span
- `CallInstance.span` is the primary span for call-level diagnostics
- module inputs and exports retain declaration/return provenance
- projected domain edges do not need independent user-facing spans if their endpoints retain provenance

### 8.2 Module-call preservation

Module calls are preserved as first-class instance nodes. Generated code uses hierarchical `struct` composition (child module instances as fields). v0.1 does not inline or flatten child modules.

### 8.3 Recursion detection

Recursive module calls are forbidden in v0.1. The macro detects self-recursion by comparing the callee name against the current module name during expansion. Mutual recursion across modules is not detected by the macro; it will manifest as a rustc type-size error or infinite struct nesting.

## 9. Future Open Questions

These are v2+ concerns that do not block v0.1 implementation:

- how future multi-domain ports project into per-atomic-domain interfaces without over-duplication
- whether later optimization wants a second, more aggressive pruning pass after semantic liveness
- the exact phase boundaries for module-call inlining, if any

## Appendix A: Complete Generated Code Walkthrough

This section traces the canonical `alpha` example through the full compilation pipeline to validate spec consistency.

### Input

```rust
use chronoweave::*;

struct Trade;
struct Book;
struct Timer1s;

#[module]
fn alpha(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Trade>, Stream<f64, Timer1s>) {
    let x = lag::<3>(trade);
    let y = hold::<Trade>(book);
    let z = x + y;
    let w = window_sum::<Timer1s>(z);
    (z, w)
}
```

### Domain analysis

| Node | Kind | Input domains | Output domain | Active domains |
|------|------|--------------|---------------|----------------|
| `trade` | InputParam | — | Trade | {Trade} |
| `book` | InputParam | — | Book | {Book} |
| `timer` | InputParam | — | Timer1s | {Timer1s} |
| `x = lag::<3>(trade)` | PrimitiveField | {Trade} | Trade | {Trade} |
| `y = hold::<Trade>(book)` | PrimitiveField | {Book} | Trade | {Book, Trade} |
| `z = x + y` | InlineExpr | {Trade} | Trade | {Trade} |
| `w = window_sum::<Timer1s>(z)` | PrimitiveField | {Trade} | Timer1s | {Trade, Timer1s} |

Module-level domain interfaces:

| Domain | Module inputs | Module exports | Internal schedule |
|--------|-------------|----------------|-------------------|
| Trade | trade: f64 | z: f64 | lag_0.on(trade) → x; hold_0.on(()) → y; z = x + y; window_sum_0.on(z); emit z |
| Book | book: f64 | (none) | hold_0.on(book) |
| Timer1s | timer: () | w: f64 | w = window_sum_0.on(()); emit w |

### Generated output (expected)

```rust
mod __chronoweave_alpha {
    use super::*;

    pub struct Alpha {
        lag_0: Lag<Trade, f64, 3>,
        hold_0: Hold<Book, Trade, f64>,
        window_sum_0: WindowSum<Trade, Timer1s, f64>,
    }

    impl Alpha {
        pub fn new() -> Self {
            Self {
                lag_0: Lag::new(),
                hold_0: Hold::new(),
                window_sum_0: WindowSum::new(),
            }
        }

        pub fn on<C>(&mut self, input: <Self as InputOf<C>>::In) -> <Self as OutputOf<C>>::Out
        where
            Self: Handles<C>,
        {
            <Self as Handles<C>>::on(self, input)
        }
    }

    // --- Trade domain ---
    // InputOf<Trade>::In = f64        (single input: trade)
    // OutputOf<Trade>::Out = f64      (single export: z)

    impl InputOf<Trade> for Alpha {
        type In = f64;
    }

    impl OutputOf<Trade> for Alpha {
        type Out = f64;
    }

    impl Handles<Trade> for Alpha {
        fn on(&mut self, trade: f64) -> f64 {
            let x = self.lag_0.on(trade);
            let y = self.hold_0.on(());       // Hold<Book,Trade>: Handles<Trade> In=(), Out=f64
            let z = x + y;
            self.window_sum_0.on(z);          // WindowSum<Trade,Timer1s>: Handles<Trade> In=f64, Out=()
            z
        }
    }

    // --- Book domain ---
    // InputOf<Book>::In = f64         (single input: book)
    // OutputOf<Book>::Out = ()        (no exports on Book)

    impl InputOf<Book> for Alpha {
        type In = f64;
    }

    impl OutputOf<Book> for Alpha {
        type Out = ();
    }

    impl Handles<Book> for Alpha {
        fn on(&mut self, book: f64) {
            self.hold_0.on(book);             // Hold<Book,Trade>: Handles<Book> In=f64, Out=()
        }
    }

    // --- Timer1s domain ---
    // InputOf<Timer1s>::In = ()       (single input: timer)
    // OutputOf<Timer1s>::Out = f64    (single export: w)

    impl InputOf<Timer1s> for Alpha {
        type In = ();
    }

    impl OutputOf<Timer1s> for Alpha {
        type Out = f64;
    }

    impl Handles<Timer1s> for Alpha {
        fn on(&mut self, _timer: ()) -> f64 {
            self.window_sum_0.on(())          // WindowSum<Trade,Timer1s>: Handles<Timer1s> In=(), Out=f64
        }
    }
}

pub use __chronoweave_alpha::Alpha;
```

### Validation checklist

- Trade handler: `lag_0` and `hold_0` are called before `z = x + y` (topological order ✓)
- Trade handler: `window_sum_0.on(z)` accumulates state but does not produce Trade output (cross-domain state ✓)
- Book handler: only `hold_0.on(book)` — stores value for Trade domain to read (semantic liveness ✓)
- Timer1s handler: only `window_sum_0.on(())` — emits and resets (tumbling window ✓)
- `timer` input param participates in Timer1s handler even though it carries `()` (relevant-domain ✓)
- No `Handles<C>` for any domain other than Trade, Book, Timer1s (pruning ✓)

### User-facing usage

```rust
let mut alpha = Alpha::new();

// Drive events by domain:
let z = alpha.on::<Trade>(1.5);     // returns f64 (z output)
alpha.on::<Book>(2.0);              // returns () (no Book exports)
let w = alpha.on::<Timer1s>(());    // returns f64 (w output)
```
