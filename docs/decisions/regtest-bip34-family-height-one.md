# regtest-bip34-family-height-one

Status: current
Symbols: `BIP34_ACTIVATION_REGTEST`; `BIP66_ACTIVATION_REGTEST`; `BIP65_ACTIVATION_REGTEST`; `BIP112_CSV_ACTIVATION_REGTEST`

## Choice

On regtest, BIP34, BIP66, BIP65, and BIP112 activate at height 1. The genesis block stays outside those four rules.

## Because

Live `BIP34_ACTIVATION_REGTEST`, `BIP66_ACTIVATION_REGTEST`, `BIP65_ACTIVATION_REGTEST`, and `BIP112_CSV_ACTIVATION_REGTEST` are 1. Consensus `is_fork_active` for those forks is `height >=` the stored height, so height 0 fails and height 1 passes. The BIP34 rustdoc says Core activates BIP34 at height 1 on regtest so the version-1 genesis stays valid. Hashcover on regtest also starts at 1, which `hashcover-regtest-height-one` records. BIP16 on regtest is 0. Consensus stores BIP147, SegWit, and Taproot as 0 on regtest; those zeros are not these constants.

The consensus test `regtest_buried_deployments_start_at_height_one` asserts the four table fields are 1 and that genesis is inactive while height 1 is active.

A later agent that set these four constants to 0 would apply BIP34, strict DER, CLTV, and CSV to the genesis block. A later agent that set them to `u64::MAX` would leave those rules off on regtest.

## Rejected

Regtest activation 0 for BIP34, BIP66, BIP65, or BIP112. `u64::MAX` for those four on regtest. Copying the BIP147/SegWit/Taproot regtest zeros onto this family.

## Falsify

Any of the four regtest constants is not 1, or a regtest table reports BIP34 active at height 0.

## Anchors

`BIP34_ACTIVATION_REGTEST`, `BIP66_ACTIVATION_REGTEST`, `BIP65_ACTIVATION_REGTEST`, and `BIP112_CSV_ACTIVATION_REGTEST` in `src/constants.rs`.
Consensus `from_network_and_bip54_override` and test `regtest_buried_deployments_start_at_height_one` in the consensus activation source.
