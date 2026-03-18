# Index

## Categories

- `momentum_trend/`
  Trend continuation, delayed strength, and acceleration signals.
- `reversal_mean_reversion/`
  Short-horizon snapback and pullback signals.
- `volatility_range/`
  Range expansion, close location, and intrabar amplitude signals.
- `volume_liquidity/`
  Activity, turnover, and accumulated flow signals.
- `price_volume_interaction/`
  Price change combined with volume or VWAP information.
- `bar_structure/`
  Candlestick geometry and open-high-low-close relationships.

## Source Notes

- `Alpha101` and `Alpha191` completeness is now tracked by the factor registry and tests, not by this directory alone.
- Many current `Alpha101` and `Alpha191` files are still family-inspired because the DSL/runtime expansion is in progress.
- `Alpha158` includes several exact or near-exact translations because its public feature set contains more raw-ratio style features.

## Representative Exactness

- `bar_structure/alpha158.rs`: mostly `exact` or `subset`
- `volatility_range/alpha158.rs`: mostly `exact` or `subset`
- `bar_structure/alpha101.rs`: includes `alpha101_101_subset`
- most `Alpha101` and `Alpha191` files: mostly `adapted`
