# chronoweave Overview

chronoweave is a Rust library for expressing event-driven quantitative computations as a macro-embedded DSL and compiling them into Rust state machines.

This document is the project overview, not the full specification. It explains what chronoweave is trying to achieve, the current conceptual model, and where the normative details live.

## Project Goal

chronoweave aims to let users write concise multi-domain stream computations in Rust-like syntax and compile them into predictable Rust code built around domain-specific event handlers.

The intended experience is:

1. Write a `#[module]` function over `Stream<T, C>` values.
2. Parse the function body into a compiler-friendly graph representation.
3. Infer callable interfaces, domain participation, and lowering shape.
4. Generate Rust structs and per-domain runtime trait implementations.

The current canonical example is [examples/usage.rs](../examples/usage.rs):

```rust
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

## Conceptual Layers

chronoweave currently has four conceptual layers:

1. DSL surface
   Users write `#[module]` functions in a constrained Rust subset.

2. Language semantics
   `Stream<T, D>`, atomic clock domains, domain sets, callables, ports, per-domain interfaces, and unsupported constructs must have a precise meaning.

3. Compiler internals
   The macro frontend builds a hierarchical callable graph, resolves names, and performs domain/type analysis before code generation.

4. Runtime protocol
   Generated modules and primitive runtimes expose domain-local behavior through `InputOf<C>`, `OutputOf<C>`, and `Handles<C>`.

## Progressive Normalization

chronoweave should be understood as a progressively normalizing system rather than as a direct AST-to-code translation.

The current intended convergence path is:

1. User Surface
   Rust-like DSL syntax such as operators, destructuring, and tuple-style return syntax.

2. Desugared Surface
   Surface sugar is rewritten into a smaller set of callable-application forms.

3. Canonical Callable IR
   The module is represented as call instances, source references, port bindings, and exports.

4. Callable Summary
   Each callable definition exposes recursive summary information to its parents.

5. Lowering IR
   Per-domain interfaces and schedules are mapped to Rust-oriented code generation plans.

6. Rust Output
   Final structs and `Handles<C>`-based implementations are emitted.

The important design rule is that upper layers may admit multiple equivalent surface forms, while lower layers must converge to a single canonical representation.

This staged architecture is now deliberate rather than provisional. It is the main device that lets chronoweave stay Rust-like at the surface without forcing the compiler to treat Rust syntax as its semantic core.

## Current Terminology

- `Stream<T, D>`
  A static DSL value representing a typed expression whose reactions are associated with domain set `D`. In v0.1, `D` is restricted to a singleton atomic-domain set.

- Atomic clock domain
  A static type-level domain such as `Trade`, `Book`, or `Timer1s`.

- Domain set
  A set of atomic clock domains associated with a stream-valued port. v0.1 keeps this set to one atomic domain, but the architecture should not assume that restriction is permanent.

- Callable
  A primitive operator or composite module that can be invoked inside `#[module]`. The user-facing syntax stays uniform even when the implementation kind differs.

- Port
  A callable input or output slot. chronoweave models module wiring as connections between ports rather than as tuple-valued expression passing.

- Domain interface
  The direct boundary interface a callable exposes on one atomic clock domain. It tells callers which callable ports participate in `on::<C>`, but does not expose the callable's internal execution strategy.

## Documentation Map

- [docs/spec.md](./spec.md)
  Normative language-facing rules: syntax subset, call model, semantic invariants, primitive contracts, and MVP boundaries.

- [docs/compiler.md](./compiler.md)
  Compiler-facing design: callable definitions, instance graphs, domain interfaces, lowering direction, and known compiler gaps.

- [docs/references.md](./references.md)
  Comparative notes from conceptually similar systems and the design principles chronoweave can borrow from them.

- [docs/decisions.md](./decisions.md)
  Closed architecture decisions and v0.1 scope exclusions.

- [docs/testing.md](./testing.md)
  Canonical validation strategy, factor-corpus policy, and synthetic quantitative fixtures.

## Current Status

chronoweave v0.1 core architecture is closed and ready for implementation.

The architecture is now intentionally moving toward a hierarchical callable graph:

- primitive calls and module calls are both callable instances
- module internals are modeled as instance wiring plus exported output ports
- multi-output syntax exists only to make wiring ergonomic; it is not intended to introduce a first-class tuple-value system
- domain interfaces are defined per atomic clock domain even if future stream ports span multiple atomic domains
- parent modules are intended to reason from child summaries rather than from flattened child internals

The main remaining open risks are:

- the exact runtime and lowering consequences once one logical port participates in multiple atomic domains

## Validation Direction

chronoweave now treats quantitative factor translation as a primary regression target rather than as example-only material.

The canonical test direction is:

- register every Alpha101 and Alpha191 factor ID in a factor corpus
- drive supported cases with stable synthetic `Bar1d`, `Trade`, and `DayClose` fixtures
- keep unsupported cases visible as registry entries until the required DSL/runtime features are implemented
