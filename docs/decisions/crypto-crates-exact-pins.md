# crypto-crates-exact-pins

Status: current
Symbols: `bitcoin_hashes`; `ripemd`

## Choice

`bitcoin_hashes` is pinned to `=0.11.0`. `ripemd` is pinned to `=0.1.3`. Neither line uses a caret range.

## Because

Live `Cargo.toml` lists both crates under the comment "Consensus-critical cryptography - EXACT VERSIONS". `Cargo.lock` resolves `bitcoin_hashes` 0.11.0 and `ripemd` 0.1.3 from crates.io. This crate's `src` imports `bitcoin_hashes` on the AVX2 8-way path: non-64-byte inputs hash with `sha256d`, and the AVX2 tests compare against `bitcoin_hashes`. This crate's `src` does not import `ripemd`. Consensus script code does import `ripemd::Ripemd160`, and consensus pins the same `=0.1.3`. `sha2-asm-non-windows` records the `sha2` pin and the Windows `asm` split; this record is the other two crypto pins.

A later agent that changed either line to a caret would let crates.io move the hasher or the RIPEMD crate without a source edit in this tree. A later agent that dropped `ripemd` from this crate because `src` does not import it would still leave consensus on its own pin, but this crate would stop declaring the exact version the comment groups with the other crypto pins.

## Rejected

Caret ranges for `bitcoin_hashes` or `ripemd`. Dropping the `ripemd` pin from this crate while the exact-versions comment still names consensus-critical cryptography. Treating the AVX2 fallback comments that say `sha2` as the hasher: that path calls `bitcoin_hashes`.

## Falsify

`bitcoin_hashes` is no longer `=0.11.0`, or `ripemd` is no longer `=0.1.3`.

## Anchors

The `bitcoin_hashes` and `ripemd` lines in `Cargo.toml`.
`sha256_8way_avx2` in `src/crypto/sha256_avx2.rs`.
