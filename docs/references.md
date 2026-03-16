# Comparative References

This document records external systems whose design ideas are close enough to chronoweave to be useful. The goal is not to imitate their surface syntax. The goal is to reduce bespoke design work by reusing proven architectural moves.

## Selection Criteria

A reference is useful to chronoweave when it helps with at least one of these:

- multi-clock or domain-sensitive stream semantics
- hierarchical callable or module composition
- progressive lowering from ergonomic surface syntax to a smaller semantic core
- host-language-embedded DSL design
- compile-time port wiring rather than runtime stream objects

## Primary References

### 1. Lustre / Lucid Synchrone / Zélus

These synchronous languages are the closest references for chronoweave's domain semantics.

What they validate:

- a stream can have a statically meaningful clock or presence condition
- a node can react on multiple clocks without collapsing into a single global "input/output domain" story
- compilation can preserve high-level synchronous meaning while lowering to imperative state machines

What chronoweave should borrow:

- treat domain participation as a semantic property of stream presence, not as a special case of "input port" versus "output port"
- define per-atomic-domain callable behavior explicitly
- keep multi-domain support compatible with a future clock calculus instead of baking singleton assumptions too deeply into IR

What chronoweave should not borrow directly:

- their dedicated syntax
- their full synchronous language surface, including control constructs that chronoweave does not want in v0.1

## 2. Faust

Faust is useful because it treats signal processing as composition of typed boxes with fixed arity and well-defined wiring behavior.

What it validates:

- the semantic core of a dataflow DSL can be a composition algebra over ports and arities
- rich surface operators can still converge to a smaller canonical graph language
- the compiler should reason about interface shape separately from surface syntax convenience

What chronoweave should borrow:

- make callable application plus port wiring the semantic center of the language
- treat operator sugar and method-style sugar as normalization steps, not as core semantics
- keep multi-output syntax as interface arity, not as a general tuple-value runtime model

## 3. Chisel and Clash

These host-language-embedded hardware DSLs are strong references for hierarchy, elaboration, and typed domains.

What they validate:

- a host-language DSL can still elaborate into a dedicated instance graph
- modules and primitives can share a mostly uniform user-facing composition model
- hierarchy does not need to be flattened immediately in order to be compiled effectively
- clock domains can remain explicit static types instead of runtime tags

What chronoweave should borrow:

- preserve `ModuleCall` as a first-class IR node and compile through summaries rather than early flattening
- keep ports and instances explicit in compiler IR even if user syntax looks expression-oriented
- make user-defined primitives declaration-driven instead of hardcoding all valid callees in the parser

## 4. Halide

Halide is not a reactive system, but it is one of the clearest examples of a staged DSL whose surface language should not be confused with its lowering forms.

What it validates:

- a DSL can stay ergonomic while still exposing a sharp separation between semantic IR and later lowering or scheduling IR
- code generation becomes much easier once the compiler commits to explicit stage boundaries

What chronoweave should borrow:

- keep "canonical callable IR" separate from "lowering IR"
- avoid letting runtime aggregation details leak back into the semantic layer
- document which surface constructs must disappear by each compilation stage

## 5. Lean Elaboration

Lean is not a dataflow language, but its parser-to-macro-to-elaboration pipeline is a strong reference for embedded language architecture.

What it validates:

- a language can support rich surface syntax while keeping a much smaller core elaborated form
- it is worth documenting the contract between parser output, macro expansion, and the later semantic phases

What chronoweave should borrow:

- make normalization phases explicit and intentionally ordered
- treat some user-facing forms as purely elaborative sugar
- specify which errors belong to parsing, name resolution, graph construction, and lowering respectively

## Secondary References

### StreamIt

Useful for hierarchical stream-graph composition and schedule derivation. Less useful as a direct semantic template because chronoweave is not trying to expose a standalone language or the same execution model.

### Modelica

Useful as a reminder that a hierarchical connection model and a lowered flat implementation are different concerns. Less directly applicable because chronoweave is causal and directional.

## Immediate Design Guidance

The current chronoweave design can adopt these principles with relatively low risk:

1. The canonical semantic core should be callable instances plus port wiring, not arbitrary Rust expression trees.
2. Surface syntax should normalize progressively until only canonical callable forms remain.
3. Parent modules should consume child callable summaries, not child internals.
4. Domain behavior should be described per atomic domain through direct callable interfaces.
5. Semantic IR and lowering IR should stay separate, even if v0.1 code generation is simple.
6. Primitive resolution should be declaration-driven so built-ins and user-defined primitives can fit one model.

## Source Links

- Zélus: <https://zelus.di.ens.fr/>
- Lucid Synchrone manual: <https://www.di.ens.fr/~pouzet/lucid-synchrone/manual_html/manual031.html>
- Faust syntax manual: <https://faustdoc.grame.fr/manual/syntax/>
- Chisel explanations: <https://www.chisel-lang.org/docs/explanations/modules>
- Clash docs: <https://clash-lang.readthedocs.io/en/v1.6.5/developing-hardware/prelude.html>
- Halide tutorial: <https://halide-lang.org/tutorials/tutorial_lesson_01_basics.html>
- Lean elaboration reference: <https://lean-lang.org/doc/reference/latest/Notations-and-Macros/Elaborators/>
