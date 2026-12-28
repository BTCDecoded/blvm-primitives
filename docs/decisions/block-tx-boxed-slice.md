# block-tx-boxed-slice

Status: current
Symbols: `Block.transactions`; `Block::from_parts`; `deserialize_block_with_witnesses`

## Choice

`Block.transactions` is `Box<[Transaction]>`. Wire decode builds a `Vec`, then freezes it with `into_boxed_slice` through `from_parts`. After that the slice length does not grow.

## Because

Live `Block` stores `transactions: Box<[Transaction]>`. `deserialize_block_with_witnesses` pushes into a local `Vec` and returns `Block::from_parts(header, transactions.into_boxed_slice())`. Serde deserialize also reads a `Box<[Transaction]>` and then calls `note_block_new`. `Clone` goes through `from_parts`. `FlatBlock` conversion does the same freeze. A `Box<[Transaction]>` has no capacity field, so the heap size is `n_tx * size_of::<Transaction>()`. The large tx-slice counters use that product.

A later agent that stored `Vec<Transaction>` would add a capacity word and could leave unused tail capacity after decode. The live-size counters would then no longer match the allocated heap. A later agent that mutated `block.transactions` in place after construction would need a `Vec` again.

## Rejected

`Vec<Transaction>` on `Block`. Leaving the decode `Vec` as the stored type. A boxed slice that is later converted back to `Vec` for appends.

## Falsify

`Block.transactions` is no longer `Box<[Transaction]>`, or wire decode returns a `Block` whose transaction storage is a `Vec`.

## Anchors

`Block`, `Block::from_parts`, and `Deserialize` for `Block` in `src/types.rs`.
`deserialize_block_with_witnesses` in `src/serialization/block.rs`.
`FlatBlock` conversion in `src/flat_block.rs`.
