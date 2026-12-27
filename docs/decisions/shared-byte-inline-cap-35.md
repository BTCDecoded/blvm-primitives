# shared-byte-inline-cap-35

Status: current
Symbols: `SHARED_BYTE_INLINE_CAP`; `SharedByteString`; `SharedRepr`; `UTXO`

## Choice

`SHARED_BYTE_INLINE_CAP` is 35. A `SharedByteString` of 35 bytes or fewer stays in the inline array. A longer script uses `Arc<[u8]>`. Serde still writes only the live bytes.

## Because

Live `SharedByteString::from_bytes` stores inline when `v.len() <= SHARED_BYTE_INLINE_CAP`. Thirty-five covers P2WPKH (22), P2SH (23), P2PKH (25), P2WSH (34), P2TR (34), and compressed P2PK (35). A cap of 32 would heap-allocate P2WSH, P2TR, and compressed P2PK. A cap of 34 would heap-allocate compressed P2PK. The extra three bytes over a 32-byte inline buffer make `SharedByteString` 40 bytes, and `UTXO` 64 bytes, one cache line. The test `layout_and_inline_cap_cover_p2wsh_p2tr_and_compressed_p2pk` asserts the cap, both sizes, inline for lengths 0, 22, 23, 25, 34, and 35, and `Shared` for 36 and above.

A later agent that shrank the cap to 32 or 34 would put the common post-Taproot scripts back on the heap. A later agent that raised the cap without checking `size_of::<UTXO>()` would leave the one-cache-line layout.

## Rejected

A 32-byte inline cap. A 34-byte inline cap that drops compressed P2PK. Heap `Arc<[u8]>` for every script. Changing the on-disk or serde form to store the unused inline tail.

## Falsify

`SHARED_BYTE_INLINE_CAP` is no longer 35, a 34-byte or 35-byte script is stored as `Shared`, or `size_of::<SharedByteString>()` is no longer 40 while the cap stays 35.

## Anchors

`SHARED_BYTE_INLINE_CAP`, `SharedRepr`, and `SharedByteString::from_bytes` in `src/types.rs`.
`UTXO.script_pubkey` in the same file.
Test `layout_and_inline_cap_cover_p2wsh_p2tr_and_compressed_p2pk` in the same file.
