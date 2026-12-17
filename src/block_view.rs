//! Zero-copy borrowed block, transaction, input, output, and witness views (`P7` Phase B).
//!
//! [`BlockRef`], [`TxRef`], [`InputRef`], [`OutputRef`], and [`WitnessStackRef`] unify
//! wire-backed [`FlatBlock`] views and legacy owned [`Block`] / [`Transaction`] references
//! behind `Copy`, zero-allocation handles. `blvm-consensus` uses these views so a single
//! consensus implementation serves both zero-copy IBD (`FlatBlock`) and owned callers
//! (`&Block`) with zero code duplication and zero heap copies on the IBD path.

use crate::crypto::hash256;
use crate::error::{ConsensusError, Result};
use crate::flat_block::{FlatBlock, FlatInputRef, FlatOutputRef, FlatTxRef, compact_size_len};
use crate::serialization::transaction::{
    serialize_transaction, serialize_transaction_with_witness,
};
use crate::types::{
    Block, BlockHeader, ByteString, Hash, OutPoint, Transaction, TransactionInput,
    TransactionOutput, Witness,
};
use std::borrow::Cow;

#[inline]
fn weight_overflow() -> ConsensusError {
    ConsensusError::BlockValidation(Cow::Borrowed("block weight overflow"))
}

/// Zero-copy borrowed view of a block and its witness matrix.
#[derive(Debug, Clone, Copy)]
pub enum BlockRef<'a> {
    Owned {
        block: &'a Block,
        witnesses: &'a [Vec<Witness>],
    },
    Flat(&'a FlatBlock),
}

impl<'a> BlockRef<'a> {
    #[inline]
    pub fn from_owned(block: &'a Block, witnesses: &'a [Vec<Witness>]) -> Self {
        Self::Owned { block, witnesses }
    }

    #[inline]
    pub fn from_flat(flat: &'a FlatBlock) -> Self {
        Self::Flat(flat)
    }

    #[inline]
    pub fn is_flat(&self) -> bool {
        matches!(self, Self::Flat(_))
    }

    #[inline]
    pub fn header(&self) -> &'a BlockHeader {
        match self {
            Self::Owned { block, .. } => &block.header,
            Self::Flat(flat) => flat.header(),
        }
    }

    #[inline]
    pub fn tx_count(&self) -> usize {
        match self {
            Self::Owned { block, .. } => block.transactions.len(),
            Self::Flat(flat) => flat.tx_count(),
        }
    }

    /// Number of witness rows supplied (for `Flat`, always equals `tx_count()`).
    #[inline]
    pub fn witness_row_count(&self) -> usize {
        match self {
            Self::Owned { witnesses, .. } => witnesses.len(),
            Self::Flat(flat) => flat.tx_count(),
        }
    }

    #[inline]
    pub fn tx(&self, index: usize) -> Option<TxRef<'a>> {
        match self {
            Self::Owned { block, witnesses } => {
                let tx = block.transactions.get(index)?;
                let wit = witnesses.get(index).map(Vec::as_slice);
                Some(TxRef::Owned { tx, witnesses: wit })
            }
            Self::Flat(flat) => flat.tx(index).map(TxRef::Flat),
        }
    }

    #[inline]
    pub fn txs(&self) -> BlockTxIter<'a> {
        BlockTxIter {
            block: *self,
            idx: 0,
            len: self.tx_count(),
        }
    }

    /// Compute all non-witness transaction IDs (`txid`).
    pub fn compute_tx_ids(&self) -> Vec<Hash> {
        match self {
            Self::Flat(flat) => flat.compute_tx_ids(),
            Self::Owned { .. } => self.txs().map(|tx| tx.tx_id()).collect(),
        }
    }

    /// Exact BIP141 block weight (`4 * (80 + compact_size_len(tx_count)) + sum(tx.weight())`).
    pub fn block_weight(&self) -> Result<u64> {
        match self {
            Self::Flat(flat) => flat.block_weight(),
            Self::Owned { block, witnesses } => {
                let prefix = 80u64
                    .checked_add(compact_size_len(block.transactions.len() as u64))
                    .ok_or_else(weight_overflow)?;
                let mut total = prefix.checked_mul(4).ok_or_else(weight_overflow)?;
                for (i, tx) in block.transactions.iter().enumerate() {
                    let wit = witnesses.get(i).map(Vec::as_slice);
                    let tx_ref = TxRef::Owned { tx, witnesses: wit };
                    let w = tx_ref.weight_checked()?;
                    total = total.checked_add(w).ok_or_else(weight_overflow)?;
                }
                Ok(total)
            }
        }
    }
}

/// Exact-size iterator over transactions in a [`BlockRef`].
#[derive(Debug, Clone)]
pub struct BlockTxIter<'a> {
    block: BlockRef<'a>,
    idx: usize,
    len: usize,
}

impl<'a> Iterator for BlockTxIter<'a> {
    type Item = TxRef<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.idx >= self.len {
            return None;
        }
        let item = self.block.tx(self.idx);
        self.idx += 1;
        item
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.len.saturating_sub(self.idx);
        (rem, Some(rem))
    }
}

impl ExactSizeIterator for BlockTxIter<'_> {}

/// Zero-copy borrowed view of one transaction and its per-input witness stacks.
#[derive(Debug, Clone, Copy)]
pub enum TxRef<'a> {
    Owned {
        tx: &'a Transaction,
        witnesses: Option<&'a [Witness]>,
    },
    Flat(FlatTxRef<'a>),
}

impl<'a> TxRef<'a> {
    #[inline]
    pub fn from_owned(tx: &'a Transaction, witnesses: Option<&'a [Witness]>) -> Self {
        Self::Owned { tx, witnesses }
    }

    #[inline]
    pub fn from_flat(flat: FlatTxRef<'a>) -> Self {
        Self::Flat(flat)
    }

    #[inline]
    pub fn version(&self) -> u64 {
        match self {
            Self::Owned { tx, .. } => tx.version,
            Self::Flat(flat) => flat.version(),
        }
    }

    #[inline]
    pub fn lock_time(&self) -> u64 {
        match self {
            Self::Owned { tx, .. } => tx.lock_time,
            Self::Flat(flat) => flat.lock_time(),
        }
    }

    #[inline]
    pub fn input_count(&self) -> usize {
        match self {
            Self::Owned { tx, .. } => tx.inputs.len(),
            Self::Flat(flat) => flat.input_count(),
        }
    }

    #[inline]
    pub fn output_count(&self) -> usize {
        match self {
            Self::Owned { tx, .. } => tx.outputs.len(),
            Self::Flat(flat) => flat.output_count(),
        }
    }

    #[inline]
    pub fn is_coinbase(&self) -> bool {
        match self {
            Self::Owned { tx, .. } => {
                tx.inputs.len() == 1
                    && tx.inputs[0].prevout.hash == [0u8; 32]
                    && tx.inputs[0].prevout.index == 0xFFFF_FFFF
            }
            Self::Flat(flat) => flat.is_coinbase(),
        }
    }

    #[inline]
    pub fn input(&self, index: usize) -> Option<InputRef<'a>> {
        match self {
            Self::Owned { tx, witnesses } => {
                let input = tx.inputs.get(index)?;
                let witness = witnesses.and_then(|ws| ws.get(index));
                Some(InputRef::Owned { input, witness })
            }
            Self::Flat(flat) => flat.input(index).map(InputRef::Flat),
        }
    }

    #[inline]
    pub fn inputs(&self) -> TxInputIter<'a> {
        TxInputIter {
            tx: *self,
            idx: 0,
            len: self.input_count(),
        }
    }

    #[inline]
    pub fn output(&self, index: usize) -> Option<OutputRef<'a>> {
        match self {
            Self::Owned { tx, .. } => tx.outputs.get(index).map(OutputRef::Owned),
            Self::Flat(flat) => flat.output(index).map(OutputRef::Flat),
        }
    }

    #[inline]
    pub fn outputs(&self) -> TxOutputIter<'a> {
        TxOutputIter {
            tx: *self,
            idx: 0,
            len: self.output_count(),
        }
    }

    /// Number of witness stacks attached to this transaction (`None` when legacy/omitted).
    #[inline]
    pub fn witness_stack_count(&self) -> Option<usize> {
        match self {
            Self::Owned { witnesses, .. } => witnesses.map(<[Witness]>::len),
            Self::Flat(flat) => Some(flat.input_count()),
        }
    }

    #[inline]
    pub fn witness_stack(&self, input_index: usize) -> Option<WitnessStackRef<'a>> {
        match self {
            Self::Owned { witnesses, .. } => witnesses
                .and_then(|ws| ws.get(input_index))
                .map(|w| WitnessStackRef::Owned(w.as_slice())),
            Self::Flat(flat) => flat.input(input_index).map(WitnessStackRef::Flat),
        }
    }

    /// True if any input in this transaction carries a non-empty witness stack.
    #[inline]
    pub fn has_non_empty_witness(&self) -> bool {
        match self {
            Self::Owned { witnesses, .. } => {
                witnesses.is_some_and(|ws| ws.iter().any(|stack| !stack.is_empty()))
            }
            Self::Flat(flat) => flat.has_non_empty_witness(),
        }
    }

    /// Canonical stripped (non-witness) serialized size in bytes.
    pub fn stripped_size(&self) -> usize {
        match self {
            Self::Flat(flat) => flat.stripped_size(),
            Self::Owned { tx, .. } => {
                let mut size = 8usize; // version (4) + locktime (4)
                size += compact_size_len(tx.inputs.len() as u64) as usize;
                for inp in &tx.inputs {
                    size += 36; // prevout
                    size += compact_size_len(inp.script_sig.len() as u64) as usize;
                    size += inp.script_sig.len();
                    size += 4; // sequence
                }
                size += compact_size_len(tx.outputs.len() as u64) as usize;
                for out in &tx.outputs {
                    size += 8; // value
                    size += compact_size_len(out.script_pubkey.len() as u64) as usize;
                    size += out.script_pubkey.len();
                }
                size
            }
        }
    }

    /// BIP141 transaction weight (`3 * stripped_size + total_size`), validating witness stack
    /// count parity for owned callers.
    pub fn weight_checked(&self) -> Result<u64> {
        match self {
            Self::Flat(flat) => Ok(flat.weight()),
            Self::Owned { tx, witnesses } => {
                let base = self.stripped_size() as u64;
                let total = match witnesses {
                    Some(stacks) if stacks.len() != tx.inputs.len() => {
                        return Err(ConsensusError::BlockValidation(Cow::Owned(format!(
                            "witness stack count {} does not match input count {}",
                            stacks.len(),
                            tx.inputs.len()
                        ))));
                    }
                    Some(stacks) if stacks.iter().any(|s| !s.is_empty()) => {
                        let mut extra = 2u64;
                        for stack in *stacks {
                            extra = extra
                                .checked_add(compact_size_len(stack.len() as u64))
                                .ok_or_else(weight_overflow)?;
                            for item in stack {
                                extra = extra
                                    .checked_add(compact_size_len(item.len() as u64))
                                    .and_then(|v| v.checked_add(item.len() as u64))
                                    .ok_or_else(weight_overflow)?;
                            }
                        }
                        base.checked_add(extra).ok_or_else(weight_overflow)?
                    }
                    _ => base,
                };
                base.checked_mul(3)
                    .and_then(|v| v.checked_add(total))
                    .ok_or_else(weight_overflow)
            }
        }
    }

    /// Non-witness double-SHA256 transaction ID (`txid`).
    #[inline]
    pub fn tx_id(&self) -> Hash {
        match self {
            Self::Flat(flat) => flat.tx_id(),
            Self::Owned { tx, .. } => hash256(&serialize_transaction(tx)),
        }
    }

    /// BIP141 witness transaction ID (`wtxid`), returning an error if an owned caller passed
    /// a witness stack slice whose length does not match `input_count()`.
    #[inline]
    pub fn wtx_id(&self) -> Result<Hash> {
        match self {
            Self::Flat(flat) => Ok(flat.wtx_id()),
            Self::Owned { tx, witnesses } => match witnesses {
                Some(stacks) if stacks.len() != tx.inputs.len() => {
                    Err(ConsensusError::TransactionValidation(Cow::Owned(format!(
                        "witness count {} must match input count {}",
                        stacks.len(),
                        tx.inputs.len()
                    ))))
                }
                Some(stacks) if stacks.iter().any(|s| !s.is_empty()) => {
                    Ok(hash256(&serialize_transaction_with_witness(tx, stacks)?))
                }
                _ => Ok(hash256(&serialize_transaction(tx))),
            },
        }
    }
}

/// Exact-size iterator over inputs of a [`TxRef`].
#[derive(Debug, Clone)]
pub struct TxInputIter<'a> {
    tx: TxRef<'a>,
    idx: usize,
    len: usize,
}

impl<'a> Iterator for TxInputIter<'a> {
    type Item = InputRef<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.idx >= self.len {
            return None;
        }
        let item = self.tx.input(self.idx);
        self.idx += 1;
        item
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.len.saturating_sub(self.idx);
        (rem, Some(rem))
    }
}

impl ExactSizeIterator for TxInputIter<'_> {}

/// Exact-size iterator over outputs of a [`TxRef`].
#[derive(Debug, Clone)]
pub struct TxOutputIter<'a> {
    tx: TxRef<'a>,
    idx: usize,
    len: usize,
}

impl<'a> Iterator for TxOutputIter<'a> {
    type Item = OutputRef<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.idx >= self.len {
            return None;
        }
        let item = self.tx.output(self.idx);
        self.idx += 1;
        item
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.len.saturating_sub(self.idx);
        (rem, Some(rem))
    }
}

impl ExactSizeIterator for TxOutputIter<'_> {}

/// Zero-copy borrowed view of one transaction input and its witness stack.
#[derive(Debug, Clone, Copy)]
pub enum InputRef<'a> {
    Owned {
        input: &'a TransactionInput,
        witness: Option<&'a Witness>,
    },
    Flat(FlatInputRef<'a>),
}

impl<'a> InputRef<'a> {
    #[inline]
    pub fn prevout_hash(&self) -> &'a [u8; 32] {
        match self {
            Self::Owned { input, .. } => &input.prevout.hash,
            Self::Flat(flat) => flat.prevout_hash(),
        }
    }

    #[inline]
    pub fn prevout_index(&self) -> u32 {
        match self {
            Self::Owned { input, .. } => input.prevout.index,
            Self::Flat(flat) => flat.prevout_index(),
        }
    }

    #[inline]
    pub fn prevout(&self) -> OutPoint {
        match self {
            Self::Owned { input, .. } => input.prevout,
            Self::Flat(flat) => flat.prevout(),
        }
    }

    #[inline]
    pub fn sequence(&self) -> u64 {
        match self {
            Self::Owned { input, .. } => input.sequence,
            Self::Flat(flat) => flat.sequence(),
        }
    }

    #[inline]
    pub fn script_sig(&self) -> &'a [u8] {
        match self {
            Self::Owned { input, .. } => input.script_sig.as_slice(),
            Self::Flat(flat) => flat.script_sig(),
        }
    }

    #[inline]
    pub fn witness(&self) -> WitnessStackRef<'a> {
        match self {
            Self::Owned { witness, .. } => {
                WitnessStackRef::Owned(witness.map_or(&[], Vec::as_slice))
            }
            Self::Flat(flat) => WitnessStackRef::Flat(*flat),
        }
    }
}

/// Zero-copy borrowed view of one transaction output.
#[derive(Debug, Clone, Copy)]
pub enum OutputRef<'a> {
    Owned(&'a TransactionOutput),
    Flat(FlatOutputRef<'a>),
}

impl<'a> OutputRef<'a> {
    #[inline]
    pub fn value(&self) -> i64 {
        match self {
            Self::Owned(o) => o.value,
            Self::Flat(flat) => flat.value(),
        }
    }

    #[inline]
    pub fn script_pubkey(&self) -> &'a [u8] {
        match self {
            Self::Owned(o) => o.script_pubkey.as_slice(),
            Self::Flat(flat) => flat.script_pubkey(),
        }
    }
}

/// Zero-copy borrowed view of one input's witness stack.
#[derive(Debug, Clone, Copy)]
pub enum WitnessStackRef<'a> {
    Owned(&'a [ByteString]),
    Flat(FlatInputRef<'a>),
}

impl<'a> WitnessStackRef<'a> {
    #[inline]
    pub fn empty() -> Self {
        Self::Owned(&[])
    }

    #[inline]
    pub fn len(&self) -> usize {
        match self {
            Self::Owned(s) => s.len(),
            Self::Flat(flat) => flat.witness_len(),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn get(&self, index: usize) -> Option<&'a [u8]> {
        match self {
            Self::Owned(s) => s.get(index).map(Vec::as_slice),
            Self::Flat(flat) => flat.witness_item(index),
        }
    }

    #[inline]
    pub fn last(&self) -> Option<&'a [u8]> {
        let len = self.len();
        if len == 0 { None } else { self.get(len - 1) }
    }

    #[inline]
    pub fn iter(&self) -> WitnessItemIter<'a> {
        WitnessItemIter {
            stack: *self,
            idx: 0,
            len: self.len(),
        }
    }
}

/// Exact-size iterator over items in a [`WitnessStackRef`].
#[derive(Debug, Clone)]
pub struct WitnessItemIter<'a> {
    stack: WitnessStackRef<'a>,
    idx: usize,
    len: usize,
}

impl<'a> Iterator for WitnessItemIter<'a> {
    type Item = &'a [u8];

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.idx >= self.len {
            return None;
        }
        let item = self.stack.get(self.idx);
        self.idx += 1;
        item
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.len.saturating_sub(self.idx);
        (rem, Some(rem))
    }
}

impl ExactSizeIterator for WitnessItemIter<'_> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::serialization::block::{
        deserialize_block_with_witnesses, serialize_block_with_witnesses,
    };
    use std::sync::Arc;

    fn assert_views_equal(wire: &[u8]) {
        let (owned_block, owned_wits) =
            deserialize_block_with_witnesses(wire).expect("owned deserialize");
        let flat = FlatBlock::parse(Arc::from(wire)).expect("flat parse");

        let owned_view = BlockRef::from_owned(&owned_block, &owned_wits);
        let flat_view = BlockRef::from_flat(&flat);

        assert_eq!(owned_view.header(), flat_view.header());
        assert_eq!(owned_view.tx_count(), flat_view.tx_count());
        assert_eq!(owned_view.compute_tx_ids(), flat_view.compute_tx_ids());
        assert_eq!(
            owned_view.block_weight().unwrap(),
            flat_view.block_weight().unwrap()
        );

        for (tx_idx, (otx, ftx)) in owned_view.txs().zip(flat_view.txs()).enumerate() {
            assert_eq!(otx.version(), ftx.version(), "tx {tx_idx} version");
            assert_eq!(otx.lock_time(), ftx.lock_time(), "tx {tx_idx} lock_time");
            assert_eq!(
                otx.is_coinbase(),
                ftx.is_coinbase(),
                "tx {tx_idx} is_coinbase"
            );
            assert_eq!(
                otx.input_count(),
                ftx.input_count(),
                "tx {tx_idx} input_count"
            );
            assert_eq!(
                otx.output_count(),
                ftx.output_count(),
                "tx {tx_idx} output_count"
            );
            assert_eq!(
                otx.has_non_empty_witness(),
                ftx.has_non_empty_witness(),
                "tx {tx_idx} has_non_empty_witness"
            );
            assert_eq!(
                otx.stripped_size(),
                ftx.stripped_size(),
                "tx {tx_idx} stripped_size"
            );
            assert_eq!(
                otx.weight_checked().unwrap(),
                ftx.weight_checked().unwrap(),
                "tx {tx_idx} weight"
            );
            assert_eq!(otx.tx_id(), ftx.tx_id(), "tx {tx_idx} tx_id");
            assert_eq!(
                otx.wtx_id().unwrap(),
                ftx.wtx_id().unwrap(),
                "tx {tx_idx} wtx_id"
            );

            for (in_idx, (oi, fi)) in otx.inputs().zip(ftx.inputs()).enumerate() {
                assert_eq!(
                    oi.prevout_hash(),
                    fi.prevout_hash(),
                    "tx {tx_idx} in {in_idx} prevout_hash"
                );
                assert_eq!(
                    oi.prevout_index(),
                    fi.prevout_index(),
                    "tx {tx_idx} in {in_idx} prevout_index"
                );
                assert_eq!(
                    oi.prevout(),
                    fi.prevout(),
                    "tx {tx_idx} in {in_idx} prevout"
                );
                assert_eq!(
                    oi.sequence(),
                    fi.sequence(),
                    "tx {tx_idx} in {in_idx} sequence"
                );
                assert_eq!(
                    oi.script_sig(),
                    fi.script_sig(),
                    "tx {tx_idx} in {in_idx} script_sig"
                );

                let ow = oi.witness();
                let fw = fi.witness();
                assert_eq!(ow.len(), fw.len(), "tx {tx_idx} in {in_idx} wit len");
                assert_eq!(ow.is_empty(), fw.is_empty());
                assert_eq!(ow.last(), fw.last());
                for (w_idx, (owi, fwi)) in ow.iter().zip(fw.iter()).enumerate() {
                    assert_eq!(owi, fwi, "tx {tx_idx} in {in_idx} wit item {w_idx}");
                }
            }

            for (out_idx, (oo, fo)) in otx.outputs().zip(ftx.outputs()).enumerate() {
                assert_eq!(oo.value(), fo.value(), "tx {tx_idx} out {out_idx} value");
                assert_eq!(
                    oo.script_pubkey(),
                    fo.script_pubkey(),
                    "tx {tx_idx} out {out_idx} script_pubkey"
                );
            }
        }
    }

    #[test]
    fn owned_and_flat_views_match_field_for_field_across_legacy_segwit_and_taproot() {
        let header = BlockHeader {
            version: 0x2000_0000,
            prev_block_hash: [0x11; 32],
            merkle_root: [0x22; 32],
            timestamp: 1_700_000_000,
            bits: 0x1703_a30c,
            nonce: 42,
        };

        // 1. Coinbase with witness reserved value (32 zero bytes).
        let coinbase = Transaction {
            version: 2,
            inputs: vec![TransactionInput {
                prevout: OutPoint {
                    hash: [0u8; 32],
                    index: 0xFFFF_FFFF,
                },
                script_sig: vec![0x03, 0x10, 0x20, 0x30, 0xaa, 0xbb],
                sequence: 0xFFFF_FFFF,
            }]
            .into(),
            outputs: vec![
                TransactionOutput {
                    value: 625_000_000,
                    script_pubkey: vec![
                        0x00, 0x14, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                        19, 20,
                    ],
                },
                TransactionOutput {
                    value: 0,
                    script_pubkey: {
                        let mut s = vec![0x6a, 0x24, 0xaa, 0x21, 0xa9, 0xed];
                        s.extend_from_slice(&[0x55; 32]);
                        s
                    },
                },
            ]
            .into(),
            lock_time: 800_000,
        };

        // 2. Legacy multi-input P2PKH / P2SH tx with empty & >252-byte scripts.
        let legacy_tx = Transaction {
            version: 1,
            inputs: vec![
                TransactionInput {
                    prevout: OutPoint {
                        hash: [0xaa; 32],
                        index: 0,
                    },
                    script_sig: vec![0x47; 300], // forces 3-byte compact_size varint
                    sequence: 0xFFFF_FFFE,
                },
                TransactionInput {
                    prevout: OutPoint {
                        hash: [0xbb; 32],
                        index: 7,
                    },
                    script_sig: vec![],
                    sequence: 144,
                },
            ]
            .into(),
            outputs: vec![TransactionOutput {
                value: 100_000,
                script_pubkey: vec![
                    0x76, 0xa9, 0x14, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a,
                    0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x88, 0xac,
                ],
            }]
            .into(),
            lock_time: 0,
        };

        // 3. Mixed SegWit v0 + Taproot v1 tx (one input empty witness, two with multi-item stacks).
        let segwit_tx = Transaction {
            version: 2,
            inputs: vec![
                TransactionInput {
                    prevout: OutPoint {
                        hash: [0xcc; 32],
                        index: 1,
                    },
                    script_sig: vec![
                        0x16, 0x00, 0x14, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9,
                        9,
                    ],
                    sequence: 0xFFFF_FFFD,
                },
                TransactionInput {
                    prevout: OutPoint {
                        hash: [0xdd; 32],
                        index: 2,
                    },
                    script_sig: vec![],
                    sequence: 0x0040_0005,
                },
                TransactionInput {
                    prevout: OutPoint {
                        hash: [0xee; 32],
                        index: 0,
                    },
                    script_sig: vec![0x51],
                    sequence: 0,
                },
            ]
            .into(),
            outputs: vec![
                TransactionOutput {
                    value: 50_000,
                    script_pubkey: {
                        let mut p2tr = vec![0x51, 0x20];
                        p2tr.extend_from_slice(&[0x77; 32]);
                        p2tr
                    },
                },
                TransactionOutput {
                    value: 0,
                    script_pubkey: vec![],
                },
            ]
            .into(),
            lock_time: 500_000_001,
        };

        let block = Block {
            header,
            transactions: vec![coinbase, legacy_tx, segwit_tx].into_boxed_slice(),
        };
        let witnesses = vec![
            vec![vec![vec![0u8; 32]]],
            vec![vec![], vec![]],
            vec![
                vec![vec![0x30; 71], vec![0x02; 33]],
                vec![vec![0x99; 64], vec![], vec![0xab; 260]],
                vec![],
            ],
        ];

        let wire = serialize_block_with_witnesses(&block, &witnesses, true);
        assert_views_equal(&wire);

        // Also test a pure legacy block with no witness data at all.
        let legacy_only = Block {
            header: block.header.clone(),
            transactions: vec![block.transactions[0].clone(), block.transactions[1].clone()]
                .into_boxed_slice(),
        };
        let empty_wits = vec![vec![vec![]], vec![vec![], vec![]]];
        let legacy_wire = serialize_block_with_witnesses(&legacy_only, &empty_wits, false);
        assert_views_equal(&legacy_wire);
    }

    #[test]
    fn owned_and_flat_views_match_for_zero_io_extended_segwit_tx() {
        let mut wire = vec![0u8; 80];
        wire.push(1);
        wire.extend_from_slice(&1u32.to_le_bytes());
        wire.extend_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        wire.extend_from_slice(&2u32.to_le_bytes());
        assert_views_equal(&wire);
    }
}
