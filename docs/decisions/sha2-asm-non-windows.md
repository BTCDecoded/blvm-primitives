# sha2-asm-non-windows

Status: current
Symbols: `sha2`; `asm`; `OptimizedSha256::hash`

## Choice

Non-Windows targets depend on `sha2` `=0.10.9` with the `asm` feature. Windows depends on the same exact version with no `asm` feature.

## Because

Live `Cargo.toml` has two `sha2` tables. `cfg(not(target_os = "windows"))` enables `features = ["asm"]`. `cfg(target_os = "windows")` pins `=0.10.9` and lists no features. The comment on that split says asm does not support Windows. `sha2` `0.10.9` turns `asm` into optional `sha2-asm`. That crate's `build.rs` compiles `.S` files through `cc`. Single-hash fallback in `OptimizedSha256::hash` uses `sha2` after SHA-NI misses; `sha-ni-before-sha2-single-hash` records that dispatch. This record is the Windows feature split.

A later agent that enabled `asm` on every target would pull `sha2-asm` into the Windows build. A later agent that dropped `asm` everywhere would lose the non-Windows assembly compress path.

## Rejected

One `sha2` line with `asm` for every OS. One `sha2` line with no `asm` on any OS. A caret version in either table.

## Falsify

The Windows `sha2` table gains the `asm` feature, or the non-Windows table drops it, or either pin stops being `=0.10.9`.

## Anchors

The two `sha2` target tables in `Cargo.toml`.
`OptimizedSha256::hash` in `src/crypto/mod.rs`.
