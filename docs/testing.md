# Quant Validation Strategy

This document defines the canonical quantitative validation corpus for chronoweave.

## Goal

chronoweave uses public quantitative factor families as a long-horizon regression target.

The canonical validation families are:

- Alpha101
- Alpha191

The project should eventually represent every factor ID from both families in the automated test corpus.

## Registry-First Policy

The validation corpus is maintained in two layers:

1. A factor registry that lists every Alpha101 and Alpha191 factor ID.
2. Executable tests for the subset that the current DSL/runtime can express correctly.

Each registered factor entry must carry a status:

- `exact`: the implemented chronoweave expression matches the published formula
- `subset`: the core expression is implemented, but a documented omission remains
- `adapted`: the test preserves the factor intent but not the exact public formula
- `blocked`: the factor is registered but cannot yet run because required DSL/runtime features or formula transcription are still missing

This keeps the project honest about corpus completeness without forcing the repository into a permanently failing state.

## Canonical Test Domains

The default quantitative test domains are:

- `Bar1d`: daily OHLCV-style bar inputs
- `Trade`: point-in-time trade prints
- `DayClose`: end-of-day flush/aggregation trigger

Additional domains may be introduced for new test families, but these three domains form the baseline corpus fixture for v0.x.

## Canonical Synthetic Fixtures

The repository should maintain stable synthetic fixtures that are easy to reason about by hand:

- a daily bar series with `open`, `high`, `low`, `close`, `vwap`, and `volume`
- a trade-event tape with `price` and `size`
- an event schedule that inserts `DayClose` boundaries for cross-domain aggregation tests

These fixtures are not meant to model market realism perfectly. Their job is to make factor semantics deterministic, debuggable, and comparable across implementations.

## Test Activation Rules

- Registered `blocked` factors remain visible in the registry but are not required to run as green tests yet.
- Runnable factors must execute against the canonical synthetic fixtures unless a factor explicitly needs a specialized fixture.
- When new DSL/runtime features land, blocked registry entries should be promoted into executable tests as part of the same implementation wave whenever practical.

## Relationship to Examples

Files under `examples/factors/` are illustrative source material and staging ground for translations, but they are not the canonical statement of validation completeness.

Validation completeness is defined by the automated test corpus and registry, not by the example directory.
