# serde-pin-1-0-228

Status: current
Symbols: `serde`; `SharedByteString`; `UTXO`

## Choice

This crate depends on `serde` `=1.0.228` with the `derive` feature. The requirement is an exact pin, not a caret range.

## Because

Live `Cargo.toml` sets `serde = { version = "=1.0.228", features = ["derive"] }`. `Cargo.lock` resolves serde 1.0.228. Types in this crate derive `Serialize` and `Deserialize`, including `UTXO`, `Transaction`, `Block`, and config structs. `SharedByteString` implements serde by writing the live bytes, which `shared-byte-inline-cap-35` already records. Consensus, protocol, and node pin the same `=1.0.228`. A caret on this crate would allow a different serde patch into the shared type graph.

A later agent that wrote `serde = "1.0"` or `1.0.228` without `=` would let a newer 1.0 patch resolve. A later agent that dropped `derive` would break the derived impls on the consensus types.

## Rejected

A caret or bare `1.0.228` requirement. Dropping the `derive` feature. Pinning a different serde patch than the rest of the live tree.

## Falsify

The `serde` requirement is no longer `=1.0.228`, or the `derive` feature is gone.

## Anchors

The `serde` line in `Cargo.toml`.
`SharedByteString` serde impls and `UTXO` in `src/types.rs`.
