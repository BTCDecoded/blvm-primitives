# outpoint-index-u32

Status: current
Symbols: `OutPoint.index`; `parse_inputs`; `FlatInputRef::prevout_index`

## Choice

An outpoint index is a `u32`. Wire decode reads four unsigned bytes. Serialize writes those four bytes. The field is not `Natural` (`u64`).

## Because

Live `OutPoint.index` is `u32`. `parse_inputs` reads `u32::from_le_bytes` after the 32-byte hash. Serialize writes `input.prevout.index.to_le_bytes()`, which is four bytes for a `u32`. `FlatInputRef::prevout_index` reads the same four wire bytes as `u32`. Coinbase uses index `0xffffffff`, which fits in `u32`. Other counts on `Transaction` are `Natural` (`u64`), so a later agent might widen `index` to match. Serializing a widened field as eight bytes would break the 36-byte prevout. Keeping the field as `u32` matches the wire and keeps `OutPoint` at hash plus four bytes, without a second length.

A later agent that stored `index` as `u64` and wrote eight bytes would desynchronize every following field. A later agent that read the index as `i32` would mishandle `0xffffffff`.

## Rejected

`OutPoint.index` as `u64` or `Natural`. Serializing the index as eight bytes. Reading the index as `i32`.

## Falsify

`OutPoint.index` is no longer `u32`, or serialize of index `0xffff_ffff` writes bytes other than `ff ff ff ff`.

## Anchors

`OutPoint` in `src/types.rs`.
`parse_inputs` and serialize of `prevout.index` in `src/serialization/transaction.rs`.
`FlatInputRef::prevout_index` in `src/flat_block.rs`.
