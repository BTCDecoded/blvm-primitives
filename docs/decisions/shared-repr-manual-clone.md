# shared-repr-manual-clone

Status: current
Symbols: `SharedRepr`; `Clone`; `SBS_SHARED_LIVE`; `SBS_SHARED_TOTAL`

## Choice

`SharedRepr` implements `Clone` by hand. A `Shared` clone increments `SBS_SHARED_LIVE` when `alloc-counters` is on. `SBS_SHARED_TOTAL` counts `from_bytes` allocations only, not clones.

## Because

Live `Clone` for `SharedRepr` copies an inline value and, for `Shared`, calls `Arc::clone` and `SBS_SHARED_LIVE.fetch_add(1)` under `alloc-counters`. `Drop` decrements `SBS_SHARED_LIVE` for a `Shared` value under the same feature. `from_bytes` increments both `SBS_SHARED_LIVE` and `SBS_SHARED_TOTAL` when it allocates a new `Arc`. A derived `Clone` would still `Arc::clone`, but it would skip the live increment, so a clone-then-drop pair would drive the live count down. `SharedByteString` derives `Clone` and relies on this `SharedRepr` impl. The test `alloc_counters_feature_gate` clones a 36-byte script and, with `alloc-counters`, expects live + 2 and total + 1.

A later agent that derived `Clone` on `SharedRepr` would desynchronize `SBS_SHARED_LIVE` from the live `Shared` count. A later agent that incremented `SBS_SHARED_TOTAL` on clone would count clones as new heap allocations.

## Rejected

`#[derive(Clone)]` on `SharedRepr`. Incrementing `SBS_SHARED_TOTAL` on clone. Skipping the live increment because `Arc::clone` does not allocate.

## Falsify

With `alloc-counters`, cloning a `Shared` `SharedByteString` leaves `SBS_SHARED_LIVE` unchanged, or `SBS_SHARED_TOTAL` increases on that clone.

## Anchors

`SharedRepr` `Clone` and `Drop`, `SharedByteString::from_bytes`, `SBS_SHARED_LIVE`, and `SBS_SHARED_TOTAL` in `src/types.rs`.
Test `alloc_counters_feature_gate` in the same file.
