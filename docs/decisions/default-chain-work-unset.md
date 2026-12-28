# default-chain-work-unset

Status: current
Symbols: `n_minimum_chain_work`; `BlockValidationConfig`; `minimum_chain_work_for_network`; `for_network`

## Choice

`BlockValidationConfig::default` and a serde record that omits `n_minimum_chain_work` leave that field at 0. The struct does not carry a network. A known network uses `for_network` or `minimum_chain_work_for_network`.

## Because

Live `Default` sets `assume_valid_height` to 938343 and `n_minimum_chain_work` to 0. The field rustdoc says the struct does not carry a network, so Default cannot pick a floor. `#[serde(default)]` on the field uses `u128`'s default, which is also 0. `for_network` fills the floor from `minimum_chain_work_for_network` and takes the other fields from `Default`. Mainnet's floor is `0x1128750f82f4c366153a3a030`. Testnet, testnet4, and signet use their own lower floors. Regtest is 0. The test `default_and_omitted_serde_field_stay_unset` asserts both Default and an omitted serde field stay 0. `other_networks_do_not_inherit_the_mainnet_floor` asserts the per-network values.

A later agent that copied the mainnet floor into `Default` would apply that floor to testnet, signet, and regtest configs built from Default. A later agent that treated an omitted serde field as the mainnet floor would do the same for a record that never named a network.

## Rejected

Putting the mainnet chain-work floor in `Default`. Treating an omitted serde field as the mainnet floor. Letting testnet, testnet4, or signet inherit the mainnet floor.

## Falsify

`BlockValidationConfig::default().n_minimum_chain_work` is not 0, an omitted serde field deserializes to a non-zero floor, or `for_network` stops writing `minimum_chain_work_for_network`.

## Anchors

`n_minimum_chain_work` on `BlockValidationConfig` in `src/config.rs`.
`BlockValidationConfig::default`, `for_network`, and `minimum_chain_work_for_network` in the same file.
Tests `default_and_omitted_serde_field_stay_unset`, `mainnet_floor_matches_node_constant`, and `other_networks_do_not_inherit_the_mainnet_floor` in the same file.
