# Decisions

| Slug | Choice | Symbols |
|------|--------|---------|
| tx-input-count-after-version | After version, the first varint is the input count; flag 0 implies empty outputs; do not peek `0x00 0x01` | `read_tx_input_count_after_version`; `implicit_empty_outputs` |
| empty-vin-extended-framing | Empty vin and non-empty vout serialize as dummy vin, flag `0x01`, then the real count | `serialize_transaction_append` |
| max-tx-count-weight-over-60 | Transaction-count bound is `MAX_BLOCK_WEIGHT / 60`, not a 10k cap | `MAX_TRANSACTIONS_PER_BLOCK`; `MAX_BLOCK_WEIGHT` |
| shared-byte-inline-cap-35 | Scripts of 35 bytes or fewer stay inline; `UTXO` stays 64 bytes | `SHARED_BYTE_INLINE_CAP`; `SharedByteString`; `UTXO` |
| default-chain-work-unset | `Default` and an omitted serde field leave `n_minimum_chain_work` at 0 | `n_minimum_chain_work`; `BlockValidationConfig`; `for_network` |
| varint-decode-rejects-nonminimal | Decode accepts only the canonical compact size | `decode_varint`; `VarIntError::InvalidEncoding` |
| empty-stacks-legacy-serialize | All-empty witness stacks serialize as the legacy transaction | `serialize_transaction_with_witness`; `serialize_block_with_witnesses` |
| witness-empty-item-still-counts | A stack of empty items still counts as a non-empty stack | `SuperfluousWitness`; `deserialize_transaction_with_witness` |
| block-witness-inside-each-tx | Each transaction's witness is written inside that transaction | `serialize_block_with_witnesses` |
| tx-version-unsigned-u32 | Transaction version is four unsigned bytes, zero-extended to `u64` | `deserialize_transaction_with_witness`; `Transaction.version` |
| assume-valid-height-938343 | Default assume-valid height is 938343, Core v28+ mainnet | `assume_valid_height`; `BlockValidationConfig` |
| genesis-hash-internal-reversed | Display genesis hash is reversed for the wire and internal layout | `GENESIS_BLOCK_HASH`; `GENESIS_BLOCK_HASH_INTERNAL` |
| hash-batch-chunk-l3 | Hash batch chunk is L3/256 clamped to 8..=32, or 16 when L3 is unknown | `hash_batch_chunk_size` |
| header-version-signed-i32 | Block-header version is four bytes read as `i32` and sign-extended | `deserialize_block_header`; `BlockHeader.version` |
| hash-eq-portable-module | `hash_compare` builds on every arch; AVX2 equality is x86_64 production only | `hash_eq`; `hash_compare` |
| chunk-threshold-many-core-96 | Many-core ECDSA split threshold is 96; few-core is 128 | `chunk_threshold_config_or_hardware`; `is_many_core` |
| block-live-drop-floors-zero | `BLOCK_LIVE` drop floors at 0; struct-literal blocks do not increment | `BLOCK_LIVE`; `note_block_drop`; `Block::from_parts` |
| hashcover-regtest-height-one | Hashcover defaults: mainnet and testnet off, regtest from height 1 | `HASHCOVER_ACTIVATION_REGTEST`; `HASHCOVER_ACTIVATION_MAINNET` |
| wire-count-cap-one-million | Wire decode rejects input or output counts above 1_000_000, not `MAX_INPUTS` | `read_tx_input_count_after_version`; `parse_outputs` |
| large-tx-slice-window | Large tx-slice counters cover heaps in 768 KiB..=1.5 MiB; drop floors at 0 | `LARGE_TX_SLICE_LIVE`; `TX_SLICE_LARGE_MIN`; `TX_SLICE_LARGE_MAX` |
| chain-work-floors-per-network | Each network has its own chain-work floor; others do not inherit mainnet | `minimum_chain_work_for_network`; `for_network` |
| lock-time-unsigned-u32 | Transaction lock time is four unsigned bytes, zero-extended to `u64` | `deserialize_transaction_with_witness`; `Transaction.lock_time` |
| flat-block-tx-prealloc-cap | Flat parse preallocates from remaining bytes / 10, not raw `tx_count` | `FlatBlock::parse`; `cap_txs` |
| header-time-bits-nonce-unsigned | Header timestamp, bits, and nonce are unsigned `u32`; only version is signed | `deserialize_block_header`; `BlockHeader.timestamp` |
| regtest-bip34-family-height-one | Regtest BIP34, BIP66, BIP65, and BIP112 start at height 1 | `BIP34_ACTIVATION_REGTEST`; `BIP66_ACTIVATION_REGTEST` |
| csv-testnet-later-than-mainnet | Testnet CSV activates at 770112, later than mainnet 419328 | `BIP112_CSV_ACTIVATION_TESTNET` |
| shared-repr-manual-clone | `SharedRepr` clone bumps `SBS_SHARED_LIVE`; total counts allocations only | `SharedRepr`; `SBS_SHARED_LIVE`; `SBS_SHARED_TOTAL` |
| bip16-always-on-test-regtest | BIP16 is active from height 0 on testnet and regtest | `BIP16_P2SH_ACTIVATION_TESTNET`; `BIP16_P2SH_ACTIVATION_REGTEST` |
| utxo-set-stores-arc | `UtxoSet` stores `Arc<UTXO>`; production uses `FxHashMap` | `UtxoSet`; `utxo_set_insert` |
| bip54-defaults-disabled | BIP54 defaults are `u64::MAX` on mainnet, testnet, and regtest | `BIP54_ACTIVATION_MAINNET`; `BIP54_ACTIVATION_REGTEST` |
| sequence-unsigned-u32 | Input sequence is four unsigned bytes, zero-extended to `u64` | `parse_inputs`; `TransactionInput.sequence` |
| output-value-signed-i64 | Output value is eight signed bytes; negatives stay negative | `parse_outputs`; `TransactionOutput.value` |
| hrp-tb-shared-test-networks | Testnet, testnet4, and signet share HRP `tb` | `Network::hrp` |
| smallvec-inline-two | Production inputs and outputs are `SmallVec` of inline capacity 2 | `Transaction.inputs`; `TxInputVec`; `tx_inputs` |
| block-tx-boxed-slice | `Block.transactions` is `Box<[Transaction]>` after decode | `Block.transactions`; `Block::from_parts` |
| outpoint-index-u32 | Outpoint index is `u32`, four wire bytes | `OutPoint.index`; `parse_inputs` |
| tx-input-hot-fields-first | Input fields are prevout, sequence, then script_sig | `TransactionInput` |
| safe-arith-production-manual | Production add/sub use manual checks; other builds use `checked_*` | `safe_add`; `safe_sub` |
| tx-scripts-stay-vec | Transaction scripts stay `Vec<u8>`; only UTXO scripts are shared | `ByteString`; `UTXO.script_pubkey` |
| alloc-counters-feature-gate | Shared-script counters update only with `alloc-counters` | `alloc-counters`; `SBS_SHARED_LIVE`; `SBS_SHARED_TOTAL` |
| sha-ni-before-sha2-single-hash | Single SHA256 uses SHA-NI when present, otherwise `sha2` | `OptimizedSha256::hash`; `sha_ni::sha256` |
| flat-input-prevout-offset | Flat inputs store a prevout offset; the row stays 24 bytes | `FlatInputMeta.prevout_off`; `FlatInputRef::prevout` |
| shrincs-element-cap-6000 | CHECKSHRINCS tapscripts raise the element cap from 520 to 6000 | `MAX_SHRINCS_SCRIPT_ELEMENT_SIZE`; `MAX_SCRIPT_ELEMENT_SIZE` |
| sha2-asm-non-windows | `sha2` enables `asm` on non-Windows only; Windows pins the same version without it | `sha2`; `asm` |
| flat-txid-skips-segwit-witness | SegWit `txid` hashes version, non-witness body, and lock time when inputs exist or outputs are empty | `FlatTxRef::tx_id`; `FlatTxMeta.non_wit_body` |
| crypto-crates-exact-pins | `bitcoin_hashes` is `=0.11.0` and `ripemd` is `=0.1.3` | `bitcoin_hashes`; `ripemd` |
| serde-pin-1-0-228 | `serde` is pinned to `=1.0.228` with `derive` | `serde`; `SharedByteString`; `UTXO` |
| rustc-hash-pin-2-1-1 | Optional `rustc-hash` is `=2.1.1`; `production` enables it | `rustc-hash`; `FxHashMap`; `UtxoSet` |
| serde-json-pin-1-0-157 | `serde_json` is pinned to `=1.0.157` | `serde_json`; `MempoolConfig.spam_filter_config` |
| thiserror-pin-1-0-69 | `thiserror` is pinned to `=1.0.69`; `ConsensusError` derives `Error` | `thiserror`; `ConsensusError` |
