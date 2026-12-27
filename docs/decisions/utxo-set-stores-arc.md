# utxo-set-stores-arc

Status: current
Symbols: `UtxoSet`; `utxo_set_insert`; `utxo_set_with_capacity`

## Choice

`UtxoSet` maps `OutPoint` to `Arc<UTXO>`. Production builds use `FxHashMap`. Other builds use `HashMap`. Insert wraps a `UTXO` in a new `Arc`.

## Because

Live `UtxoSet` is `FxHashMap<OutPoint, Arc<UTXO>>` under `production` and `HashMap<OutPoint, Arc<UTXO>>` otherwise. `utxo_set_insert` does `Arc::new(u)`. Cloning a map entry clones the `Arc`, not the `UTXO` body. `utxo_set_with_capacity` preallocates the chosen map. Consensus IBD paths copy UTXO map entries while applying a block; storing `UTXO` by value would clone `script_pubkey` on every copy. `shared-byte-inline-cap-35` records the inline script cap; this record is the map value type.

A later agent that stored `UTXO` by value would clone scripts on every map copy. A later agent that dropped `FxHashMap` in production would keep `Arc` but lose the faster hasher.

## Rejected

`HashMap<OutPoint, UTXO>` or `FxHashMap<OutPoint, UTXO>`. Inserting without wrapping in `Arc`. Using `HashMap` in production while `production` is enabled.

## Falsify

`UtxoSet` no longer stores `Arc<UTXO>`, or a production build's `UtxoSet` is not `FxHashMap`.

## Anchors

`UtxoSet`, `utxo_set_insert`, and `utxo_set_with_capacity` in `src/types.rs`.
`UTXO` in the same file.
