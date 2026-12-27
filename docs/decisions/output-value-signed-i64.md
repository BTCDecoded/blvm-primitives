# output-value-signed-i64

Status: current
Symbols: `parse_outputs`; `serialize_transaction_append`; `TransactionOutput.value`; `FlatOutputMeta.value`; `Integer`

## Choice

An output value on the wire is eight signed bytes. Deserialize reads `i64`. Serialize writes `output.value as u64` little-endian, which is the same bit pattern. A negative value stays negative so consensus can reject it.

## Because

Live `parse_outputs` uses `i64::from_le_bytes`. `FlatBlock::parse` does the same and stores `FlatOutputMeta.value` as `i64`. `TransactionOutput.value` is `Integer` (`i64`). Consensus rejects `output.value < 0`. Reading those eight bytes as `u64` would turn a negative wire value into a huge unsigned amount, and the `value < 0` check would never see it. The serialize cast to `u64` is only the byte layout. It is not a claim that the field is unsigned.

`MAX_MONEY` is also `i64`. Money-range checks compare against that signed bound. A later agent that stored the value as `u64` would have to rewrite those checks and would lose the negative-value reject.

A later agent that deserialized the value as `u64` would accept a negative encoding as a large positive amount. A later agent that serialized the value as a signed textual form would break the eight-byte wire layout.

## Rejected

Reading the output value as `u64`. Rejecting a negative value inside deserialize instead of leaving it for consensus. Serializing the value as anything other than eight little-endian bytes.

## Falsify

Deserialize of value bytes `ff ff ff ff ff ff ff ff` yields a field other than `-1`, or serialize of `-1` writes bytes other than `ff ff ff ff ff ff ff ff`.

## Anchors

`parse_outputs`, `serialize_transaction_append`, and `serialize_transaction_with_witness` in `src/serialization/transaction.rs`.
`FlatBlock::parse` and `FlatOutputMeta.value` in `src/flat_block.rs`.
`TransactionOutput.value` and `Integer` in `src/types.rs`.
Consensus `check_transaction` rejects `output.value < 0`.
