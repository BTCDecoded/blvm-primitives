# chain-work-floors-per-network

Status: current
Symbols: `minimum_chain_work_for_network`; `BlockValidationConfig::for_network`; `n_minimum_chain_work`

## Choice

`minimum_chain_work_for_network` returns a separate floor for each network. Testnet, testnet4, and signet do not inherit the mainnet floor. Regtest is 0.

## Because

Live `minimum_chain_work_for_network` matches mainnet `0x1128750f82f4c366153a3a030`, testnet `0x17dde1c649f3708d14b6`, testnet4 `0x9a0fe15d0177d086304`, signet `0xb463ea0a4b8`, and regtest 0. `BlockValidationConfig::for_network` copies that floor into `n_minimum_chain_work`. `Default` still leaves the field at 0, which `default-chain-work-unset` records. The tests `mainnet_floor_matches_node_constant` and `other_networks_do_not_inherit_the_mainnet_floor` assert the five values and that the three non-mainnet floors sit below mainnet.

A later agent that reused the mainnet floor on testnet, testnet4, or signet would require more chain work than those networks carry. A later agent that set regtest to the mainnet floor would block assume-valid skipping on a zero-work chain.

## Rejected

One mainnet floor for every network. Copying the mainnet floor onto testnet, testnet4, or signet. A non-zero regtest floor.

## Falsify

`minimum_chain_work_for_network(Network::Testnet)` equals the mainnet floor, or `for_network(Network::Regtest).n_minimum_chain_work` is not 0.

## Anchors

`minimum_chain_work_for_network` and `BlockValidationConfig::for_network` in `src/config.rs`.
Tests `mainnet_floor_matches_node_constant` and `other_networks_do_not_inherit_the_mainnet_floor` in the same file.
