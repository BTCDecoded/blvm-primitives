# bip16-always-on-test-regtest

Status: current
Symbols: `BIP16_P2SH_ACTIVATION_TESTNET`; `BIP16_P2SH_ACTIVATION_REGTEST`; `BIP16_P2SH_ACTIVATION_MAINNET`

## Choice

BIP16 is active from height 0 on testnet and regtest. Mainnet BIP16 stays at 173_805.

## Because

Live `BIP16_P2SH_ACTIVATION_TESTNET` and `BIP16_P2SH_ACTIVATION_REGTEST` are 0. Live `BIP16_P2SH_ACTIVATION_MAINNET` is 173_805. Consensus `is_fork_active(ForkId::Bip16)` is `height >=` the stored height, with no `u64::MAX` test, so 0 means active at genesis. The rustdocs say BIP16 is always active on testnet and regtest. Signet and testnet4 reuse the regtest constant. CTV and CSFS also store 0 on some networks, but those forks remap 0 to `u64::MAX` in the table. BIP16 does not.

A later agent that copied the mainnet height onto testnet or regtest would leave P2SH off until 173_805 on those networks. A later agent that treated 0 as disabled, the way CTV 0 is remapped, would turn BIP16 off on testnet and regtest.

## Rejected

Testnet or regtest BIP16 height 173_805. Treating BIP16 height 0 as disabled. A `u64::MAX` test on `ForkId::Bip16`.

## Falsify

`BIP16_P2SH_ACTIVATION_TESTNET` or `BIP16_P2SH_ACTIVATION_REGTEST` is not 0, or a testnet table reports BIP16 inactive at height 0.

## Anchors

`BIP16_P2SH_ACTIVATION_MAINNET`, `BIP16_P2SH_ACTIVATION_TESTNET`, and `BIP16_P2SH_ACTIVATION_REGTEST` in `src/constants.rs`.
Consensus `is_fork_active` for `ForkId::Bip16` in the consensus activation source.
