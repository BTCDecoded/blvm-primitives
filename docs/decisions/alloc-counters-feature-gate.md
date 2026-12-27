# alloc-counters-feature-gate

Status: current
Symbols: `alloc-counters`; `SBS_SHARED_LIVE`; `SBS_SHARED_TOTAL`; `SharedByteString::from_bytes`

## Choice

`SBS_SHARED_LIVE` and `SBS_SHARED_TOTAL` change only when the `alloc-counters` feature is on. Default features leave that flag off. `production` does not enable it.

## Because

Live `from_bytes`, `SharedRepr` `Clone`, and `Drop` wrap the counter updates in `#[cfg(feature = "alloc-counters")]`. The statics themselves always exist. `Cargo.toml` lists `default = []` and `alloc-counters = []`. The `production` feature enables `smallvec` and `rustc-hash` only. The test `alloc_counters_feature_gate` expects a 36-byte script to leave both counters unchanged when the feature is off, and to bump live by 2 and total by 1 when it is on. Node default features also leave `alloc-counters` off. A watchdog can still load the statics; without the feature those loads stay at the start value.

A later agent that enabled the counters in `production` would put atomic updates on the shared-script hot path. A later agent that removed the statics would break callers that load them even when the feature is off.

## Rejected

Enabling `alloc-counters` from `default` or `production`. Updating the counters on every build. Removing `SBS_SHARED_LIVE` and `SBS_SHARED_TOTAL`.

## Falsify

A default or `production` build without `alloc-counters` changes `SBS_SHARED_LIVE` when a 36-byte `SharedByteString` is created, or the statics are removed.

## Anchors

`alloc-counters` in `Cargo.toml`.
`SBS_SHARED_LIVE`, `SBS_SHARED_TOTAL`, `from_bytes`, `Clone`, and `Drop` in `src/types.rs`.
Test `alloc_counters_feature_gate` in `src/types.rs`.
