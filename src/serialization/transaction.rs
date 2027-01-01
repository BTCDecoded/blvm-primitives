//! Transaction wire format serialization/deserialization
//!
//! Bitcoin transaction wire format specification.
//! Must match Bitcoin protocol serialization exactly for consensus compatibility.

use super::varint::{decode_varint, encode_varint};
use crate::error::{ConsensusError, Result};
use crate::types::*;
use std::borrow::Cow;

#[cfg(feature = "production")]
use smallvec::SmallVec;

/// Error type for transaction parsing failures
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionParseError {
    InsufficientBytes,
    InvalidVersion,
    InvalidInputCount,
    InvalidOutputCount,
    InvalidScriptLength,
    InvalidLockTime,
    /// Witness flag is set and every input stack is empty.
    SuperfluousWitness,
    /// Witness stack count is larger than the bytes left in the transaction.
    WitnessStackCount,
}

impl std::fmt::Display for TransactionParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionParseError::InsufficientBytes => {
                write!(f, "Insufficient bytes to parse transaction")
            }
            TransactionParseError::InvalidVersion => write!(f, "Invalid transaction version"),
            TransactionParseError::InvalidInputCount => write!(f, "Invalid input count"),
            TransactionParseError::InvalidOutputCount => write!(f, "Invalid output count"),
            TransactionParseError::InvalidScriptLength => write!(f, "Invalid script length"),
            TransactionParseError::InvalidLockTime => write!(f, "Invalid lock time"),
            TransactionParseError::SuperfluousWitness => {
                write!(f, "Witness flag set but every witness stack is empty")
            }
            TransactionParseError::WitnessStackCount => {
                write!(f, "Witness stack count exceeds the remaining bytes")
            }
        }
    }
}

impl std::error::Error for TransactionParseError {}

#[inline]
pub(crate) fn checked_slice_end(offset: usize, len: u64) -> Result<usize> {
    let len = usize::try_from(len).map_err(|_| {
        ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::InvalidScriptLength.to_string(),
        ))
    })?;
    offset.checked_add(len).ok_or_else(|| {
        ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::InsufficientBytes.to_string(),
        ))
    })
}

/// After the 4-byte `version`, read the compact input count and optional segwit wrapper.
///
/// The first varint is always the input count. If it is zero, the next byte is the
/// optional-features flag. Flag `1` means BIP141 extended encoding; the real input-count
/// varint follows. Flag `0` means `vin` and `vout` stay empty and no output-count varint
/// appears before `lock_time`. Do not detect SegWit by peeking `0x00 0x01` before that
/// first varint: compact encoding of the input count is not always a single `0x00` byte.
///
/// Decision: docs/decisions/tx-input-count-after-version.md
pub(crate) fn read_tx_input_count_after_version(
    data: &[u8],
    mut offset: usize,
) -> Result<(bool, u64, usize, bool)> {
    let (mut input_count, varint_len) = decode_varint(&data[offset..])?;
    offset += varint_len;

    // Wire parse cap is 1_000_000, not MAX_INPUTS (100_000).
    // Decision: docs/decisions/wire-count-cap-one-million.md
    if input_count > 1_000_000 {
        return Err(ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::InvalidInputCount.to_string(),
        )));
    }

    let mut is_segwit = false;
    // When true, Bitcoin Core left vout empty without reading a vector length (flag byte was 0).
    let mut implicit_empty_outputs = false;

    if input_count == 0 {
        if offset >= data.len() {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        let flag = data[offset];
        offset += 1;

        if flag == 0 {
            implicit_empty_outputs = true;
            return Ok((false, 0, offset, implicit_empty_outputs));
        }

        if flag != 1 {
            return Err(ConsensusError::Serialization(Cow::Owned(format!(
                "Unsupported segwit transaction flag: {flag}"
            ))));
        }

        is_segwit = true;

        let (ic2, vl2) = decode_varint(&data[offset..])?;
        offset += vl2;
        if ic2 > 1_000_000 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InvalidInputCount.to_string(),
            )));
        }
        input_count = ic2;
    }

    Ok((is_segwit, input_count, offset, implicit_empty_outputs))
}

/// Serialize a transaction to Bitcoin wire format
#[inline(always)]
pub fn serialize_transaction(tx: &Transaction) -> Vec<u8> {
    let mut result = Vec::new();
    serialize_transaction_append(&mut result, tx);
    result
}

/// Append serialized transaction to buffer (shared logic for into/inner).
///
/// When `vin` is empty and `vout` is non-empty, write dummy empty `vin`, flag `0x01`,
/// the real input count, then `vout`. Legacy `compact_size(0) || compact_size(n)` would
/// serialize as `0x00 0x01…`, which the witness-aware deserializer reads as empty `vin`
/// plus flag `0x01`, not as the output count.
///
/// Decision: docs/decisions/empty-vin-extended-framing.md
#[inline(always)]
fn serialize_transaction_append(result: &mut Vec<u8>, tx: &Transaction) {
    result.extend_from_slice(&(tx.version as u32).to_le_bytes());

    if tx.inputs.is_empty() && !tx.outputs.is_empty() {
        result.extend_from_slice(&encode_varint(0));
        result.push(0x01);
        result.extend_from_slice(&encode_varint(tx.inputs.len() as u64));
    } else {
        result.extend_from_slice(&encode_varint(tx.inputs.len() as u64));
    }

    for input in &tx.inputs {
        result.extend_from_slice(&input.prevout.hash);
        result.extend_from_slice(&input.prevout.index.to_le_bytes());
        result.extend_from_slice(&encode_varint(input.script_sig.len() as u64));
        result.extend_from_slice(&input.script_sig);
        result.extend_from_slice(&(input.sequence as u32).to_le_bytes());
    }

    result.extend_from_slice(&encode_varint(tx.outputs.len() as u64));

    for output in &tx.outputs {
        result.extend_from_slice(&(output.value as u64).to_le_bytes());
        result.extend_from_slice(&encode_varint(output.script_pubkey.len() as u64));
        result.extend_from_slice(&output.script_pubkey);
    }

    result.extend_from_slice(&(tx.lock_time as u32).to_le_bytes());
}

/// Serialize transaction into an existing buffer
#[inline(always)]
pub fn serialize_transaction_into(dst: &mut Vec<u8>, tx: &Transaction) -> usize {
    dst.clear();
    serialize_transaction_append(dst, tx);
    dst.len()
}

/// Serialize a transaction in SegWit wire format.
///
/// A witness slice whose length is not the input count is an error.
/// When the transaction has inputs and every stack is empty, emit the legacy
/// transaction. A witness flag with only empty stacks is not a legal encoding.
///
/// Decision: docs/decisions/empty-stacks-legacy-serialize.md
pub fn serialize_transaction_with_witness(
    tx: &Transaction,
    witnesses: &[Witness],
) -> Result<Vec<u8>> {
    if witnesses.len() != tx.inputs.len() {
        return Err(ConsensusError::TransactionValidation(
            format!(
                "witness count {} must match input count {}",
                witnesses.len(),
                tx.inputs.len()
            )
            .into(),
        ));
    }
    // Zero-input extended framing is unchanged: that transaction has no stacks to attach.
    if !tx.inputs.is_empty() && witnesses.iter().all(|stack| stack.is_empty()) {
        return Ok(serialize_transaction(tx));
    }
    let mut result = Vec::new();
    result.extend_from_slice(&(tx.version as u32).to_le_bytes());
    result.push(0x00);
    result.push(0x01);
    result.extend_from_slice(&encode_varint(tx.inputs.len() as u64));
    for input in &tx.inputs {
        result.extend_from_slice(&input.prevout.hash);
        result.extend_from_slice(&input.prevout.index.to_le_bytes());
        result.extend_from_slice(&encode_varint(input.script_sig.len() as u64));
        result.extend_from_slice(&input.script_sig);
        result.extend_from_slice(&(input.sequence as u32).to_le_bytes());
    }
    result.extend_from_slice(&encode_varint(tx.outputs.len() as u64));
    for output in &tx.outputs {
        result.extend_from_slice(&(output.value as u64).to_le_bytes());
        result.extend_from_slice(&encode_varint(output.script_pubkey.len() as u64));
        result.extend_from_slice(&output.script_pubkey);
    }
    for witness in witnesses {
        result.extend_from_slice(&encode_varint(witness.len() as u64));
        for element in witness {
            result.extend_from_slice(&encode_varint(element.len() as u64));
            result.extend_from_slice(element);
        }
    }
    result.extend_from_slice(&(tx.lock_time as u32).to_le_bytes());
    Ok(result)
}

/// Deserialize a transaction from Bitcoin wire format.
///
/// Witness data (if present) is validated but not returned; use
/// [`deserialize_transaction_with_witness`] when witness stacks are needed.
pub fn deserialize_transaction(data: &[u8]) -> Result<Transaction> {
    deserialize_transaction_with_witness(data).map(|(tx, _, _)| tx)
}

// ── Private parsing helpers ───────────────────────────────────────────────────

/// The concrete vector type used for transaction inputs/outputs at runtime.
/// SmallVec in production builds to avoid heap allocation for ≤2 elements;
/// plain Vec in non-production builds for simplicity.
#[cfg(feature = "production")]
type TxInputVec = SmallVec<[TransactionInput; 2]>;
#[cfg(not(feature = "production"))]
type TxInputVec = Vec<TransactionInput>;

#[cfg(feature = "production")]
type TxOutputVec = SmallVec<[TransactionOutput; 2]>;
#[cfg(not(feature = "production"))]
type TxOutputVec = Vec<TransactionOutput>;

/// Parse `count` transaction inputs starting at `*offset`, advancing it in place.
#[inline]
fn parse_inputs(data: &[u8], offset: &mut usize, count: u64) -> Result<TxInputVec> {
    let mut inputs = TxInputVec::new();

    for _ in 0..count {
        if data.len() < *offset + 36 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&data[*offset..*offset + 32]);
        *offset += 32;

        let index = u32::from_le_bytes([
            data[*offset],
            data[*offset + 1],
            data[*offset + 2],
            data[*offset + 3],
        ]);
        *offset += 4;

        let (script_len, varint_len) = decode_varint(&data[*offset..])?;
        *offset += varint_len;

        let script_sig_end = checked_slice_end(*offset, script_len)?;
        if data.len() < script_sig_end {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        let script_sig = data[*offset..script_sig_end].to_vec();
        *offset = script_sig_end;

        if data.len() < *offset + 4 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        // Sequence is four unsigned bytes. Sign-extending would turn
        // SEQUENCE_FINAL (`0xffffffff`) into a mismatched field.
        // Decision: docs/decisions/sequence-unsigned-u32.md
        let sequence = u32::from_le_bytes([
            data[*offset],
            data[*offset + 1],
            data[*offset + 2],
            data[*offset + 3],
        ]) as u64;
        *offset += 4;

        inputs.push(TransactionInput {
            prevout: OutPoint { hash, index },
            script_sig,
            sequence,
        });
    }

    Ok(inputs)
}

/// Read the output-count varint (or return 0 on implicit-empty-outputs), then parse
/// all transaction outputs, advancing `*offset` in place.
///
/// Each value is eight signed bytes. A negative amount stays negative so
/// consensus can reject it. Decision: docs/decisions/output-value-signed-i64.md
#[inline]
fn parse_outputs(
    data: &[u8],
    offset: &mut usize,
    implicit_empty_outputs: bool,
) -> Result<TxOutputVec> {
    let output_count = if implicit_empty_outputs {
        0
    } else {
        let (output_count, varint_len) = decode_varint(&data[*offset..])?;
        *offset += varint_len;

        if output_count > 1_000_000 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InvalidOutputCount.to_string(),
            )));
        }
        output_count
    };

    let mut outputs = TxOutputVec::new();

    for _ in 0..output_count {
        if data.len() < *offset + 8 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        let value = i64::from_le_bytes([
            data[*offset],
            data[*offset + 1],
            data[*offset + 2],
            data[*offset + 3],
            data[*offset + 4],
            data[*offset + 5],
            data[*offset + 6],
            data[*offset + 7],
        ]);
        *offset += 8;

        let (script_len, varint_len) = decode_varint(&data[*offset..])?;
        *offset += varint_len;

        let script_pubkey_end = checked_slice_end(*offset, script_len)?;
        if data.len() < script_pubkey_end {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        let script_pubkey = data[*offset..script_pubkey_end].to_vec();
        *offset = script_pubkey_end;

        outputs.push(TransactionOutput {
            value,
            script_pubkey,
        });
    }

    Ok(outputs)
}

// ─────────────────────────────────────────────────────────────────────────────

/// Deserialize a transaction, returning (tx, bytes_consumed). Convenience wrapper that discards witness data.
pub fn deserialize_transaction_with_offset(data: &[u8]) -> Result<(Transaction, usize)> {
    let (tx, _witnesses, bytes_consumed) = deserialize_transaction_with_witness(data)?;
    Ok((tx, bytes_consumed))
}

/// Deserialize a transaction from Bitcoin wire format, returning transaction, witness, and bytes consumed
pub fn deserialize_transaction_with_witness(
    data: &[u8],
) -> Result<(Transaction, Vec<Witness>, usize)> {
    let mut offset = 0;

    if data.len() < offset + 4 {
        return Err(ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::InsufficientBytes.to_string(),
        )));
    }
    // The wire version is four unsigned bytes. Sign-extending into the u64
    // field turned `0xffffffff` into `u64::MAX`.
    // Decision: docs/decisions/tx-version-unsigned-u32.md
    let version = u32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ]) as u64;
    offset += 4;

    let (is_segwit, input_count, mut offset, implicit_empty_outputs) =
        read_tx_input_count_after_version(data, offset)?;

    let inputs = parse_inputs(data, &mut offset, input_count)?;
    let outputs = parse_outputs(data, &mut offset, implicit_empty_outputs)?;

    let mut all_witnesses: Vec<Witness> = Vec::new();
    if is_segwit {
        for _ in 0..input_count {
            let (stack_count, varint_len) = decode_varint(&data[offset..])?;
            offset += varint_len;
            // Each item needs at least one length byte. A larger count cannot
            // be encoded in the bytes that remain, so reject it before the loop.
            if stack_count > data.len().saturating_sub(offset) as u64 {
                return Err(ConsensusError::Serialization(Cow::Owned(
                    TransactionParseError::WitnessStackCount.to_string(),
                )));
            }

            let mut witness_stack: Witness = Vec::with_capacity(stack_count as usize);
            for _ in 0..stack_count {
                let (item_len, varint_len) = decode_varint(&data[offset..])?;
                offset += varint_len;

                let item_end = checked_slice_end(offset, item_len)?;
                if data.len() < item_end {
                    return Err(ConsensusError::Serialization(Cow::Owned(
                        TransactionParseError::InsufficientBytes.to_string(),
                    )));
                }
                if item_end == offset {
                    witness_stack.push(Vec::new());
                } else {
                    witness_stack.push(data[offset..item_end].to_vec());
                }
                offset = item_end;
            }
            all_witnesses.push(witness_stack);
        }
        // BIP144: the witness flag requires at least one non-empty stack.
        // A stack that contains an empty item still counts. This is not
        // IsWitnessEmpty, which also treats all-empty items as empty.
        // Decision: docs/decisions/witness-empty-item-still-counts.md
        if input_count > 0 && all_witnesses.iter().all(|stack| stack.is_empty()) {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::SuperfluousWitness.to_string(),
            )));
        }
    } else {
        for _ in 0..input_count {
            all_witnesses.push(Vec::new());
        }
    }

    if data.len() < offset + 4 {
        return Err(ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::InsufficientBytes.to_string(),
        )));
    }
    // Lock time is four unsigned bytes. Sign-extending would mishandle a
    // high-bit Unix time. Decision: docs/decisions/lock-time-unsigned-u32.md
    let lock_time = u32::from_le_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ]) as u64;
    offset += 4;

    let tx = Transaction {
        version,
        inputs,
        outputs,
        lock_time,
    };

    Ok((tx, all_witnesses, offset))
}

/// Borrowed output scripts from one wire transaction.
///
/// The walk uses the same framing as [`deserialize_transaction_with_witness`].
pub fn output_script_pubkey_slices_from_wire_tx(data: &[u8]) -> Result<(Vec<&[u8]>, usize)> {
    if data.len() < 4 {
        return Err(ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::InsufficientBytes.to_string(),
        )));
    }
    let (is_segwit, input_count, mut offset, implicit_empty_outputs) =
        read_tx_input_count_after_version(data, 4)?;
    skip_input_bodies(data, &mut offset, input_count)?;
    let scripts = take_output_scripts(data, &mut offset, implicit_empty_outputs)?;
    if is_segwit {
        skip_witness_bodies(data, &mut offset, input_count)?;
    }
    if data.len() < offset + 4 {
        return Err(ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::InsufficientBytes.to_string(),
        )));
    }
    offset += 4;
    Ok((scripts, offset))
}

fn skip_input_bodies(data: &[u8], offset: &mut usize, count: u64) -> Result<()> {
    for _ in 0..count {
        if data.len() < *offset + 36 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        *offset += 36;
        let (script_len, varint_len) = decode_varint(&data[*offset..])?;
        *offset += varint_len;
        let script_sig_end = checked_slice_end(*offset, script_len)?;
        if data.len() < script_sig_end {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        *offset = script_sig_end;
        if data.len() < *offset + 4 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        *offset += 4;
    }
    Ok(())
}

fn take_output_scripts<'a>(
    data: &'a [u8],
    offset: &mut usize,
    implicit_empty_outputs: bool,
) -> Result<Vec<&'a [u8]>> {
    let output_count = if implicit_empty_outputs {
        0
    } else {
        let (output_count, varint_len) = decode_varint(&data[*offset..])?;
        *offset += varint_len;
        if output_count > 1_000_000 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InvalidOutputCount.to_string(),
            )));
        }
        output_count
    };
    let mut scripts = Vec::with_capacity(usize::try_from(output_count).unwrap_or(0));
    for _ in 0..output_count {
        if data.len() < *offset + 8 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        *offset += 8;
        let (script_len, varint_len) = decode_varint(&data[*offset..])?;
        *offset += varint_len;
        let script_end = checked_slice_end(*offset, script_len)?;
        if data.len() < script_end {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::InsufficientBytes.to_string(),
            )));
        }
        scripts.push(&data[*offset..script_end]);
        *offset = script_end;
    }
    Ok(scripts)
}

fn skip_witness_bodies(data: &[u8], offset: &mut usize, input_count: u64) -> Result<()> {
    let mut any_stack = false;
    for _ in 0..input_count {
        let (stack_count, varint_len) = decode_varint(&data[*offset..])?;
        *offset += varint_len;
        if stack_count > data.len().saturating_sub(*offset) as u64 {
            return Err(ConsensusError::Serialization(Cow::Owned(
                TransactionParseError::WitnessStackCount.to_string(),
            )));
        }
        if stack_count > 0 {
            any_stack = true;
        }
        for _ in 0..stack_count {
            let (item_len, varint_len) = decode_varint(&data[*offset..])?;
            *offset += varint_len;
            let item_end = checked_slice_end(*offset, item_len)?;
            if data.len() < item_end {
                return Err(ConsensusError::Serialization(Cow::Owned(
                    TransactionParseError::InsufficientBytes.to_string(),
                )));
            }
            *offset = item_end;
        }
    }
    if input_count > 0 && !any_stack {
        return Err(ConsensusError::Serialization(Cow::Owned(
            TransactionParseError::SuperfluousWitness.to_string(),
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_deserialize_round_trip() {
        let tx = Transaction {
            version: 1,
            inputs: crate::tx_inputs![TransactionInput {
                prevout: OutPoint {
                    hash: [1; 32],
                    index: 0
                },
                script_sig: vec![0x51],
                sequence: 0xffffffff,
            }],
            outputs: crate::tx_outputs![TransactionOutput {
                value: 5000000000,
                script_pubkey: vec![0x51],
            }],
            lock_time: 0,
        };

        let serialized = serialize_transaction(&tx);
        let deserialized = deserialize_transaction(&serialized).unwrap();

        assert_eq!(deserialized.version, tx.version);
        assert_eq!(deserialized.inputs.len(), tx.inputs.len());
        assert_eq!(deserialized.outputs.len(), tx.outputs.len());
        assert_eq!(deserialized.lock_time, tx.lock_time);
    }

    /// Bitcoin Core: empty `vin` + flag `0` implies empty `vout` without a separate output-count read.
    #[test]
    fn empty_tx_round_trip_matches_double_zero_preamble() {
        let tx = Transaction {
            version: 1,
            inputs: crate::tx_inputs![],
            outputs: crate::tx_outputs![],
            lock_time: 0,
        };
        let bytes = serialize_transaction(&tx);
        let back = deserialize_transaction(&bytes).unwrap();
        assert_eq!(back.version, tx.version);
        assert!(back.inputs.is_empty());
        assert!(back.outputs.is_empty());
        assert_eq!(back.lock_time, tx.lock_time);
        // version(4) + vin=0 + flags=0 + locktime(4) — two 0x00 bytes after version
        assert_eq!(&bytes[4..6], &[0u8, 0u8]);
    }

    #[test]
    fn zero_inputs_one_output_round_trips_extended_framing() {
        let tx = Transaction {
            version: 2,
            inputs: crate::tx_inputs![],
            outputs: crate::tx_outputs![TransactionOutput {
                value: 1000,
                script_pubkey: vec![0x51],
            }],
            lock_time: 0x11223344,
        };
        let bytes = serialize_transaction(&tx);
        let back = deserialize_transaction(&bytes).unwrap();
        assert_eq!(back.version, tx.version);
        assert!(back.inputs.is_empty());
        assert_eq!(back.outputs.len(), 1);
        assert_eq!(back.outputs[0].value, 1000);
        assert_eq!(back.lock_time, tx.lock_time);
        // version(4) + 0x00 dummy vin + 0x01 flag + 0x00 real ic + vout count + ...
        assert_eq!(&bytes[4..8], &[0u8, 1, 0, 1]);
    }

    #[test]
    fn high_bit_version_stays_in_the_low_32_bits() {
        let tx = Transaction {
            version: 0xffff_ffff,
            inputs: crate::tx_inputs![],
            outputs: crate::tx_outputs![],
            lock_time: 0,
        };
        let bytes = serialize_transaction(&tx);
        assert_eq!(&bytes[0..4], &[0xff, 0xff, 0xff, 0xff]);
        let back = deserialize_transaction(&bytes).unwrap();
        assert_eq!(back.version, 0xffff_ffff);
        assert!(back.version >= 2);

        let witness_bytes = serialize_transaction_with_witness(&tx, &[]).unwrap();
        assert_eq!(&witness_bytes[0..4], &[0xff, 0xff, 0xff, 0xff]);
        let (witness_back, stacks, _) =
            deserialize_transaction_with_witness(&witness_bytes).unwrap();
        assert_eq!(witness_back.version, 0xffff_ffff);
        assert!(stacks.is_empty());
    }

    #[test]
    fn witness_flag_with_only_empty_stacks_does_not_decode() {
        // version 1, marker, flag, one input, one empty output, empty witness stack, locktime 0.
        let bytes = hex_bytes(
            "0100000000010100000000000000000000000000000000000000000000000000\
             00000000000000ffffffff00ffffffff010000000000000000000000000000",
        );
        let err = deserialize_transaction_with_witness(&bytes).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("every witness stack is empty"),
            "unexpected error: {msg}"
        );
    }

    #[test]
    fn witness_stack_count_past_remaining_bytes_is_rejected() {
        let tx = Transaction {
            version: 1,
            inputs: crate::tx_inputs![TransactionInput {
                prevout: OutPoint {
                    hash: [0; 32],
                    index: 0xffffffff,
                },
                script_sig: vec![],
                sequence: 0xffffffff,
            }],
            outputs: crate::tx_outputs![TransactionOutput {
                value: 0,
                script_pubkey: vec![],
            }],
            lock_time: 0,
        };
        let mut bytes = serialize_transaction_with_witness(&tx, &[vec![vec![0x51]]]).unwrap();
        // Replace the one-item stack count with 65535 and drop the item bytes,
        // leaving only the 4-byte lock time.
        let locktime = bytes.split_off(bytes.len() - 4);
        // The honest encoding ends with stack_count=1, item_len=1, item, locktime.
        bytes.truncate(bytes.len() - 3);
        bytes.extend_from_slice(&[0xfd, 0xff, 0xff]);
        bytes.extend_from_slice(&locktime);
        let err = deserialize_transaction_with_witness(&bytes).unwrap_err();
        assert!(
            err.to_string().contains("stack count exceeds"),
            "unexpected error: {err}"
        );
        let walk = output_script_pubkey_slices_from_wire_tx(&bytes).unwrap_err();
        assert!(
            walk.to_string().contains("stack count exceeds"),
            "unexpected walk error: {walk}"
        );
    }

    #[test]
    fn witness_stack_of_one_empty_item_still_decodes() {
        let tx = Transaction {
            version: 1,
            inputs: crate::tx_inputs![TransactionInput {
                prevout: OutPoint {
                    hash: [0; 32],
                    index: 0xffffffff,
                },
                script_sig: vec![],
                sequence: 0xffffffff,
            }],
            outputs: crate::tx_outputs![TransactionOutput {
                value: 0,
                script_pubkey: vec![],
            }],
            lock_time: 0,
        };
        let bytes = serialize_transaction_with_witness(&tx, &[vec![vec![]]]).unwrap();
        let (back, stacks, consumed) = deserialize_transaction_with_witness(&bytes).unwrap();
        assert_eq!(consumed, bytes.len());
        assert_eq!(back.inputs.len(), 1);
        assert_eq!(stacks.len(), 1);
        assert_eq!(stacks[0].len(), 1);
        assert!(stacks[0][0].is_empty());
    }

    #[test]
    fn empty_stacks_serialize_without_the_witness_flag() {
        let tx = Transaction {
            version: 1,
            inputs: crate::tx_inputs![TransactionInput {
                prevout: OutPoint {
                    hash: [2; 32],
                    index: 1,
                },
                script_sig: vec![0x51],
                sequence: 0xfffffffe,
            }],
            outputs: crate::tx_outputs![TransactionOutput {
                value: 50,
                script_pubkey: vec![0x51],
            }],
            lock_time: 0,
        };
        let with_empty = serialize_transaction_with_witness(&tx, &[Vec::new()]).unwrap();
        let legacy = serialize_transaction(&tx);
        assert_eq!(with_empty, legacy);
        let (back, stacks, _) = deserialize_transaction_with_witness(&with_empty).unwrap();
        assert_eq!(back.inputs.len(), 1);
        assert!(stacks[0].is_empty());
    }

    #[test]
    fn witness_count_mismatch_is_an_error() {
        let tx = Transaction {
            version: 1,
            inputs: crate::tx_inputs![TransactionInput {
                prevout: OutPoint {
                    hash: [3; 32],
                    index: 0,
                },
                script_sig: vec![],
                sequence: 0xffffffff,
            }],
            outputs: crate::tx_outputs![TransactionOutput {
                value: 1,
                script_pubkey: vec![],
            }],
            lock_time: 0,
        };
        assert!(serialize_transaction_with_witness(&tx, &[]).is_err());
        assert!(serialize_transaction_with_witness(&tx, &[vec![vec![1]], vec![vec![2]]]).is_err());
        assert!(serialize_transaction_with_witness(&tx, &[vec![vec![1]]]).is_ok());
    }

    fn hex_bytes(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }
}
