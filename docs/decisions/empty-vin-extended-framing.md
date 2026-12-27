# empty-vin-extended-framing

Status: current
Symbols: `serialize_transaction_append`; `serialize_transaction`; `serialize_transaction_with_witness`

## Choice

When `vin` is empty and `vout` is not, serialization writes a dummy empty input count, flag `0x01`, and the real input count of zero, then the outputs. It does not write legacy `compact_size(0) || compact_size(n)`.

## Because

Live `serialize_transaction_append` takes that branch when `tx.inputs.is_empty() && !tx.outputs.is_empty()`. The witness-aware deserializer, matching Bitcoin Core with witnesses allowed, reads `0x00 0x01` after the version as empty `vin` plus flag `0x01`, not as a one-output count. Legacy framing would therefore parse as a SegWit transaction whose real input count is the first output byte. Extended framing keeps the round trip. The test `zero_inputs_one_output_round_trips_extended_framing` expects bytes `[0, 1, 0, 1]` immediately after the version. Empty `vin` and empty `vout` still serialize as `0x00 0x00`, which `read_tx_input_count_after_version` treats as flag `0`.

`tx-input-count-after-version` covers the deserialize helper. It does not say why serialize must emit the dummy vin and flag.

A later agent that wrote compact size 0 then compact size `n` would produce a stream the live deserializer reads as a witness flag. A later agent that used extended framing for empty `vin` and empty `vout` would break the flag-`0` preamble.

## Rejected

Legacy `compact_size(0) || compact_size(n)` for an empty-vin, non-empty-vout transaction. Extended framing for a fully empty transaction. Emitting the witness stacks on this dummy-vin path when every stack is empty.

## Falsify

`serialize_transaction` of a zero-input, one-output transaction no longer starts the body with `0x00 0x01 0x00`, or that stream no longer deserializes to one output.

## Anchors

`serialize_transaction_append` in `src/serialization/transaction.rs`.
`serialize_transaction` and `serialize_transaction_into` call that helper.
Test `zero_inputs_one_output_round_trips_extended_framing` in the same file.
Test `flat_block_handles_zero_input_extended_framing_and_implicit_empty_outputs` in `tests/flat_block_tests.rs`.
