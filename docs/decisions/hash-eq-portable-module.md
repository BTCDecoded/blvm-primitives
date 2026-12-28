# hash-eq-portable-module

Status: current
Symbols: `hash_eq`; `hash_compare`; `hash_eq_fallback`; `hash_eq_avx2`

## Choice

`hash_compare` is compiled on every architecture. `hash_eq` uses the AVX2 path only on `x86_64` with the `production` feature, and only when AVX2 is detected at runtime. Every other build uses `hash1 == hash2`.

## Because

Live `crypto/mod.rs` declares `pub mod hash_compare` with no `cfg(target_arch = "x86_64")`. Sibling modules `avx2_batch`, `sha256_avx2`, `sha_ni`, and `simd_bytes` are x86_64-only. `hash_eq` cfg-gates the AVX2 body on `all(target_arch = "x86_64", feature = "production")` and otherwise calls `hash_eq_fallback`. Consensus CTV calls `crate::crypto::hash_compare::hash_eq` through the primitives re-export, on every arch. Gating the whole module like the other SIMD modules would break that call on non-x86_64. The tests `test_hash_eq_identical`, `test_hash_eq_different`, and `hash_eq_rejects_a_mismatched_digest` check equality, not the AVX2 path.

A later agent that put `hash_compare` behind `cfg(target_arch = "x86_64")` would fail the CTV import on other architectures. A later agent that always called the AVX2 helper would fail to compile off x86_64 or without `production`.

## Rejected

Gating `hash_compare` on x86_64. Calling `hash_eq_avx2` without the production and runtime AVX2 checks. Dropping the fallback equality path.

## Falsify

`hash_compare` fails to compile on a non-x86_64 target, `hash_eq` calls the AVX2 helper without `production`, or a non-production build stops using `hash1 == hash2`.

## Anchors

`hash_compare` declaration in `src/crypto/mod.rs`.
`hash_eq`, `hash_eq_fallback`, and `hash_eq_avx2` in `src/crypto/hash_compare.rs`.
Consensus CTV call of `hash_eq` in the consensus script source.
Tests in `src/crypto/hash_compare.rs` and `tests/line_qa_prim_crypto.rs`.
