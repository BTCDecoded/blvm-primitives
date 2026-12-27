# sha-ni-before-sha2-single-hash

Status: current
Symbols: `OptimizedSha256::hash`; `OptimizedSha256::hash256`; `sha_ni::sha256`; `sha_ni::hash256`

## Choice

A single SHA256 uses SHA-NI when that CPU feature is present, otherwise the `sha2` crate. Double SHA256 hashes twice through that same path. AVX2 batch hashing is not the single-hash path.

## Because

Live `OptimizedSha256::hash` on x86_64 calls `sha_ni::sha256` when `is_sha_ni_available()` is true, and otherwise uses `Sha256`. `hash256` hashes the first digest again through `hash`. `sha_ni::hash256` does the same double call. Non-x86_64 builds use `sha2` only. `batch_sha256_avx2` is a separate sequential single-SHA256 loop. The tests `test_sha256_matches_reference` and `sha256_and_hash256_match_the_empty_vector` check the digest, not which backend ran.

The crypto module header lists AVX2 as the fastest path. `hash` does not call AVX2. This record follows `hash`.

A later agent that sent a single hash through the AVX2 8-way helper would hash one input with a batch double-SHA256 routine, or would fail to compile off x86_64. A later agent that skipped SHA-NI and always used `sha2` would drop the hardware single-hash path.

## Rejected

AVX2 as the single-hash backend. Always using `sha2` on x86_64. A `hash256` that is not two SHA256 calls.

## Falsify

`OptimizedSha256::hash` calls an AVX2 batch helper, or on an SHA-NI CPU it stops calling `sha_ni::sha256`.

## Anchors

`OptimizedSha256::hash` and `hash256` in `src/crypto/mod.rs`.
`sha_ni::sha256` and `sha_ni::hash256` in `src/crypto/sha_ni.rs`.
