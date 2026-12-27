# hrp-tb-shared-test-networks

Status: current
Symbols: `Network::hrp`; `Network::Testnet`; `Network::Testnet4`; `Network::Signet`

## Choice

`Network::hrp` returns `tb` for testnet, testnet4, and signet. Mainnet is `bc`. Regtest is `bcrt`.

## Because

Live `Network::hrp` matches `Testnet | Testnet4 | Signet` to `"tb"`. Protocol `encode` uses that string. Protocol `decode` maps `tb` back to `Network::Testnet`, which is recorded in protocol `address-tb-decodes-as-testnet`. The three test networks share one HRP on purpose. A distinct prefix for signet or testnet4 would no longer match addresses already encoded with `tb`, and decode has no second argument that could choose among the three.

A later agent that gave signet `tbs` or testnet4 `tb4` would make `encode` emit strings that `decode` rejects as `InvalidHRP`, or that no longer round-trip with existing `tb` addresses.

## Rejected

A unique HRP for signet. A unique HRP for testnet4. Returning `tb` only for `Network::Testnet`.

## Falsify

`Network::Signet.hrp()` or `Network::Testnet4.hrp()` returns a string other than `tb`, or `Network::Testnet.hrp()` is not `tb`.

## Anchors

`Network::hrp` in `src/types.rs`.
Protocol `BitcoinAddress::encode` and `BitcoinAddress::decode` use that HRP.
Protocol decision `address-tb-decodes-as-testnet` owns the decode mapping.
