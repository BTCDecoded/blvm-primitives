# block-witness-inside-each-tx

Status: current
Symbols: `serialize_block_with_witnesses`; `serialize_transaction_with_witness`

## Choice

`serialize_block_with_witnesses` writes each transaction's witness marker and stacks inside that transaction. It does not write one marker after the transaction count, and it does not write every transaction body first and then every witness.

## Because

Live `serialize_block_with_witnesses` writes the header, then the transaction count, then for each transaction either `serialize_transaction_with_witness` or `serialize_transaction`. BIP144 places the marker, flag, and stacks inside the transaction, after that transaction's version. A block-level marker after the count would shift every later field. Collecting all bodies and then all witnesses would do the same. `use_witness` is true only when `include_witness` is set, the stack count matches the input count, and at least one stack is non-empty. Otherwise the legacy transaction is written.

`empty-stacks-legacy-serialize` covers dropping the flag when every stack is empty. `empty-vin-extended-framing` covers a zero-input transaction. Neither says where the block serializer places the per-transaction witness.

A later agent that wrote one witness section after the transaction count would produce a stream `deserialize_block_with_witnesses` cannot parse. A later agent that wrote all bodies and then all stacks would do the same.

## Rejected

A block-level witness marker after the transaction count. Writing every transaction body, then every witness. Writing the witness for a transaction whose stacks are all empty.

## Falsify

`serialize_block_with_witnesses` writes a marker immediately after the transaction count, or a SegWit block it writes fails `deserialize_block_with_witnesses`.

## Anchors

`serialize_block_with_witnesses` in `src/serialization/block.rs`.
`serialize_transaction_with_witness` in `src/serialization/transaction.rs`.
`deserialize_block_with_witnesses` in `src/serialization/block.rs`.
