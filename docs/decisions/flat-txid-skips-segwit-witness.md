# flat-txid-skips-segwit-witness

Status: current
Symbols: `FlatTxRef::tx_id`; `FlatTxMeta.non_wit_body`; `FlatTxRef::non_witness_parts`

## Choice

When a flat transaction is SegWit and it has inputs or zero outputs, `tx_id` hashes version, the non-witness body, and lock time. Otherwise it hashes `non_wit_body` as one span.

## Because

Live `FlatTxRef::tx_id` takes the three-part path when `is_segwit()` and (`input_len > 0` or `output_len == 0`). On that path `non_wit_body` starts after the `0x00 0x01` marker and flag and ends at the last output byte, before witness stacks. `non_witness_parts` uses the same predicate. Parse sets `mid_start` to `offset + 2` for SegWit so the body skips the marker. The other path hashes `non_wit_body` with `hash256`; for a legacy transaction that span is the whole transaction. The test `zero_input_zero_output_extended_segwit_txid_matches_canonical_serialization` checks the empty-input empty-output extended case against canonical serialization.

A later agent that hashed `raw_tx_bytes()` for every SegWit transaction would include the marker, flag, and witness stacks. A later agent that always used the three-part path would treat a legacy `non_wit_body` as if version and lock time sat outside it.

## Rejected

Hashing the full wire transaction for every SegWit `txid`. Using the three-part hasher for legacy transactions. Dropping the `output_len == 0` arm of the predicate.

## Falsify

`tx_id` hashes witness bytes on the SegWit input-bearing path, or the empty-input empty-output extended test stops matching canonical serialization.

## Anchors

`FlatTxRef::tx_id` and `FlatTxRef::non_witness_parts` in `src/flat_block.rs`.
`FlatTxMeta.non_wit_body` and the `mid_start` assignment in `FlatBlock::parse`.
The test `zero_input_zero_output_extended_segwit_txid_matches_canonical_serialization`.
