# tx-input-count-after-version

Status: current
Symbols: `read_tx_input_count_after_version`; `implicit_empty_outputs`; `decode_varint`

## Choice

After the four-byte version, the first compact size is always the input count. A zero count then reads one optional-features byte. Flag `1` means BIP141 extended encoding and the real input-count varint follows. Flag `0` means `vin` and `vout` both stay empty, and no output-count varint appears before `lock_time`. SegWit is not detected by peeking `0x00 0x01` before that first varint.

## Because

Live `read_tx_input_count_after_version` decodes the first varint, then only looks at the next byte when that count is zero. Compact encoding of an input count is not always a single `0x00` byte, so a peek at `0x00 0x01` mis-aligns the stream. Flag `0` sets `implicit_empty_outputs`, and `parse_outputs` then returns an empty vector without reading a length. `deserialize_transaction_with_witness`, `output_script_pubkey_slices_from_wire_tx`, and `FlatBlock::parse` all call this helper. The tests `empty_tx_round_trip_matches_double_zero_preamble` and `flat_block_handles_zero_input_extended_framing_and_implicit_empty_outputs` cover the flag-`0` preamble.

`empty-vin-extended-framing` covers the serialize side of a zero-input transaction that still has outputs. It does not say how the deserializer reads the first varint.

A later agent that peeked `0x00 0x01` would treat a non-minimal or multi-byte input count as a marker. A later agent that always read an output-count varint after flag `0` would consume `lock_time` as a length.

## Rejected

Peeking `0x00 0x01` before decoding the first varint. Always reading an output-count varint after flag `0`. Treating the first varint as a marker rather than the input count.

## Falsify

A zero first varint followed by flag `0` still consumes an output-count varint, a non-zero first varint is skipped in favor of a marker peek, or `parse_outputs` reads a length when `implicit_empty_outputs` is true.

## Anchors

`read_tx_input_count_after_version` in `src/serialization/transaction.rs`.
`parse_outputs` in the same file.
Call sites in `deserialize_transaction_with_witness`, `output_script_pubkey_slices_from_wire_tx`, and `FlatBlock::parse` in `src/flat_block.rs`.
Tests `empty_tx_round_trip_matches_double_zero_preamble` and `zero_inputs_one_output_round_trips_extended_framing` in `src/serialization/transaction.rs`.
Test `flat_block_handles_zero_input_extended_framing_and_implicit_empty_outputs` in `tests/flat_block_tests.rs`.
