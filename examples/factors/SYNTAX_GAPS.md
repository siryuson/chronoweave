# Syntax Gaps Found While Translating Public Factors

The current DSL is already good at:

- single-stream lag chains
- arithmetic composition
- domain transfer with `hold::<To>`
- tumbling cross-domain aggregation with `window_sum::<To>`
- multi-output export when the factor naturally has both local and aggregated outputs

The main blockers for direct translation are:

## 1. No scalar literals

This blocks:

- epsilon guards such as `+ 1e-12` or `+ 0.001`
- normalized returns such as `x / lag(x) - 1`
- weighted combinations with explicit coefficients
- threshold-driven formulas

## 2. No comparison or conditional expressions

This blocks a large share of Alpha101 and Alpha191:

- ternary logic
- `if`-style branch factors
- sign-switching rules
- count-up / count-down indicators based on boolean windows

## 3. No same-domain rolling primitives

Missing primitives such as:

- `ts_sum` or same-domain rolling sum
- `mean`
- `std`
- `min` / `max`
- `ts_rank`
- `corr`
- `argmin` / `argmax`

Without these, most original formulas cannot be written directly.

## 4. No unary math helpers

Missing helpers such as:

- `abs`
- `log`
- `sign`
- `pow`

These appear repeatedly in Alpha101 and Alpha191.

## 5. No cross-sectional operators

Missing operators such as:

- cross-sectional `rank`
- `scale`
- industry neutralization

This blocks most of the classic WorldQuant-style cross-sectional alphas.

## 6. No rolling window mode choice

`window_sum::<To>` is useful, but it is a tumbling cross-domain aggregator. Public factor libraries often need:

- rolling same-domain windows
- overlapping windows
- explicit window alignment rules

## 7. Design Follow-Ups Suggested By These Examples

- add scalar literal support first
- add unary math primitives next
- add same-domain rolling primitives before cross-sectional ones
- add comparison and branch expressions only after the callable model for boolean streams is clear
