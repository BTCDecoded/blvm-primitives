# flat-block-tx-prealloc-cap

Status: current
Symbols: `FlatBlock::parse`; `cap_txs`

## Choice

`FlatBlock::parse` preallocates transaction, input, and output tables from `tx_count.min(remaining_bytes / 10 + 1)`, not from the raw `tx_count` varint.

## Because

Live `FlatBlock::parse` reads `tx_count`, then sets `cap_txs` to `tx_count.min(data.len().saturating_sub(offset) / 10 + 1)`. A valid serialized transaction is at least 10 bytes: version, input count, output count, and lock time. A truncated header can still claim a huge `tx_count`. `Vec::with_capacity(tx_count)` on that claim would reserve memory the remaining bytes cannot fill. The parse loop still walks `tx_count` and fails on a short buffer; only the initial reservation is capped. `deserialize_block_with_witnesses` grows with `Vec::new` and does not preallocate from `tx_count`.

A later agent that reserved `tx_count` slots would let a compact-size count request a huge allocation from a short block. A later agent that treated the cap as a parse reject would refuse a block whose real transaction count exceeds the remaining-bytes estimate after a short first transaction.

## Rejected

`Vec::with_capacity(tx_count)` from the raw varint. Using the preallocation cap as a consensus or parse reject. Dropping the 10-byte minimum and dividing by 1.

## Falsify

`FlatBlock::parse` reserves capacity equal to a `tx_count` larger than `remaining_bytes / 10 + 1`, or a well-formed block fails solely because `cap_txs` was smaller than `tx_count`.

## Anchors

`FlatBlock::parse` in `src/flat_block.rs`.
`deserialize_block_with_witnesses` in `src/serialization/block.rs`.
