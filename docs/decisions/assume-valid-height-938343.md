# assume-valid-height-938343

Status: current
Symbols: `assume_valid_height`; `BlockValidationConfig`; `Default`

## Choice

`BlockValidationConfig::default` sets `assume_valid_height` to 938343. That is Bitcoin Core's built-in `hashAssumeValid` height for mainnet in Core v28 and later. `assume_valid_hash` stays `None`.

## Because

Live `Default` writes `assume_valid_height: 938343`. Core skips script and signature checks for blocks below that height when the chain's total work meets `nMinimumChainWork`. BLVM uses the same height so a historical block that Core accepted without script checks is not a false divergence. The field rustdoc says blocks before this height skip signature verification. `for_network` takes this height from `Default` and only replaces `n_minimum_chain_work`. `default-chain-work-unset` records that Default leaves the chain-work floor at 0 because the struct has no network. It does not say why the height is 938343.

A later agent that set the default height to 0 would verify scripts on historical mainnet blocks that Core skipped. A later agent that copied a newer Core height without checking the matching `nMinimumChainWork` would skip or re-check a different prefix of the chain.

## Rejected

Default assume-valid height 0. A height copied from a later Core release without the matching chain-work floor. Filling `assume_valid_hash` in `Default`.

## Falsify

`BlockValidationConfig::default().assume_valid_height` is not 938343, or `for_network` replaces that height.

## Anchors

`assume_valid_height` on `BlockValidationConfig` in `src/config.rs`.
`BlockValidationConfig::default` and `for_network` in the same file.
