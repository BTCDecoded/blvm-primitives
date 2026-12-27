# header-version-signed-i32

Status: current
Symbols: `deserialize_block_header`; `serialize_block_header`; `BlockHeader.version`

## Choice

A block-header version on the wire is four bytes read as `i32` and sign-extended into the `i64` field. Serialize writes `header.version as i32`. This is not the transaction-version path.

## Because

Live `deserialize_block_header` uses `i32::from_le_bytes(...) as i64`. `serialize_block_header` writes `(header.version as i32).to_le_bytes()`. `BlockHeader.version` is `Integer` (`i64`). A wire version with the high bit set therefore becomes a negative `i64`. `tx-version-unsigned-u32` records that a transaction version is `u32` zero-extended into `Natural`. Copying that unsigned read onto a header would store `0xffffffff` as `4294967295` instead of `-1`, and a later signed comparison would disagree with the historical header layout.

`FlatBlock::parse` and `deserialize_block_with_witnesses` both call `deserialize_block_header`. The test `block_round_trip_and_truncated_header_fail` round-trips version 1. It does not cover a high-bit header version.

A later agent that parsed the header version as `u32` would disagree with the signed `Integer` field. A later agent that parsed a transaction version as `i32` would break `tx-version-unsigned-u32`.

## Rejected

Reading the header version as `u32` and zero-extending into `i64`. Using the transaction unsigned version path for headers. Serializing the header version as eight bytes.

## Falsify

`deserialize_block_header` of version bytes `ff ff ff ff` yields a field other than `-1`, or `serialize_block_header` of version `-1` writes bytes other than `ff ff ff ff`.

## Anchors

`deserialize_block_header` and `serialize_block_header` in `src/serialization/block.rs`.
`BlockHeader.version` in `src/types.rs`.
`FlatBlock::parse` in `src/flat_block.rs`.
Test `block_round_trip_and_truncated_header_fail` in `tests/line_qa_prim_serialization.rs`.
