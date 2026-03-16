# Architecture Decisions

This document records the closed design decisions for chronoweave v1. These are normative — implementation must follow them.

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

A built-in primitive registry declares each generic parameter as const or type. The macro looks up the callee to interpret turbofish arguments. Turbofish on module calls is rejected in v1.

### Primitive struct generics

Domain parameters come first, then value type, then const generics:

- `Lag<C, T, N>`
- `Hold<From, To, T>`
- `WindowSum<From, To, T>`

## v1 Scope Exclusions

The following are explicitly deferred beyond v1:

- feedback loops
- conditional branch graph nodes
- dynamic graph structure
- runtime domain selection
- `return` statements (only tail expressions)
- unary negation (`-x`)
- literal constants in expressions
- non-`Stream<T, D>` parameters
- user-defined primitive declarations (`#[primitive]`)
- method calls and `.map`-style scalar lifting
- polished compiler-grade diagnostics
