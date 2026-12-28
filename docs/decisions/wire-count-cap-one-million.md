# wire-count-cap-one-million

Status: current
Symbols: `read_tx_input_count_after_version`; `parse_outputs`; `InvalidInputCount`; `InvalidOutputCount`

## Choice

Wire decode rejects an input count or output count greater than 1_000_000. That bound is not `MAX_INPUTS` or `MAX_OUTPUTS`, which are 100_000.

## Because

Live `read_tx_input_count_after_version` returns `InvalidInputCount` when the first count or the extended-encoding count is above 1_000_000. Live `parse_outputs`, `take_output_scripts`, and `FlatBlock::parse` return `InvalidOutputCount` when the output count is above 1_000_000. `MAX_INPUTS` and `MAX_OUTPUTS` are 100_000. Consensus `check_transaction` has no separate input or output count cap; stripped size times four must fit `MAX_BLOCK_WEIGHT`. A later agent that reused `MAX_INPUTS` here would reject a wire transaction whose count is between 100_001 and 1_000_000 before consensus sees it. A later agent that dropped the parse cap would let a compact-size count allocate a huge vector from a short buffer.

## Rejected

Using `MAX_INPUTS` or `MAX_OUTPUTS` as the wire parse cap. Removing the 1_000_000 check. Treating 1_000_000 as a consensus reject in `check_transaction`.

## Falsify

A decoded input or output count of 1_000_000 is rejected, a count of 1_000_001 is accepted, or the parse cap is changed to 100_000.

## Anchors

`read_tx_input_count_after_version`, `parse_outputs`, and `take_output_scripts` in `src/serialization/transaction.rs`.
`FlatBlock::parse` output-count check in `src/flat_block.rs`.
`MAX_INPUTS` and `MAX_OUTPUTS` in `src/constants.rs`.
