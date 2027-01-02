//! Typed block rejection classification shared across consensus, protocol, and node.
//!
//! Distinguishes three classes of block rejection:
//! - [`BlockFailureClass::Identity`]: the received bytes are not the block named by
//!   the header (merkle mismatch, CVE-2012-2459 mutation, witness commitment /
//!   unexpected witness failure, or a 64-byte stripped tx in a block with no
//!   leading coinbase). Reject the received bytes; do **not** permanently mark
//!   the header hash invalid. Matches Bitcoin Core `BLOCK_MUTATED`.
//! - [`BlockFailureClass::ContextUnavailable`]: local ancestor header, MTP, or
//!   parent linkage was unavailable during validation. Do **not** permanently
//!   mark the header hash invalid.
//! - [`BlockFailureClass::ConsensusInvalid`]: genuine consensus rule failure;
//!   reject and mark the header hash permanently invalid.

/// Identity or malleation failure class (reject bytes, never poison header hash).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockIdentityFailure {
    /// Connect-path merkle root mismatch against block transactions.
    MerkleRootMismatch,
    /// IBD pre-connect merkle root mismatch.
    IbdMerkleRootMismatch,
    /// Post-IBD node/protocol merkle root mismatch.
    NodeMerkleRootMismatch,
    /// Duplicate adjacent hashes at any merkle level (CVE-2012-2459).
    DuplicateMerkleMutation,
    /// Witness data present when SegWit is inactive or without a commitment.
    UnexpectedWitnessData,
    /// Missing or mismatched coinbase witness commitment / reserved value.
    WitnessCommitmentMismatch,
    /// Block has no leading coinbase and at least one 64-byte stripped tx.
    Mutated64ByteNoCoinbase,
}

impl BlockIdentityFailure {
    /// Canonical rejection reason string for this identity failure.
    pub const fn as_reason(self) -> &'static str {
        match self {
            Self::MerkleRootMismatch => "Block merkle root does not match transactions",
            Self::IbdMerkleRootMismatch => "block merkle root does not match transactions",
            Self::NodeMerkleRootMismatch => "Invalid block merkle root",
            Self::DuplicateMerkleMutation => "Duplicate transaction detected (CVE-2012-2459)",
            Self::UnexpectedWitnessData => "unexpected witness data",
            Self::WitnessCommitmentMismatch => "Invalid witness commitment in coinbase transaction",
            Self::Mutated64ByteNoCoinbase => {
                "Block mutated: 64-byte transaction without leading coinbase"
            }
        }
    }

    /// Exact-match parser from a canonical rejection reason string.
    pub fn from_reason(reason: &str) -> Option<Self> {
        match reason {
            "Block merkle root does not match transactions" => Some(Self::MerkleRootMismatch),
            "block merkle root does not match transactions" => Some(Self::IbdMerkleRootMismatch),
            "Invalid block merkle root" => Some(Self::NodeMerkleRootMismatch),
            "Duplicate transaction detected (CVE-2012-2459)" => Some(Self::DuplicateMerkleMutation),
            "unexpected witness data" => Some(Self::UnexpectedWitnessData),
            "Invalid witness commitment in coinbase transaction" => {
                Some(Self::WitnessCommitmentMismatch)
            }
            "Block mutated: 64-byte transaction without leading coinbase" => {
                Some(Self::Mutated64ByteNoCoinbase)
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for BlockIdentityFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_reason())
    }
}

/// Policy classification for a block rejection.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockFailureClass {
    /// Identity / malleation failure: reject the bytes, leave header unmarked.
    Identity(BlockIdentityFailure),
    /// Block timestamp exceeds local clock + 2h (`BLOCK_TIME_FUTURE`): reject
    /// for now, leave header unmarked so it can be accepted once time advances.
    FutureTimestamp,
    /// Local chain context missing (ancestor header / MTP / parent linkage).
    ContextUnavailable,
    /// Consensus rule failure: permanently mark the header hash invalid.
    ConsensusInvalid,
}

impl BlockFailureClass {
    /// Canonical rejection reason for a timestamp more than 2 hours in the future.
    pub const FUTURE_TIMESTAMP_REASON: &'static str = "Block timestamp is too far in the future";

    /// Classify a block rejection reason string.
    ///
    /// Identity and future-timestamp matching are exact; context-unavailable
    /// checks catch local ancestor/linkage lookup errors that should not poison
    /// a header hash.
    pub fn classify(reason: &str) -> Self {
        if let Some(identity) = BlockIdentityFailure::from_reason(reason) {
            return Self::Identity(identity);
        }
        if reason == Self::FUTURE_TIMESTAMP_REASON {
            return Self::FutureTimestamp;
        }
        if reason.contains("missing ancestor header")
            || reason.contains("relative lock time unavailable")
            || reason.contains("prev_block_hash does not match")
        {
            return Self::ContextUnavailable;
        }
        Self::ConsensusInvalid
    }

    /// True only when this failure class should permanently mark the header invalid.
    pub const fn should_mark_header_invalid(self) -> bool {
        matches!(self, Self::ConsensusInvalid)
    }
}

/// True when `reason` is an exact canonical block identity / malleation failure.
pub fn is_block_identity_failure(reason: &str) -> bool {
    BlockIdentityFailure::from_reason(reason).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ValidationResult;

    #[test]
    fn identity_variants_round_trip_exactly() {
        let all = [
            BlockIdentityFailure::MerkleRootMismatch,
            BlockIdentityFailure::IbdMerkleRootMismatch,
            BlockIdentityFailure::NodeMerkleRootMismatch,
            BlockIdentityFailure::DuplicateMerkleMutation,
            BlockIdentityFailure::UnexpectedWitnessData,
            BlockIdentityFailure::WitnessCommitmentMismatch,
            BlockIdentityFailure::Mutated64ByteNoCoinbase,
        ];
        for kind in all {
            let reason = kind.as_reason();
            assert_eq!(BlockIdentityFailure::from_reason(reason), Some(kind));
            assert!(is_block_identity_failure(reason));
            assert_eq!(
                BlockFailureClass::classify(reason),
                BlockFailureClass::Identity(kind)
            );
            assert!(!BlockFailureClass::classify(reason).should_mark_header_invalid());
            let vr = ValidationResult::identity(kind);
            assert_eq!(vr.block_identity_failure(), Some(kind));
            assert!(!vr.should_mark_header_invalid());
        }
    }

    #[test]
    fn non_exact_substrings_are_not_identity() {
        assert!(!is_block_identity_failure(
            "prefix Block merkle root does not match transactions"
        ));
        assert!(!is_block_identity_failure(
            "Block merkle root does not match transactions extra"
        ));
        assert_eq!(
            BlockFailureClass::classify("First transaction must be coinbase"),
            BlockFailureClass::ConsensusInvalid
        );
        assert!(
            ValidationResult::Invalid("First transaction must be coinbase".into())
                .should_mark_header_invalid()
        );
        assert_eq!(
            BlockFailureClass::classify(BlockFailureClass::FUTURE_TIMESTAMP_REASON),
            BlockFailureClass::FutureTimestamp
        );
        assert!(!BlockFailureClass::FutureTimestamp.should_mark_header_invalid());
        assert_eq!(
            BlockFailureClass::classify("missing ancestor header at height 10"),
            BlockFailureClass::ContextUnavailable
        );
        assert!(!ValidationResult::Valid.should_mark_header_invalid());
    }
}
