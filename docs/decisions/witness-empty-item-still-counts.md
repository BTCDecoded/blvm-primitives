# witness-empty-item-still-counts

Status: current
Symbols: `SuperfluousWitness`; `deserialize_transaction_with_witness`; `skip_witness_bodies`; `FlatBlock::parse`

## Choice

A witness flag with `input_count > 0` is legal when at least one stack is non-empty. A stack that contains only empty items still counts as non-empty. The check is not `IsWitnessEmpty`, which also treats all-empty items as empty.

## Because

Live `deserialize_transaction_with_witness` rejects only when `all_witnesses.iter().all(|stack| stack.is_empty())`. `Vec::is_empty` is true for a stack with no items. A stack of one empty item has length 1, so it passes. `skip_witness_bodies` and `FlatBlock::parse` use the same rule: `stack_count > 0` marks a non-empty stack, without looking at item lengths. BIP144 requires at least one non-empty stack; it does not require a non-empty item. The test `witness_stack_of_one_empty_item_still_decodes` serializes `[vec![]]` and reads it back. `witness_flag_with_only_empty_stacks_does_not_decode` covers the all-empty-stacks reject.

`empty-stacks-legacy-serialize` covers serialize dropping the flag when every stack is empty. It does not say that an empty item still makes the stack non-empty.

A later agent that reused `IsWitnessEmpty` would reject a legal stack of empty items. A later agent that required a non-empty item would do the same.

## Rejected

Treating a stack of empty items as an empty stack. Requiring at least one non-empty item. Skipping the superfluous-witness check when `input_count > 0`.

## Falsify

A witness flag whose only stack is one empty item fails to decode, or a flag whose stacks are all empty still decodes.

## Anchors

`deserialize_transaction_with_witness` and `skip_witness_bodies` in `src/serialization/transaction.rs`.
`FlatBlock::parse` in `src/flat_block.rs`.
Tests `witness_stack_of_one_empty_item_still_decodes` and `witness_flag_with_only_empty_stacks_does_not_decode` in `src/serialization/transaction.rs`.
