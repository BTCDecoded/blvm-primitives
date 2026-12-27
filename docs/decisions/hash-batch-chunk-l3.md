# hash-batch-chunk-l3

Status: current
Symbols: `hash_batch_chunk_size`; `detect_l3_cache_kb`; `IbdHardwareProfile.l3_cache_kb`

## Choice

`hash_batch_chunk_size` returns L3 cache size in KB divided by 256, clamped to 8..=32, when L3 is known. When L3 is unknown it returns 16. The result is never outside 8..=32.

## Because

Live `hash_batch_chunk_size` reads `hardware_profile().l3_cache_kb`, maps `kb / 256`, and clamps. Unknown L3 uses 16 before the clamp. On Linux, `detect_l3_cache_kb` reads cpu0 cache index3; on other targets it returns `None`. Consensus `simd_vectorization::chunk_size` calls this function for batch SHA256 and HASH160. A hardcoded 8 or 32 would ignore a known L3. An unclamped `L3/256` could return 0 on a tiny cache or a huge chunk on a large one. The rustdoc says the chunk is cache-friendly and fits in L1.

A later agent that hardcoded 16 would drop the L3 branch. A later agent that returned the raw `L3/256` without the clamp would leave the 8..=32 window.

## Rejected

A hardcoded chunk of 16 on every host. An unclamped `L3/256`. A chunk of 0 when L3 is unknown. Reading L3 on every hash instead of the cached hardware profile.

## Falsify

`hash_batch_chunk_size` returns a value outside 8..=32, returns something other than 16 when `l3_cache_kb` is `None`, or ignores a known L3 size.

## Anchors

`hash_batch_chunk_size`, `hardware_profile`, and `detect_l3_cache_kb` in `src/ibd_tuning.rs`.
Consensus `simd_vectorization::chunk_size` in the consensus optimizations source.
