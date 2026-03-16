# chronoweave

A high-performance, general-purpose event-driven computation framework for Rust.

chronoweave lets you write multi-domain stream computations as ordinary Rust functions and compiles them into predictable, zero-overhead state machines with per-domain event handlers. While its initial use case is quantitative factor computation, the framework is designed to be domain-agnostic.

The project is currently specification-first. The v0.1 architecture is documented and ready for implementation, but the library is not yet feature-complete or production-ready.

## Design Goals

- stay close to ordinary Rust function syntax
- keep the semantic core small and explicit
- compile DSL modules into predictable per-domain Rust handlers
- preserve hierarchy instead of flattening everything too early
- support future multi-domain streams without rebuilding the core model
- target zero-overhead abstractions suitable for latency-sensitive workloads

## Example

The current canonical example is [examples/usage.rs](./examples/usage.rs):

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

## Current Architecture

The current design is built around these decisions:

- primitive calls and module calls are unified as DSL callables
- the semantic core is call instances plus port wiring, not general Rust expression trees
- multi-output syntax is only wiring sugar
- parent modules reason through child summaries rather than child internals
- per-domain lowering is derived by semantic liveness and atomic-domain projection
- runtime handler surfaces use tuple-like aggregation: `()`, bare type, or flat tuple

## Documentation

- [docs/overview.md](./docs/overview.md): project overview and concept map
- [docs/spec.md](./docs/spec.md): language-facing rules and primitive contracts
- [docs/compiler.md](./docs/compiler.md): compiler architecture, IR shape, and lowering model
- [docs/references.md](./docs/references.md): comparable systems and borrowed design principles

## v0.1 Boundaries

The current v0.1 explicitly excludes:

- feedback loops
- conditional graph nodes
- dynamic graph structure
- runtime domain selection
- multi-output primitive nodes
- a standalone CLI or external compiler frontend
- polished compiler-grade diagnostics

It also keeps stream-valued ports restricted to singleton domain sets, while preserving a core model that can grow into multi-domain streams later.

## Status

What is already closed:

- callable resolution model
- hierarchical callable summaries
- semantic liveness and per-domain projection
- canonical `DomainSet` representation
- runtime aggregation rules
- built-in primitive semantics for `lag`, `hold`, and `window_sum`
- error ownership and minimum source-span guarantees

What remains future-oriented:

- richer multi-domain stream behavior
- implementation details and validation
- public API polish and examples

## Near-Term Work

- implement the documented v0.1 core architecture
- expand examples and public-facing documentation
