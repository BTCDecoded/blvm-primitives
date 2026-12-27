# csv-testnet-later-than-mainnet

Status: current
Symbols: `BIP112_CSV_ACTIVATION_TESTNET`; `BIP112_CSV_ACTIVATION_MAINNET`

## Choice

CSV on testnet activates at 770_112. That height is later than mainnet CSV at 419_328.

## Because

Live `BIP112_CSV_ACTIVATION_TESTNET` is 770_112. Live `BIP112_CSV_ACTIVATION_MAINNET` is 419_328. The testnet rustdoc says CSV activates later than mainnet, unlike some other deployments. Consensus `from_network` copies the testnet constant into the table, and `fork_table_testnet_matches_primitives` asserts `t.bip112` equals `BIP112_CSV_ACTIVATION_TESTNET`. Testnet CLTV is 581_885, which is also not the mainnet CLTV height. Copying the mainnet CSV height onto testnet would turn CSV on for a long stretch of testnet history that Core still treats as pre-CSV.

A later agent that reused 419_328 on testnet would disagree with Core's testnet3 CSV height. A later agent that set testnet CSV to 0 would apply CSV from genesis.

## Rejected

Testnet CSV height 419_328. Testnet CSV height 0. Treating CSV as activating at the same height on every network.

## Falsify

`BIP112_CSV_ACTIVATION_TESTNET` is not 770_112, or a testnet activation table stores a different `bip112` height.

## Anchors

`BIP112_CSV_ACTIVATION_TESTNET` and `BIP112_CSV_ACTIVATION_MAINNET` in `src/constants.rs`.
Consensus test `fork_table_testnet_matches_primitives` in the consensus activation source.
