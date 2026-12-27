# empty-stacks-legacy-serialize

Status: current
Symbols: `serialize_transaction_with_witness`; `serialize_block_with_witnesses`

## Choice

When a transaction has inputs and every witness stack is empty, `serialize_transaction_with_witness` emits the legacy transaction, with no marker and no flag. A zero-input transaction still uses extended framing. `serialize_block_with_witnesses` likewise writes the legacy transaction unless at least one stack is non-empty.

## Because

Live `serialize_transaction_with_witness` returns `serialize_transaction(tx)` when `!tx.inputs.is_empty() && witnesses.iter().all(|stack| stack.is_empty())`. BIP144 treats a witness flag whose stacks are all empty as superfluous. The deserializer rejects that encoding, so emitting it would produce bytes this crate cannot read back. A stack that holds one empty item is not empty, so that case still writes the flag. Zero-input extended framing has no stacks to attach, so the empty-stack branch does not apply. `serialize_block_with_witnesses` sets `use_witness` only when the stack count matches the input count and `stacks.iter().any(|stack| !stack.is_empty())`. The test `empty_stacks_serialize_without_the_witness_flag` asserts the witness serializer matches `serialize_transaction`.

`witness-empty-item-still-counts` covers the decode side of a stack that contains an empty item. It does not say that serialize drops the flag when every stack is empty.

A later agent that always wrote the marker and flag whenever a witness slice was supplied would emit a superfluous witness. A later agent that treated a stack of one empty item as empty would drop a legal witness.

## Rejected

Always emitting the witness flag when a witness slice is supplied. Treating a stack of one empty item as an empty stack. Applying the empty-stack fallback to a zero-input transaction.

## Falsify

`serialize_transaction_with_witness` of a one-input transaction with an empty stack no longer equals `serialize_transaction`, or a stack of one empty item serializes without the witness flag.

## Anchors

`serialize_transaction_with_witness` in `src/serialization/transaction.rs`.
`serialize_block_with_witnesses` in `src/serialization/block.rs`.
Tests `empty_stacks_serialize_without_the_witness_flag` and `witness_stack_of_one_empty_item_still_decodes` in `src/serialization/transaction.rs`.
