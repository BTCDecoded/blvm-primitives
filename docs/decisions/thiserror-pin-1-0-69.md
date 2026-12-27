# thiserror-pin-1-0-69

Status: current
Symbols: `thiserror`; `ConsensusError`

## Choice

This crate depends on `thiserror` `=1.0.69`. The requirement is an exact pin, not a caret range.

## Because

Live `Cargo.toml` sets `thiserror = "=1.0.69"`. `Cargo.lock` resolves thiserror 1.0.69. `src/error.rs` imports `thiserror::Error` and derives it on `ConsensusError`. Consensus re-exports `blvm_primitives::error` and `ConsensusError`; consensus `Cargo.toml` does not declare `thiserror` itself. Protocol and node pin the same `=1.0.69`. The error messages on `ConsensusError` come from `#[error(...)]` attributes.

A later agent that wrote `thiserror = "1.0"` would let a newer 1.0 patch resolve under the consensus error type. A later agent that replaced the derive with a hand-written `Display` impl would drop this pin's reason, but that is a behavior-facing rewrite this record does not ask for.

## Rejected

A caret or bare `1.0.69` requirement. Dropping `thiserror` while `ConsensusError` still derives `Error`. Pinning a different thiserror patch than protocol and node.

## Falsify

The `thiserror` requirement is no longer `=1.0.69`, or `ConsensusError` no longer derives `thiserror::Error`.

## Anchors

The `thiserror` line in `Cargo.toml`.
`ConsensusError` in `src/error.rs`.
Consensus re-export of `blvm_primitives::error` in the consensus library root.
