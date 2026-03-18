# Public Factor Examples

This directory groups public-factor examples by signal type rather than by source family.

Current source families:

- Alpha101
- Alpha191
- Alpha158

Each example carries an `exactness` comment:

- `exact`: the chronoweave expression matches the public formula or feature exactly
- `subset`: the core algebra matches, but unsupported syntax forces small omissions
- `adapted`: the example preserves the factor idea using only the current DSL subset

These files are intentionally example-heavy and syntax-constrained. They remain useful as translation sketches and surface pressure tests, but they are not the canonical statement of factor-corpus completeness.

Completeness now belongs to the automated factor registry and test corpus described in [docs/testing.md](../../docs/testing.md).
