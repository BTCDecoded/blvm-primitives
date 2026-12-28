# rustc-hash-pin-2-1-1

Status: current
Symbols: `rustc-hash`; `FxHashMap`; `UtxoSet`; `production`

## Choice

Optional `rustc-hash` is pinned to `=2.1.1`. The `production` feature enables that crate. Production `UtxoSet` is `FxHashMap`.

## Because

Live `Cargo.toml` sets `rustc-hash = { version = "=2.1.1", optional = true }` and `production = ["smallvec", "rustc-hash"]`. `Cargo.lock` resolves rustc-hash 2.1.1. Under `production`, `src/types.rs` imports `rustc_hash::FxHashMap` and `UtxoSet` is `FxHashMap<OutPoint, Arc<UTXO>>`. `utxo-set-stores-arc` records the map value type and the production hasher choice. This record is the exact crate pin. Node also pins `rustc-hash` to `=2.1.1`.

A later agent that changed the requirement to `2.1` or `^2.1` would let a newer 2.1 patch resolve. A later agent that made `rustc-hash` non-optional would pull it into non-production builds that currently use `std::collections::HashMap`.

## Rejected

A caret range for `rustc-hash`. Enabling `rustc-hash` without the `production` feature. Dropping the pin while production `UtxoSet` still names `FxHashMap`.

## Falsify

`rustc-hash` is no longer `=2.1.1`, `production` no longer enables `rustc-hash`, or a production build's `UtxoSet` is not `FxHashMap`.

## Anchors

The `rustc-hash` line and the `production` feature in `Cargo.toml`.
`UtxoSet` in `src/types.rs`.
