//! Wire-backed flat block representation (`P7`, Phase A).
//!
//! Stores raw Bitcoin wire block bytes in a single immutable [`Arc<[u8]>`] alongside contiguous
//! index tables (`txs`, `inputs`, `outputs`, `witness_items`). Parsing a block produces 5 heap
//! allocations regardless of transaction/input/output/witness count — eliminating the 10k–35k
//! per-block small allocations and frees of owned `Vec<u8>` scripts and witness stacks.
//!
//! Uses the exact same wire framing rules (`decode_varint`, `read_tx_input_count_after_version`,
//! `deserialize_block_header`, BIP144 superfluous-witness check) as
//! [`crate::serialization::deserialize_block_with_witnesses`], and exposes zero-copy borrowed
//! views ([`FlatTxRef`], [`FlatInputRef`], [`FlatOutputRef`]) plus direct non-witness txid
//! hashing and canonical conversion to owned [`Block`] + `Vec<Vec<Witness>>`.

use crate::crypto::hash256;
use crate::error::{ConsensusError, Result};
use crate::serialization::block::{BlockParseError, deserialize_block_header};
use crate::serialization::transaction::{
    TransactionParseError, checked_slice_end, read_tx_input_count_after_version,
};
use crate::serialization::varint::decode_varint;
use crate::types::{
    Block, BlockHeader, Hash, OutPoint, Transaction, TransactionInput, TransactionOutput, Witness,
};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::sync::Arc;

#[cfg(feature = "production")]
use smallvec::SmallVec;

#[cfg(feature = "production")]
type TxInputVec = SmallVec<[TransactionInput; 2]>;
#[cfg(not(feature = "production"))]
type TxInputVec = Vec<TransactionInput>;

#[cfg(feature = "production")]
type TxOutputVec = SmallVec<[TransactionOutput; 2]>;
#[cfg(not(feature = "production"))]
type TxOutputVec = Vec<TransactionOutput>;

const FLAG_SEGWIT: u32 = 1 << 0;
const FLAG_IMPLICIT_EMPTY_OUTPUTS: u32 = 1 << 1;

/// Compact byte span `[offset .. offset + len)` into a [`FlatBlock`]'s raw wire payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ByteSpan {
    pub offset: u32,
    pub len: u32,
}

impl ByteSpan {
    #[inline]
    pub const fn new(offset: u32, len: u32) -> Self {
        Self { offset, len }
    }

    #[inline]
    pub fn as_slice(self, raw: &[u8]) -> &[u8] {
        let start = self.offset as usize;
        let end = start + self.len as usize;
        &raw[start..end]
    }
}

/// Compact per-input metadata (24 bytes, `#[repr(C)]`).
///
/// `prevout_off` points directly to the 36-byte `[txid(32) || vout_le(4)]` wire slice in
/// [`FlatBlock::raw_bytes`], keeping the input table small and L2-cache friendly.
/// The row stays 24 bytes and does not copy an `OutPoint`.
///
/// Decision: docs/decisions/flat-input-prevout-offset.md
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct FlatInputMeta {
    /// Byte offset of the 36-byte serialized prevout (`txid || vout_le`) in `raw`.
    pub prevout_off: u32,
    /// Input sequence number (wire `u32`).
    pub sequence: u32,
    /// Byte span of `script_sig` in `raw`.
    pub script_sig: ByteSpan,
    /// First index in `FlatBlock::witness_items` belonging to this input's witness stack.
    pub wit_item_start: u32,
    /// Number of witness stack items belonging to this input.
    pub wit_item_len: u32,
}

/// Compact per-output metadata (16 bytes, `#[repr(C)]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct FlatOutputMeta {
    /// Satoshi value (wire `i64`).
    pub value: i64,
    /// Byte span of `script_pubkey` in `raw`.
    pub script_pubkey: ByteSpan,
}

/// Compact per-transaction metadata (44 bytes, `#[repr(C)]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct FlatTxMeta {
    /// Transaction version (wire `u32`, zero-extended to `u64` on accessor).
    pub version: u32,
    /// Transaction lock time (wire `u32`, zero-extended to `u64` on accessor).
    pub lock_time: u32,
    /// First index in `FlatBlock::inputs`.
    pub input_start: u32,
    /// Number of inputs.
    pub input_len: u32,
    /// First index in `FlatBlock::outputs`.
    pub output_start: u32,
    /// Number of outputs.
    pub output_len: u32,
    /// Non-witness body span (`[inputs_varint .. end_of_outputs]` for SegWit;
    /// `[tx_start .. tx_end]` for legacy/0-input txs).
    pub non_wit_body: ByteSpan,
    /// Byte offset of the 4-byte `version` field in `raw`.
    pub tx_start: u32,
    /// Byte offset of the 4-byte `lock_time` field in `raw`.
    pub locktime_off: u32,
    /// Bit 0: `FLAG_SEGWIT`; bit 1: `FLAG_IMPLICIT_EMPTY_OUTPUTS`.
    pub flags: u32,
}

const _: () = assert!(std::mem::size_of::<ByteSpan>() == 8);
const _: () = assert!(std::mem::size_of::<FlatInputMeta>() == 24);
const _: () = assert!(std::mem::size_of::<FlatOutputMeta>() == 16);
const _: () = assert!(std::mem::size_of::<FlatTxMeta>() == 44);

/// Wire-backed flat block holding raw bytes in one [`Arc<[u8]>`] plus contiguous offset tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatBlock {
    raw: Arc<[u8]>,
    header: BlockHeader,
    txs: Box<[FlatTxMeta]>,
    inputs: Box<[FlatInputMeta]>,
    outputs: Box<[FlatOutputMeta]>,
    witness_items: Box<[ByteSpan]>,
    bytes_consumed: usize,
}

#[inline]
pub(crate) const fn compact_size_len(n: u64) -> u64 {
    if n < 0xfd {
        1
    } else if n <= 0xffff {
        3
    } else if n <= 0xffff_ffff {
        5
    } else {
        9
    }
}

#[inline]
fn to_u32_offset(off: usize) -> Result<u32> {
    u32::try_from(off).map_err(|_| {
        ConsensusError::Serialization(Cow::Borrowed("wire block exceeds 4 GiB u32 offset range"))
    })
}

impl FlatBlock {
    /// Parse an exact Bitcoin wire block payload into a [`FlatBlock`].
    ///
    /// Rejects trailing unconsumed bytes after the final transaction. Use [`Self::parse_prefix`]
    /// when reading from a concatenated stream (`blk*.dat`).
    pub fn parse(raw: Arc<[u8]>) -> Result<Self> {
        let total = raw.len();
        let (flat, consumed) = Self::parse_prefix(raw)?;
        if consumed != total {
            return Err(ConsensusError::Serialization(Cow::Owned(format!(
                "trailing bytes after wire block: consumed {consumed} of {total}"
            ))));
        }
        Ok(flat)
    }

    /// Parse one Bitcoin wire block from the start of `raw`, returning `(flat_block, bytes_consumed)`.
    ///
    /// Matches [`crate::serialization::deserialize_block_with_witnesses`] framing and validation
    /// rules identically.
    pub fn parse_prefix(raw: Arc<[u8]>) -> Result<(Self, usize)> {
        let data: &[u8] = raw.as_ref();
        if data.len() < 80 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                BlockParseError::InsufficientBytes.to_string(),
            )));
        }
        // Ensure all byte offsets fit in `u32`.
        let _ = to_u32_offset(data.len())?;

        let header = deserialize_block_header(&data[..80])?;
        let mut offset = 80usize;

        let (tx_count_u64, varint_len) = decode_varint(&data[offset..])?;
        offset += varint_len;

        if tx_count_u64 == 0 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                BlockParseError::InvalidTransactionCount.to_string(),
            )));
        }
        let tx_count = usize::try_from(tx_count_u64).map_err(|_| {
            ConsensusError::Serialization(Cow::Owned(
                BlockParseError::InvalidTransactionCount.to_string(),
            ))
        })?;
        // Each valid serialized tx is at least 10 bytes (version + counts + locktime).
        // Cap initial preallocation to prevent OOM on a truncated header claiming huge tx_count.
        // Decision: docs/decisions/flat-block-tx-prealloc-cap.md
        let cap_txs = tx_count.min(data.len().saturating_sub(offset) / 10 + 1);
        let mut txs = Vec::with_capacity(cap_txs);
        let mut inputs = Vec::with_capacity(cap_txs * 2);
        let mut outputs = Vec::with_capacity(cap_txs * 2);
        let mut witness_items = Vec::new();

        for _ in 0..tx_count {
            let tx_start = offset;
            if data.len() < offset + 4 {
                return Err(ConsensusError::Serialization(Cow::Owned(
                    TransactionParseError::InsufficientBytes.to_string(),
                )));
            }
            let version = u32::from_le_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]);
            offset += 4;

            let (is_segwit, input_count_u64, after_vin_count, implicit_empty_outputs) =
                read_tx_input_count_after_version(data, offset)?;
            // For SegWit txs, the non-witness body starts at the real input-count varint
            // (right after the 2-byte `0x00 0x01` marker+flag).
            let mid_start = if is_segwit { offset + 2 } else { offset };
            offset = after_vin_count;

            let input_start = to_u32_offset(inputs.len())?;
            let input_count = usize::try_from(input_count_u64).map_err(|_| {
                ConsensusError::Serialization(Cow::Owned(
                    TransactionParseError::InvalidInputCount.to_string(),
                ))
            })?;

            for _ in 0..input_count {
                if data.len() < offset + 36 {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::InsufficientBytes.to_string(),
                    )));
                }
                let prevout_off = to_u32_offset(offset)?;
                offset += 36;

                let (script_len_u64, vl) = decode_varint(&data[offset..])?;
                offset += vl;
                let script_end = checked_slice_end(offset, script_len_u64)?;
                if data.len() < script_end {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::InsufficientBytes.to_string(),
                    )));
                }
                let script_sig =
                    ByteSpan::new(to_u32_offset(offset)?, to_u32_offset(script_end - offset)?);
                offset = script_end;

                if data.len() < offset + 4 {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::InsufficientBytes.to_string(),
                    )));
                }
                let sequence = u32::from_le_bytes([
                    data[offset],
                    data[offset + 1],
                    data[offset + 2],
                    data[offset + 3],
                ]);
                offset += 4;

                inputs.push(FlatInputMeta {
                    prevout_off,
                    sequence,
                    script_sig,
                    wit_item_start: 0,
                    wit_item_len: 0,
                });
            }

            let output_start = to_u32_offset(outputs.len())?;
            let output_count_u64 = if implicit_empty_outputs {
                0
            } else {
                let (oc, vl) = decode_varint(&data[offset..])?;
                offset += vl;
                if oc > 1_000_000 {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::InvalidOutputCount.to_string(),
                    )));
                }
                oc
            };
            let output_count = usize::try_from(output_count_u64).map_err(|_| {
                ConsensusError::Serialization(Cow::Owned(
                    TransactionParseError::InvalidOutputCount.to_string(),
                ))
            })?;

            for _ in 0..output_count {
                if data.len() < offset + 8 {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::InsufficientBytes.to_string(),
                    )));
                }
                let value = i64::from_le_bytes([
                    data[offset],
                    data[offset + 1],
                    data[offset + 2],
                    data[offset + 3],
                    data[offset + 4],
                    data[offset + 5],
                    data[offset + 6],
                    data[offset + 7],
                ]);
                offset += 8;

                let (script_len_u64, vl) = decode_varint(&data[offset..])?;
                offset += vl;
                let script_end = checked_slice_end(offset, script_len_u64)?;
                if data.len() < script_end {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::InsufficientBytes.to_string(),
                    )));
                }
                let script_pubkey =
                    ByteSpan::new(to_u32_offset(offset)?, to_u32_offset(script_end - offset)?);
                offset = script_end;

                outputs.push(FlatOutputMeta {
                    value,
                    script_pubkey,
                });
            }

            let mid_end = offset;

            if is_segwit {
                let mut any_non_empty_stack = false;
                for i in 0..input_count {
                    let (stack_count_u64, vl) = decode_varint(&data[offset..])?;
                    offset += vl;
                    let stack_count = usize::try_from(stack_count_u64).map_err(|_| {
                        ConsensusError::Serialization(Cow::Owned(
                            TransactionParseError::InsufficientBytes.to_string(),
                        ))
                    })?;
                    let wit_start = to_u32_offset(witness_items.len())?;
                    if stack_count > 0 {
                        any_non_empty_stack = true;
                    }
                    for _ in 0..stack_count {
                        let (item_len_u64, vl) = decode_varint(&data[offset..])?;
                        offset += vl;
                        let item_end = checked_slice_end(offset, item_len_u64)?;
                        if data.len() < item_end {
                            return Err(ConsensusError::Serialization(Cow::Owned(
                                TransactionParseError::InsufficientBytes.to_string(),
                            )));
                        }
                        witness_items.push(ByteSpan::new(
                            to_u32_offset(offset)?,
                            to_u32_offset(item_end - offset)?,
                        ));
                        offset = item_end;
                    }
                    let meta = &mut inputs[input_start as usize + i];
                    meta.wit_item_start = wit_start;
                    meta.wit_item_len = to_u32_offset(stack_count)?;
                }
                // BIP144: witness flag with input_count > 0 requires at least one non-empty stack.
                if input_count > 0 && !any_non_empty_stack {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::SuperfluousWitness.to_string(),
                    )));
                }
            }

            if data.len() < offset + 4 {
                return Err(ConsensusError::Serialization(Cow::Owned(
                    TransactionParseError::InsufficientBytes.to_string(),
                )));
            }
            let locktime_off = to_u32_offset(offset)?;
            let lock_time = u32::from_le_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]);
            offset += 4;

            let non_wit_body = if is_segwit && (input_count > 0 || output_count == 0) {
                ByteSpan::new(
                    to_u32_offset(mid_start)?,
                    to_u32_offset(mid_end - mid_start)?,
                )
            } else {
                ByteSpan::new(to_u32_offset(tx_start)?, to_u32_offset(offset - tx_start)?)
            };

            let mut flags = 0u32;
            if is_segwit {
                flags |= FLAG_SEGWIT;
            }
            if implicit_empty_outputs {
                flags |= FLAG_IMPLICIT_EMPTY_OUTPUTS;
            }

            txs.push(FlatTxMeta {
                version,
                lock_time,
                input_start,
                input_len: to_u32_offset(input_count)?,
                output_start,
                output_len: to_u32_offset(output_count)?,
                non_wit_body,
                tx_start: to_u32_offset(tx_start)?,
                locktime_off,
                flags,
            });
        }

        let consumed = offset;
        let flat = Self {
            raw,
            header,
            txs: txs.into_boxed_slice(),
            inputs: inputs.into_boxed_slice(),
            outputs: outputs.into_boxed_slice(),
            witness_items: witness_items.into_boxed_slice(),
            bytes_consumed: consumed,
        };
        Ok((flat, consumed))
    }

    #[inline]
    pub fn raw_bytes(&self) -> &[u8] {
        &self.raw[..self.bytes_consumed]
    }

    #[inline]
    pub fn raw_arc(&self) -> &Arc<[u8]> {
        &self.raw
    }

    #[inline]
    pub fn header(&self) -> &BlockHeader {
        &self.header
    }

    #[inline]
    pub fn tx_count(&self) -> usize {
        self.txs.len()
    }

    #[inline]
    pub fn total_inputs(&self) -> usize {
        self.inputs.len()
    }

    #[inline]
    pub fn total_outputs(&self) -> usize {
        self.outputs.len()
    }

    #[inline]
    pub fn total_witness_items(&self) -> usize {
        self.witness_items.len()
    }

    #[inline]
    pub fn bytes_consumed(&self) -> usize {
        self.bytes_consumed
    }

    /// Approximate heap bytes owned by this `FlatBlock` (wire buffer + 4 index tables).
    #[inline]
    pub fn estimated_heap_bytes(&self) -> usize {
        self.raw.len()
            + std::mem::size_of_val(self.txs.as_ref())
            + std::mem::size_of_val(self.inputs.as_ref())
            + std::mem::size_of_val(self.outputs.as_ref())
            + std::mem::size_of_val(self.witness_items.as_ref())
    }

    /// Exact BIP141 block weight (`4 * (80 + compact_size_len(tx_count)) + sum(tx.weight())`)
    /// computed directly from wire offsets without re-serialization.
    #[inline]
    pub fn block_weight(&self) -> Result<u64> {
        let overflow = || ConsensusError::BlockValidation(Cow::Borrowed("block weight overflow"));
        let prefix = 80u64
            .checked_add(compact_size_len(self.txs.len() as u64))
            .ok_or_else(overflow)?;
        let mut total = prefix.checked_mul(4).ok_or_else(overflow)?;
        for tx in self.txs() {
            total = total.checked_add(tx.weight()).ok_or_else(overflow)?;
        }
        Ok(total)
    }

    /// Compute BIP141 witness transaction IDs (`wtxid`) for every transaction in the block.
    ///
    /// Note: per BIP141, callers building the witness merkle root replace index 0 (coinbase)
    /// with `[0u8; 32]`.
    pub fn compute_wtx_ids(&self) -> Vec<Hash> {
        let mut out = Vec::with_capacity(self.txs.len());
        for tx in self.txs() {
            out.push(tx.wtx_id());
        }
        out
    }

    #[inline]
    pub fn tx(&self, index: usize) -> Option<FlatTxRef<'_>> {
        let meta = self.txs.get(index)?;
        Some(FlatTxRef { block: self, meta })
    }

    #[inline]
    pub fn txs(&self) -> impl ExactSizeIterator<Item = FlatTxRef<'_>> + '_ {
        self.txs
            .iter()
            .map(move |meta| FlatTxRef { block: self, meta })
    }

    /// Compute all transaction IDs (`txid`) directly from the wire spans without re-serializing.
    pub fn compute_tx_ids(&self) -> Vec<Hash> {
        let mut out = Vec::with_capacity(self.txs.len());
        self.compute_tx_ids_into(&mut out);
        out
    }

    /// Compute all transaction IDs into `out` (reuses capacity).
    pub fn compute_tx_ids_into(&self, out: &mut Vec<Hash>) {
        out.clear();
        out.reserve(self.txs.len());
        for tx in self.txs() {
            out.push(tx.tx_id());
        }
    }

    /// Materialize an owned `(Block, Vec<Vec<Witness>>)` identical to
    /// [`crate::serialization::deserialize_block_with_witnesses`].
    pub fn to_owned_block_and_witnesses(&self) -> (Block, Vec<Vec<Witness>>) {
        let mut txs = Vec::with_capacity(self.txs.len());
        let mut all_wits = Vec::with_capacity(self.txs.len());
        self.materialize_into_vecs(&mut txs, &mut all_wits);
        (
            Block::from_parts(self.header.clone(), txs.into_boxed_slice()),
            all_wits,
        )
    }

    /// Materialize transactions and witnesses into caller-provided scratch `Vec`s.
    pub fn materialize_into_vecs(
        &self,
        txs_out: &mut Vec<Transaction>,
        witnesses_out: &mut Vec<Vec<Witness>>,
    ) {
        txs_out.clear();
        txs_out.reserve(self.txs.len());
        witnesses_out.clear();
        witnesses_out.reserve(self.txs.len());
        for tx_ref in self.txs() {
            let (tx, wits) = tx_ref.to_owned_tx_and_witnesses();
            txs_out.push(tx);
            witnesses_out.push(wits);
        }
    }
}

/// Zero-copy borrowed view of one transaction inside a [`FlatBlock`].
#[derive(Debug, Clone, Copy)]
pub struct FlatTxRef<'a> {
    block: &'a FlatBlock,
    meta: &'a FlatTxMeta,
}

impl<'a> FlatTxRef<'a> {
    #[inline]
    pub fn version(&self) -> u64 {
        self.meta.version as u64
    }

    #[inline]
    pub fn lock_time(&self) -> u64 {
        self.meta.lock_time as u64
    }

    #[inline]
    pub fn is_segwit(&self) -> bool {
        (self.meta.flags & FLAG_SEGWIT) != 0
    }

    /// True if any input in this transaction has a non-empty witness stack.
    #[inline]
    pub fn has_non_empty_witness(&self) -> bool {
        if !self.is_segwit() {
            return false;
        }
        let start = self.meta.input_start as usize;
        let end = start + self.meta.input_len as usize;
        self.block.inputs[start..end]
            .iter()
            .any(|inp| inp.wit_item_len > 0)
    }

    /// Raw wire byte slice for this transaction (`[tx_start .. locktime_off + 4]`).
    #[inline]
    pub fn raw_tx_bytes(&self) -> &'a [u8] {
        let start = self.meta.tx_start as usize;
        let end = self.meta.locktime_off as usize + 4;
        &self.block.raw[start..end]
    }

    /// Non-witness serialized byte spans `(version_4b, body_vin_vout, locktime_4b)` for
    /// zero-copy txid hashing and size accounting.
    #[inline]
    pub fn non_witness_parts(&self) -> (&'a [u8], &'a [u8], &'a [u8]) {
        let raw = self.block.raw.as_ref();
        let v_start = self.meta.tx_start as usize;
        let lt_start = self.meta.locktime_off as usize;
        if self.is_segwit() && (self.meta.input_len > 0 || self.meta.output_len == 0) {
            (
                &raw[v_start..v_start + 4],
                self.meta.non_wit_body.as_slice(raw),
                &raw[lt_start..lt_start + 4],
            )
        } else {
            (
                &raw[v_start..v_start + 4],
                &raw[v_start + 4..lt_start],
                &raw[lt_start..lt_start + 4],
            )
        }
    }

    /// Canonical stripped (non-witness) serialized transaction size in bytes.
    #[inline]
    pub fn stripped_size(&self) -> usize {
        if self.is_segwit() && (self.meta.input_len > 0 || self.meta.output_len == 0) {
            8 + self.meta.non_wit_body.len as usize
        } else {
            self.meta.non_wit_body.len as usize
        }
    }

    /// Canonical BIP141 total serialized size (includes witness framing iff any input has
    /// a non-empty witness stack, matching `transaction_weight_from_stacks`).
    #[inline]
    pub fn total_size(&self) -> usize {
        if self.has_non_empty_witness() {
            (self.meta.locktime_off as usize + 4) - self.meta.tx_start as usize
        } else {
            self.stripped_size()
        }
    }

    /// BIP141 transaction weight (`3 * stripped_size + total_size`).
    #[inline]
    pub fn weight(&self) -> u64 {
        (self.stripped_size() as u64)
            .saturating_mul(3)
            .saturating_add(self.total_size() as u64)
    }

    /// Compute the BIP141 witness transaction ID (`wtxid`) directly from wire bytes.
    /// Equals [`Self::tx_id`] when the transaction has no non-empty witness stacks.
    #[inline]
    pub fn wtx_id(&self) -> Hash {
        if self.has_non_empty_witness() {
            hash256(self.raw_tx_bytes())
        } else {
            self.tx_id()
        }
    }

    #[inline]
    pub fn input_count(&self) -> usize {
        self.meta.input_len as usize
    }

    #[inline]
    pub fn output_count(&self) -> usize {
        self.meta.output_len as usize
    }

    #[inline]
    pub fn is_coinbase(&self) -> bool {
        self.input_count() == 1
            && self
                .input(0)
                .is_some_and(|i| *i.prevout_hash() == [0u8; 32] && i.prevout_index() == 0xFFFF_FFFF)
    }

    #[inline]
    pub fn input(&self, index: usize) -> Option<FlatInputRef<'a>> {
        if index >= self.meta.input_len as usize {
            return None;
        }
        let meta = &self.block.inputs[self.meta.input_start as usize + index];
        Some(FlatInputRef {
            block: self.block,
            meta,
        })
    }

    #[inline]
    pub fn inputs(&self) -> impl ExactSizeIterator<Item = FlatInputRef<'a>> + 'a {
        let start = self.meta.input_start as usize;
        let end = start + self.meta.input_len as usize;
        let block = self.block;
        block.inputs[start..end]
            .iter()
            .map(move |meta| FlatInputRef { block, meta })
    }

    #[inline]
    pub fn output(&self, index: usize) -> Option<FlatOutputRef<'a>> {
        if index >= self.meta.output_len as usize {
            return None;
        }
        let meta = &self.block.outputs[self.meta.output_start as usize + index];
        Some(FlatOutputRef {
            raw: self.block.raw.as_ref(),
            meta,
        })
    }

    #[inline]
    pub fn outputs(&self) -> impl ExactSizeIterator<Item = FlatOutputRef<'a>> + 'a {
        let start = self.meta.output_start as usize;
        let end = start + self.meta.output_len as usize;
        let raw = self.block.raw.as_ref();
        self.block.outputs[start..end]
            .iter()
            .map(move |meta| FlatOutputRef { raw, meta })
    }

    /// Compute the non-witness double-SHA256 `txid` directly from the wire spans.
    ///
    /// SegWit with inputs, or with zero outputs, hashes version, the non-witness
    /// body, and lock time. Other transactions hash `non_wit_body` as one span.
    ///
    /// Decision: docs/decisions/flat-txid-skips-segwit-witness.md
    #[inline]
    pub fn tx_id(&self) -> Hash {
        let raw = self.block.raw.as_ref();
        if self.is_segwit() && (self.meta.input_len > 0 || self.meta.output_len == 0) {
            let v_start = self.meta.tx_start as usize;
            let lt_start = self.meta.locktime_off as usize;
            let mut hasher = Sha256::new();
            hasher.update(&raw[v_start..v_start + 4]);
            hasher.update(self.meta.non_wit_body.as_slice(raw));
            hasher.update(&raw[lt_start..lt_start + 4]);
            let first = hasher.finalize();
            let second = Sha256::digest(first);
            let mut out = [0u8; 32];
            out.copy_from_slice(&second);
            out
        } else {
            hash256(self.meta.non_wit_body.as_slice(raw))
        }
    }

    /// Materialize an owned `(Transaction, Vec<Witness>)`.
    pub fn to_owned_tx_and_witnesses(&self) -> (Transaction, Vec<Witness>) {
        let mut inputs = TxInputVec::with_capacity(self.input_count());
        let mut witnesses = Vec::with_capacity(self.input_count());
        for inp in self.inputs() {
            inputs.push(TransactionInput {
                prevout: inp.prevout(),
                script_sig: inp.script_sig().to_vec(),
                sequence: inp.sequence(),
            });
            let mut stack = Vec::with_capacity(inp.witness_len());
            for item in inp.witness_items() {
                stack.push(item.to_vec());
            }
            witnesses.push(stack);
        }

        let mut outputs = TxOutputVec::with_capacity(self.output_count());
        for out in self.outputs() {
            outputs.push(TransactionOutput {
                value: out.value(),
                script_pubkey: out.script_pubkey().to_vec(),
            });
        }

        let tx = Transaction {
            version: self.version(),
            inputs,
            outputs,
            lock_time: self.lock_time(),
        };
        (tx, witnesses)
    }
}

/// Zero-copy borrowed view of one transaction input inside a [`FlatBlock`].
#[derive(Debug, Clone, Copy)]
pub struct FlatInputRef<'a> {
    block: &'a FlatBlock,
    meta: &'a FlatInputMeta,
}

impl<'a> FlatInputRef<'a> {
    #[inline]
    pub fn prevout_hash(&self) -> &'a [u8; 32] {
        let off = self.meta.prevout_off as usize;
        self.block.raw[off..off + 32]
            .try_into()
            .expect("prevout_off verified during FlatBlock::parse")
    }

    #[inline]
    pub fn prevout_index(&self) -> u32 {
        let off = self.meta.prevout_off as usize + 32;
        u32::from_le_bytes([
            self.block.raw[off],
            self.block.raw[off + 1],
            self.block.raw[off + 2],
            self.block.raw[off + 3],
        ])
    }

    #[inline]
    pub fn prevout(&self) -> OutPoint {
        OutPoint {
            hash: *self.prevout_hash(),
            index: self.prevout_index(),
        }
    }

    #[inline]
    pub fn sequence(&self) -> u64 {
        self.meta.sequence as u64
    }

    #[inline]
    pub fn script_sig(&self) -> &'a [u8] {
        self.meta.script_sig.as_slice(self.block.raw.as_ref())
    }

    #[inline]
    pub fn witness_len(&self) -> usize {
        self.meta.wit_item_len as usize
    }

    #[inline]
    pub fn witness_item(&self, index: usize) -> Option<&'a [u8]> {
        if index >= self.meta.wit_item_len as usize {
            return None;
        }
        let span = self.block.witness_items[self.meta.wit_item_start as usize + index];
        Some(span.as_slice(self.block.raw.as_ref()))
    }

    #[inline]
    pub fn witness_items(&self) -> impl ExactSizeIterator<Item = &'a [u8]> + 'a {
        let start = self.meta.wit_item_start as usize;
        let end = start + self.meta.wit_item_len as usize;
        let raw = self.block.raw.as_ref();
        self.block.witness_items[start..end]
            .iter()
            .map(move |span| span.as_slice(raw))
    }
}

/// Zero-copy borrowed view of one transaction output inside a [`FlatBlock`].
#[derive(Debug, Clone, Copy)]
pub struct FlatOutputRef<'a> {
    raw: &'a [u8],
    meta: &'a FlatOutputMeta,
}

impl<'a> FlatOutputRef<'a> {
    #[inline]
    pub fn value(&self) -> i64 {
        self.meta.value
    }

    #[inline]
    pub fn script_pubkey(&self) -> &'a [u8] {
        self.meta.script_pubkey.as_slice(self.raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_block_meta_sizes_match_spec() {
        assert_eq!(std::mem::size_of::<ByteSpan>(), 8);
        assert_eq!(std::mem::size_of::<FlatInputMeta>(), 24);
        assert_eq!(std::mem::size_of::<FlatOutputMeta>(), 16);
        assert_eq!(std::mem::size_of::<FlatTxMeta>(), 44);
    }

    #[test]
    fn zero_input_zero_output_extended_segwit_txid_matches_canonical_serialization() {
        use crate::serialization::transaction::serialize_transaction;

        // 80-byte zero header + 1 tx in extended SegWit framing with 0 inputs and 0 outputs:
        // version=1, marker=0x00, flag=0x01, vin_count=0x00, vout_count=0x00, lock_time=0x02000000.
        let mut wire = vec![0u8; 80];
        wire.push(1); // tx_count = 1
        wire.extend_from_slice(&1u32.to_le_bytes());
        wire.extend_from_slice(&[0x00, 0x01, 0x00, 0x00]);
        wire.extend_from_slice(&2u32.to_le_bytes());

        let flat = FlatBlock::parse(Arc::from(wire.as_slice())).expect("parse flat block");
        let (owned_block, _) = flat.to_owned_block_and_witnesses();
        let canonical = serialize_transaction(&owned_block.transactions[0]);
        assert_eq!(
            flat.compute_tx_ids()[0],
            hash256(&canonical),
            "FlatBlock::compute_tx_ids must match canonical non-witness serialization for 0-in 0-out extended SegWit tx"
        );
    }
}
