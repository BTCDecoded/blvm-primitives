# lock-time-unsigned-u32

Status: current
Symbols: `deserialize_transaction_with_witness`; `serialize_transaction_append`; `Transaction.lock_time`; `FlatTxMeta.lock_time`

## Choice

A transaction lock time on the wire is four unsigned bytes. Deserialize reads `u32` and zero-extends into the `u64` field. Serialize writes `tx.lock_time as u32`. The high bit does not sign-extend.

## Because

Live `deserialize_transaction_with_witness` uses `u32::from_le_bytes(...) as u64` for `lock_time`. `serialize_transaction_append` and `serialize_transaction_with_witness` write `(tx.lock_time as u32).to_le_bytes()`. `FlatBlock::parse` stores the same four bytes as `u32`, and `FlatTxRef::lock_time` zero-extends that `u32`. `Transaction.lock_time` is `Natural` (`u64`). `LOCKTIME_THRESHOLD` is 500_000_000, so a lock time can be a Unix time with the high bit set. Reading those four bytes as `i32` would turn such a value into a negative `i64` after a mistaken signed store, or into a mismatched unsigned field.

`tx-version-unsigned-u32` records the same unsigned read for the version. Block-header version stays signed. Do not copy the signed header path onto lock time.

A later agent that parsed lock time as `i32` would sign-extend a high-bit timestamp. A later agent that serialized lock time as eight bytes would break the wire layout.

## Rejected

Reading lock time as `i32` and sign-extending. Using the block-header signed version path for lock time. Serializing lock time as eight bytes.

## Falsify

Deserialize of lock-time bytes `ff ff ff ff` yields a field other than `0xffff_ffff`, or serialize of that field writes bytes other than `ff ff ff ff`.

## Anchors

`deserialize_transaction_with_witness`, `serialize_transaction_append`, and `serialize_transaction_with_witness` in `src/serialization/transaction.rs`.
`FlatBlock::parse` and `FlatTxMeta.lock_time` in `src/flat_block.rs`.
`Transaction.lock_time` in `src/types.rs`.
