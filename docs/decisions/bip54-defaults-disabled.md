# bip54-defaults-disabled

Status: current
Symbols: `BIP54_ACTIVATION_MAINNET`; `BIP54_ACTIVATION_TESTNET`; `BIP54_ACTIVATION_REGTEST`

## Choice

BIP54 defaults are `u64::MAX` on mainnet, testnet, and regtest. The rules stay off until an override sets a height.

## Because

Live `BIP54_ACTIVATION_MAINNET`, `BIP54_ACTIVATION_TESTNET`, and `BIP54_ACTIVATION_REGTEST` are `u64::MAX`. Consensus `is_bip54_active_at` and `is_fork_active(ForkId::Bip54)` treat `u64::MAX` as disabled. Signet and testnet4 also store `u64::MAX` in the table. The regtest rustdoc says `u64::MAX` so regtest matches mainnet and testnet, and a lower override can turn BIP54 on for tests. Hashcover on regtest starts at 1, which `hashcover-regtest-height-one` records. BIP54 does not follow that pattern. The consensus test `test_is_bip54_active_mainnet_activation_height` asserts BIP54 is inactive at `BIP54_ACTIVATION_MAINNET`.

A later agent that set regtest BIP54 to 0 would enforce Consensus Cleanup on every regtest block by default. A later agent that set mainnet to 0 would reject pre-activation blocks that BIP54 would make invalid.

## Rejected

Regtest BIP54 height 0 by default. Mainnet or testnet BIP54 height 0. Copying the Hashcover regtest-on default onto BIP54.

## Falsify

Any of the three `BIP54_ACTIVATION_*` constants is not `u64::MAX`, or `is_bip54_active_at` returns true on mainnet with no override.

## Anchors

`BIP54_ACTIVATION_MAINNET`, `BIP54_ACTIVATION_TESTNET`, and `BIP54_ACTIVATION_REGTEST` in `src/constants.rs`.
Consensus `is_bip54_active_at` and `from_network_and_bip54_override` in the consensus sources.
