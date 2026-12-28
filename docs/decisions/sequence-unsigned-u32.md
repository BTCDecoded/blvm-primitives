# sequence-unsigned-u32

Status: current
Symbols: `parse_inputs`; `serialize_transaction_append`; `TransactionInput.sequence`; `FlatInputMeta.sequence`; `SEQUENCE_FINAL`

## Choice

An input sequence on the wire is four unsigned bytes. Deserialize reads `u32` and zero-extends into the `u64` field. Serialize writes `input.sequence as u32`. The high bit does not sign-extend.

## Because

Live `parse_inputs` uses `u32::from_le_bytes(...) as u64` for `sequence`. `serialize_transaction_append` and `serialize_transaction_with_witness` write `(input.sequence as u32).to_le_bytes()`. `FlatBlock::parse` stores the same four bytes as `u32`, and `FlatInputRef::sequence` zero-extends that `u32`. `TransactionInput.sequence` is `Natural` (`u64`). `SEQUENCE_FINAL` is `0xffffffff` and `SEQUENCE_RBF` is `0xfffffffe`. Reading those four bytes as `i32` would turn `0xffffffff` into `-1`, or into `u64::MAX` after a mistaken signed store. Finality and RBF checks compare the low 32 bits to those constants, so a sign-extended field would no longer match.

`tx-version-unsigned-u32` and `lock-time-unsigned-u32` record the same unsigned read for the other transaction `u32` fields. Block-header version stays signed. Do not copy the signed header path onto sequence.

A later agent that parsed sequence as `i32` would sign-extend `0xffffffff`. A later agent that serialized sequence as eight bytes would break the wire layout.

## Rejected

Reading sequence as `i32` and sign-extending. Using the block-header signed version path for sequence. Serializing sequence as eight bytes.

## Falsify

Deserialize of sequence bytes `ff ff ff ff` yields a field other than `0xffff_ffff`, or serialize of that field writes bytes other than `ff ff ff ff`.

## Anchors

`parse_inputs`, `serialize_transaction_append`, and `serialize_transaction_with_witness` in `src/serialization/transaction.rs`.
`FlatBlock::parse`, `FlatInputMeta.sequence`, and `FlatInputRef::sequence` in `src/flat_block.rs`.
`TransactionInput.sequence` and `SEQUENCE_FINAL` in `src/types.rs` and `src/constants.rs`.
