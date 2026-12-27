# tx-scripts-stay-vec

Status: current
Symbols: `ByteString`; `TransactionInput.script_sig`; `TransactionOutput.script_pubkey`; `UTXO.script_pubkey`; `SharedByteString`

## Choice

Transaction scripts stay `ByteString` (`Vec<u8>`). Only `UTXO.script_pubkey` uses `SharedByteString`.

## Because

Live `ByteString` is `Vec<u8>`. `TransactionInput.script_sig` and `TransactionOutput.script_pubkey` are `ByteString`. Decode allocates those vectors from the wire bytes. `UTXO.script_pubkey` is `SharedByteString`, which inlines short scripts and otherwise shares `Arc<[u8]>`. The UTXO set clones coins; a transaction owns its scripts once. Putting `SharedByteString` on every transaction script would add the inline-or-Arc representation to the wire-owned path and change `size_of::<Transaction>()`. Flat views already borrow script bytes from the raw block without building `SharedByteString`.

A later agent that changed transaction scripts to `SharedByteString` to match `UTXO` would alter the transaction layout and the decode allocations. A later agent that changed `UTXO.script_pubkey` back to `Vec<u8>` would undo the shared UTXO script choice recorded in `shared-byte-inline-cap-35`.

## Rejected

`SharedByteString` on `TransactionInput.script_sig` or `TransactionOutput.script_pubkey`. `Vec<u8>` on `UTXO.script_pubkey`. A single script type for both transactions and the UTXO set.

## Falsify

`TransactionInput.script_sig` or `TransactionOutput.script_pubkey` is no longer `Vec<u8>`, or `UTXO.script_pubkey` is no longer `SharedByteString`.

## Anchors

`ByteString`, `TransactionInput`, `TransactionOutput`, `UTXO`, and `SharedByteString` in `src/types.rs`.
