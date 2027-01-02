//! # blvm-primitives
//!
//! Foundational types, serialization, crypto, and config for Bitcoin consensus and protocol layers.
//!
//! This crate provides the shared foundation that both blvm-consensus and blvm-protocol depend on,
//! enabling parallel compilation and clean separation of concerns.

pub mod block_failure;
pub mod block_view;
pub mod config;
pub mod constants;
pub mod crypto;
pub mod error;
pub mod flat_block;
pub mod ibd_tuning;
pub mod opcodes;
pub mod orange_paper_helpers;
pub mod serialization;
pub mod spec_types;
pub mod types;

// Re-export commonly used items
pub use block_failure::{BlockFailureClass, BlockIdentityFailure, is_block_identity_failure};
pub use block_view::{
    BlockRef, BlockTxIter, InputRef, OutputRef, TxInputIter, TxOutputIter, TxRef, WitnessItemIter,
    WitnessStackRef,
};
pub use config::*;
pub use constants::*;
pub use crypto::*;
pub use error::*;
pub use flat_block::{
    ByteSpan, FlatBlock, FlatInputMeta, FlatInputRef, FlatOutputMeta, FlatOutputRef, FlatTxMeta,
    FlatTxRef,
};
pub use opcodes::*;
pub use serialization::*;
pub use spec_types::{SpecHashMap, SpecVec};
pub use types::*;
