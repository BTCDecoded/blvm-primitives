use blvm_primitives::crypto::hash256;
use blvm_primitives::flat_block::FlatBlock;
use blvm_primitives::serialization::block::{
    deserialize_block_with_witnesses, serialize_block_with_witnesses,
};
use blvm_primitives::serialization::transaction::serialize_transaction;
use blvm_primitives::types::{
    Block, BlockHeader, Hash, OutPoint, Transaction, TransactionInput, TransactionOutput, Witness,
};
use std::sync::Arc;

fn dummy_header() -> BlockHeader {
    BlockHeader {
        version: 0x2000_0000,
        prev_block_hash: [0x11; 32],
        merkle_root: [0x22; 32],
        timestamp: 1_700_000_000,
        bits: 0x1d00_ffff,
        nonce: 99,
    }
}

fn make_coinbase(height: u32, extra_len: usize) -> Transaction {
    let mut script_sig = vec![0x03];
    script_sig.extend_from_slice(&height.to_le_bytes()[..3]);
    script_sig.resize(4 + extra_len, 0xaa);
    Transaction {
        version: 2,
        inputs: blvm_primitives::tx_inputs![TransactionInput {
            prevout: OutPoint {
                hash: [0u8; 32],
                index: 0xFFFF_FFFF,
            },
            script_sig,
            sequence: 0xFFFF_FFFF,
        }],
        outputs: blvm_primitives::tx_outputs![TransactionOutput {
            value: 625_000_000,
            script_pubkey: vec![
                0x00, 0x14, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
            ],
        }],
        lock_time: 0,
    }
}

fn spec_tx_ids(block: &Block) -> Vec<Hash> {
    block
        .transactions
        .iter()
        .map(|tx| hash256(&serialize_transaction(tx)))
        .collect()
}

#[test]
fn flat_block_matches_deserialize_and_txids_randomized_legacy_and_segwit() {
    let mut rng: u64 = 0x7A11_B10C_CAFE_BABE;
    let mut next = || -> u64 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    for blk_idx in 0u32..40 {
        let tx_n = 1 + (next() % 28) as usize;
        let mut txs = Vec::with_capacity(tx_n);
        let mut wits: Vec<Vec<Witness>> = Vec::with_capacity(tx_n);

        txs.push(make_coinbase(500_000 + blk_idx, (next() % 280) as usize));
        if blk_idx % 2 == 0 {
            wits.push(vec![vec![vec![0u8; 32]]]);
        } else {
            wits.push(vec![Vec::new()]);
        }

        for _ in 1..tx_n {
            let in_n = 1 + (next() % 4) as usize;
            let out_n = 1 + (next() % 4) as usize;
            let is_sw = next() % 2 == 0;
            let mut inputs = Vec::with_capacity(in_n);
            let mut tx_wits = Vec::with_capacity(in_n);
            for _ in 0..in_n {
                let mut h = [0u8; 32];
                h[..8].copy_from_slice(&next().to_le_bytes());
                let sig_len = if is_sw { 0 } else { (next() % 300) as usize };
                inputs.push(TransactionInput {
                    prevout: OutPoint {
                        hash: h,
                        index: (next() % 16) as u32,
                    },
                    script_sig: vec![(next() & 0xff) as u8; sig_len],
                    sequence: next() & 0xFFFF_FFFF,
                });
                if is_sw && next() % 3 != 0 {
                    let stack_n = 1 + (next() % 4) as usize;
                    let mut stack = Vec::with_capacity(stack_n);
                    for _ in 0..stack_n {
                        let item_len = (next() % 120) as usize;
                        stack.push(vec![(next() & 0xff) as u8; item_len]);
                    }
                    tx_wits.push(stack);
                } else {
                    tx_wits.push(Vec::new());
                }
            }
            let mut outputs = Vec::with_capacity(out_n);
            for _ in 0..out_n {
                let spk_len = (next() % 300) as usize;
                outputs.push(TransactionOutput {
                    value: (next() % 500_000_000) as i64,
                    script_pubkey: vec![(next() & 0xff) as u8; spk_len],
                });
            }
            txs.push(Transaction {
                version: if next() % 7 == 0 {
                    0xFFFF_FFFF
                } else if is_sw {
                    2
                } else {
                    1
                },
                inputs: inputs.into_iter().collect(),
                outputs: outputs.into_iter().collect(),
                lock_time: next() % 1_000_000,
            });
            wits.push(tx_wits);
        }

        let block = Block::from_parts(dummy_header(), txs.into_boxed_slice());
        let include_wit = blk_idx % 3 != 1;
        let wire = serialize_block_with_witnesses(&block, &wits, include_wit);
        let expected = deserialize_block_with_witnesses(&wire).expect("reference deserialize");
        let flat = FlatBlock::parse(Arc::from(wire.as_slice())).expect("FlatBlock::parse");

        assert_eq!(flat.bytes_consumed(), wire.len());
        assert_eq!(flat.raw_bytes(), wire.as_slice());
        assert_eq!(flat.tx_count(), expected.0.transactions.len());
        assert!(flat.tx(0).unwrap().is_coinbase());
        assert!(flat.estimated_heap_bytes() >= wire.len());

        // Bit-for-bit owned round-trip parity.
        let roundtrip = flat.to_owned_block_and_witnesses();
        assert_eq!(roundtrip.0, expected.0, "block mismatch at blk {blk_idx}");
        assert_eq!(roundtrip.1, expected.1, "witness mismatch at blk {blk_idx}");

        // Scratch materialization parity.
        let mut scratch_txs = Vec::new();
        let mut scratch_wits = Vec::new();
        flat.materialize_into_vecs(&mut scratch_txs, &mut scratch_wits);
        assert_eq!(scratch_txs.as_slice(), expected.0.transactions.as_ref());
        assert_eq!(scratch_wits, expected.1);

        // Bit-for-bit txid parity against serialize_transaction + hash256.
        assert_eq!(
            flat.compute_tx_ids(),
            spec_tx_ids(&expected.0),
            "txid mismatch at blk {blk_idx}"
        );
    }
}

#[test]
fn flat_block_rejects_malformed_trailing_and_superfluous_witness() {
    let block = Block::from_parts(dummy_header(), vec![make_coinbase(1, 0)].into_boxed_slice());
    let wire = serialize_block_with_witnesses(&block, &[vec![Vec::new()]], false);

    // Truncated header / truncated body.
    assert!(FlatBlock::parse(Arc::from(&wire[..79])).is_err());
    assert!(FlatBlock::parse(Arc::from(&wire[..wire.len() - 1])).is_err());

    // Trailing bytes rejected by `parse` but allowed by `parse_prefix`.
    let mut with_trailing = wire.clone();
    with_trailing.extend_from_slice(&[0xDE, 0xAD]);
    assert!(FlatBlock::parse(Arc::from(with_trailing.as_slice())).is_err());
    let (prefixed, consumed) =
        FlatBlock::parse_prefix(Arc::from(with_trailing.as_slice())).expect("parse_prefix");
    assert_eq!(consumed, wire.len());
    assert_eq!(prefixed.raw_bytes(), wire.as_slice());

    // Superfluous witness (marker=0x00, flag=0x01, 1 input, 0 stack items) must be rejected.
    let mut bad_wit = wire[..80].to_vec();
    bad_wit.push(1); // tx_count = 1
    bad_wit.extend_from_slice(&2u32.to_le_bytes()); // version
    bad_wit.extend_from_slice(&[0x00, 0x01]); // segwit marker+flag
    bad_wit.push(1); // 1 input
    bad_wit.extend_from_slice(&[0u8; 32]); // prevout hash
    bad_wit.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // prevout index
    bad_wit.push(0); // empty script_sig
    bad_wit.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // sequence
    bad_wit.push(1); // 1 output
    bad_wit.extend_from_slice(&50i64.to_le_bytes()); // value
    bad_wit.push(1); // script_pubkey len
    bad_wit.push(0x51); // OP_TRUE
    bad_wit.push(0); // empty witness stack (illegal with flag=0x01!)
    bad_wit.extend_from_slice(&0u32.to_le_bytes()); // locktime
    assert!(FlatBlock::parse(Arc::from(bad_wit.as_slice())).is_err());
    assert!(deserialize_block_with_witnesses(&bad_wit).is_err());
}

#[test]
fn flat_block_handles_zero_input_extended_framing_and_implicit_empty_outputs() {
    // 0 inputs, 0 outputs (0x00 0x00 implicit empty outputs)
    let tx_0_0 = Transaction {
        version: 1,
        inputs: blvm_primitives::tx_inputs![],
        outputs: blvm_primitives::tx_outputs![],
        lock_time: 7,
    };
    // 0 inputs, 1 output (extended framing 0x00 0x01 0x00 0x01 ...)
    let tx_0_1 = Transaction {
        version: 2,
        inputs: blvm_primitives::tx_inputs![],
        outputs: blvm_primitives::tx_outputs![TransactionOutput {
            value: 1000,
            script_pubkey: vec![0x51],
        }],
        lock_time: 9,
    };
    let block = Block::from_parts(dummy_header(), vec![tx_0_0, tx_0_1].into_boxed_slice());
    let wire = serialize_block_with_witnesses(&block, &[Vec::new(), Vec::new()], false);
    let expected = deserialize_block_with_witnesses(&wire).expect("reference deserialize");
    let flat = FlatBlock::parse(Arc::from(wire.as_slice())).expect("FlatBlock::parse");

    assert_eq!(flat.to_owned_block_and_witnesses(), expected);
    assert_eq!(flat.compute_tx_ids(), spec_tx_ids(&expected.0));
}
