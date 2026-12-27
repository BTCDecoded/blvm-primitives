# tx-input-hot-fields-first

Status: current
Symbols: `TransactionInput`; `TransactionInput.prevout`; `TransactionInput.sequence`; `TransactionInput.script_sig`

## Choice

`TransactionInput` stores `prevout`, then `sequence`, then `script_sig`. That order is the in-memory layout. Wire serialize still writes prevout, then `script_sig`, then sequence.

## Because

Live `TransactionInput` declares `prevout: OutPoint`, `sequence: Natural`, and `script_sig: ByteString`. The rustdoc says the hot fields sit together and `script_sig` is colder. Serialize of an input writes `prevout.hash`, `prevout.index`, the `script_sig` length and bytes, then `sequence as u32`. Decode reads that same wire order and then fills the struct fields by name. Matching the struct field order to the wire would put the `Vec` between the outpoint and the sequence. Serde uses field names, so a reorder would not change JSON keys, but it would change the in-memory layout that IBD size notes assume.

A later agent that reordered the fields to match the wire would split `prevout` from `sequence`. A later agent that moved `script_sig` first would put the cold pointer in front of the hot fields.

## Rejected

Field order `prevout`, `script_sig`, `sequence` to match the wire. Field order with `script_sig` first. Treating struct order as the serialize order.

## Falsify

`TransactionInput` no longer declares `prevout`, then `sequence`, then `script_sig`, or serialize of an input writes sequence before `script_sig`.

## Anchors

`TransactionInput` in `src/types.rs`.
Input serialize and `parse_inputs` in `src/serialization/transaction.rs`.
