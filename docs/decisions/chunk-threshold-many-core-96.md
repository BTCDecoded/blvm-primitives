# chunk-threshold-many-core-96

Status: current
Symbols: `chunk_threshold_config_or_hardware`; `is_many_core`; `BLVM_IBD_CHUNK_THRESHOLD`

## Choice

`chunk_threshold_config_or_hardware` returns the config override when set. Otherwise it returns `BLVM_IBD_CHUNK_THRESHOLD` when that value is in 1..=1024. Otherwise a many-core host (16 or more logical cores) returns 96, and every other host returns 128.

## Because

Live `chunk_threshold_config_or_hardware` tries `config_override`, then the env var filtered to `n > 0 && n <= 1024`, then `hardware_profile()`. `is_many_core` is `num_threads >= 16`. The many-core branch returns 96 so a large signature batch splits sooner. The few-core branch returns 128. The rustdoc states that precedence and those two hardware values. `hash-batch-chunk-l3` covers the hash chunk, not this ECDSA split threshold.

The module header lists precedence as config, then hardware, then a hardcoded default, and omits the env var. The function body still reads `BLVM_IBD_CHUNK_THRESHOLD`. This record follows the function.

A later agent that returned 128 on every host would drop the many-core split. A later agent that ignored the env filter would accept 0 or a value above 1024.

## Rejected

A single hardware default of 128 on every host. Accepting an env value of 0 or above 1024. Treating fewer than 16 cores as many-core.

## Falsify

A many-core host with no override and no env var returns something other than 96, a few-core host returns something other than 128, or an env value of 0 or 1025 is accepted.

## Anchors

`chunk_threshold_config_or_hardware`, `hardware_profile`, and `detect_hardware` in `src/ibd_tuning.rs`.
`IbdHardwareProfile.is_many_core` in the same file.
