# header-time-bits-nonce-unsigned

Status: current
Symbols: `deserialize_block_header`; `serialize_block_header`; `BlockHeader.timestamp`; `BlockHeader.bits`; `BlockHeader.nonce`

## Choice

Header timestamp, bits, and nonce are four unsigned bytes each. Deserialize reads `u32` and zero-extends into the `u64` fields. Serialize writes each field as `u32`. Only the header version is signed.

## Because

Live `deserialize_block_header` reads version as `i32` and sign-extends, then reads timestamp, bits, and nonce as `u32` and zero-extends. `serialize_block_header` writes `(header.version as i32)` and `(header.timestamp as u32)`, `(header.bits as u32)`, and `(header.nonce as u32)`. `BlockHeader.timestamp`, `bits`, and `nonce` are `Natural`. `header-version-signed-i32` records the signed version. Copying that signed read onto timestamp, bits, or nonce would turn a high-bit nonce or compact target into a negative `Integer` stored in a `Natural` field, or would disagree with the unsigned wire values.

`FlatBlock::parse` and `deserialize_block_with_witnesses` both call `deserialize_block_header`.

A later agent that parsed bits or nonce as `i32` would sign-extend a high-bit field. A later agent that parsed the header version as `u32` would break `header-version-signed-i32`.

## Rejected

Reading timestamp, bits, or nonce as `i32`. Using the unsigned transaction-version path for the header version. Serializing those three fields as eight bytes.

## Falsify

Deserialize of nonce bytes `ff ff ff ff` yields a field other than `0xffff_ffff`, or serialize of that nonce writes bytes other than `ff ff ff ff`.

## Anchors

`deserialize_block_header` and `serialize_block_header` in `src/serialization/block.rs`.
`BlockHeader.timestamp`, `BlockHeader.bits`, and `BlockHeader.nonce` in `src/types.rs`.
