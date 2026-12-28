# smallvec-inline-two

Status: current
Symbols: `Transaction.inputs`; `Transaction.outputs`; `TxInputVec`; `TxOutputVec`; `tx_inputs`; `tx_outputs`

## Choice

With the `production` feature, transaction inputs and outputs are `SmallVec` of inline capacity 2. Without that feature they are plain `Vec`. Decode helpers and the `tx_inputs` / `tx_outputs` macros follow the same split.

## Because

Live `Transaction` stores `SmallVec<[TransactionInput; 2]>` and `SmallVec<[TransactionOutput; 2]>` under `feature = "production"`, and `Vec` otherwise. `parse_inputs` and `parse_outputs` use `TxInputVec` and `TxOutputVec` with the same cfg. `flat_block` converts through those aliases. The `production` feature enables the optional `smallvec` crate. Consensus default features turn `blvm-primitives/production` on. One or two inputs or outputs then stay in the transaction without a separate heap buffer. A third element spills to the heap, same as `Vec`.

A later agent that switched production back to `Vec` would heap-allocate the common one- and two-element cases. A later agent that raised the inline capacity without checking `size_of::<Transaction>()` would change the production transaction size that the large tx-slice window uses.

## Rejected

Always using `Vec` in production. Inline capacity 1. Inline capacity 8. Enabling `SmallVec` without the `production` feature.

## Falsify

A production build where `Transaction.inputs` is `Vec`, or where a two-input transaction heap-allocates its input buffer.

## Anchors

`Transaction` in `src/types.rs`.
`TxInputVec` and `TxOutputVec` in `src/serialization/transaction.rs` and `src/flat_block.rs`.
`tx_inputs` and `tx_outputs` in `src/types.rs`.
`production` in `Cargo.toml`.
