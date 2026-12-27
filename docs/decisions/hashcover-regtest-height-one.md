# hashcover-regtest-height-one

Status: current
Symbols: `HASHCOVER_ACTIVATION_MAINNET`; `HASHCOVER_ACTIVATION_TESTNET`; `HASHCOVER_ACTIVATION_REGTEST`

## Choice

In this crate, Hashcover defaults are disabled on mainnet and testnet (`u64::MAX`) and active on regtest from height 1.

## Because

Live `HASHCOVER_ACTIVATION_MAINNET` and `HASHCOVER_ACTIVATION_TESTNET` are `u64::MAX`. Live `HASHCOVER_ACTIVATION_REGTEST` is `1`. The regtest rustdoc says that matches the `bitcoin-hashcover/bitcoin` reference, active from height 1. Consensus activation reads these three constants by network. The test `hashcover_defaults_enable_regtest_at_height_one_only` asserts regtest 1 and the two `u64::MAX` values. BIP54's regtest constant in the same file is `u64::MAX` so BIP54 stays off; Hashcover's regtest default is the opposite choice.

A later agent that set all three to `u64::MAX` would disable Hashcover on regtest. A later agent that set mainnet to 1 would enable Hashcover on mainnet from this crate's default.

## Rejected

Regtest Hashcover default `u64::MAX`. Mainnet or testnet Hashcover default of 1. Copying the BIP54 regtest-off default onto Hashcover.

## Falsify

`HASHCOVER_ACTIVATION_REGTEST` is not 1, or `HASHCOVER_ACTIVATION_MAINNET` or `HASHCOVER_ACTIVATION_TESTNET` is not `u64::MAX`.

## Anchors

`HASHCOVER_ACTIVATION_MAINNET`, `HASHCOVER_ACTIVATION_TESTNET`, and `HASHCOVER_ACTIVATION_REGTEST` in `src/constants.rs`.
Test `hashcover_defaults_enable_regtest_at_height_one_only` in the same file.
Consensus activation match on those constants in the consensus activation source.
