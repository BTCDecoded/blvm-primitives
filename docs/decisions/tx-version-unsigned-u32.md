# tx-version-unsigned-u32

Status: current
Symbols: `deserialize_transaction_with_witness`; `serialize_transaction_append`; `Transaction.version`; `FlatTxMeta.version`

## Choice

A transaction version on the wire is four unsigned bytes. Deserialize reads `u32` and zero-extends into the `u64` field. Serialize writes `tx.version as u32`. The high bit does not sign-extend.

## Because

Live `deserialize_transaction_with_witness` uses `u32::from_le_bytes(...) as u64`. `serialize_transaction_append` writes `(tx.version as u32).to_le_bytes()`. `FlatBlock::parse` stores the same `u32`. `Transaction.version` is `Natural` (`u64`). Reading those four bytes as `i32` and sign-extending turned `0xffffffff` into `u64::MAX`, so a later `version >= 2` check saw a huge unsigned value from a negative sign-extend, or the stored field no longer matched the wire bytes. The test `high_bit_version_stays_in_the_low_32_bits` writes version `0xffff_ffff`, asserts the four wire bytes, and asserts the decoded field is `0xffff_ffff` and `>= 2`.

Block-header version is a different field: `BlockHeader.version` is `Integer`, and `deserialize_block_header` still reads `i32`. Do not copy that signed read onto a transaction.

A later agent that parsed the transaction version as `i32` would sign-extend `0xffffffff`. A later agent that stored the unsigned bytes in a signed header field without a cast would mix the two layouts.

## Rejected

Reading the transaction version as `i32` and sign-extending into `u64`. Using the block-header signed version path for transactions. Serializing the version as eight bytes.

## Falsify

Deserialize of version bytes `ff ff ff ff` yields a field other than `0xffff_ffff`, or serialize of that field writes bytes other than `ff ff ff ff`.

## Anchors

`deserialize_transaction_with_witness` and `serialize_transaction_append` in `src/serialization/transaction.rs`.
`FlatBlock::parse` and `FlatTxMeta.version` in `src/flat_block.rs`.
Test `high_bit_version_stays_in_the_low_32_bits` in `src/serialization/transaction.rs`.
