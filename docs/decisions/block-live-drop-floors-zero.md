# block-live-drop-floors-zero

Status: current
Symbols: `BLOCK_LIVE`; `note_block_drop`; `note_block_new`; `Block::from_parts`

## Choice

`BLOCK_LIVE` increments on `from_parts`, serde, and `Clone`. `Drop` decrements only when the counter is greater than 0. A struct-literal `Block` does not increment, and dropping it leaves the counter unchanged.

## Because

Live `note_block_new` does `BLOCK_LIVE.fetch_add(1)`. Live `note_block_drop` uses `fetch_update` and writes `v - 1` only when `v > 0`, otherwise 0. `i64` `saturating_sub` floors at `i64::MIN`, not 0, so it is not the decrement. `Drop` for `Block` always calls `note_block_drop`. A struct literal skips `note_block_new`, so a saturating decrement would drive the counter negative. The tests `drop_floors_live_at_zero`, `serde_notes_block_live`, and `wire_decode_notes_block_live` cover the floor, serde, and wire decode.

A later agent that decremented with `fetch_sub` or `saturating_sub` would let a struct-literal drop push `BLOCK_LIVE` below zero. A later agent that incremented on every `Block` construction, including struct literals, would change which constructors the counter tracks.

## Rejected

`fetch_sub` on drop. `saturating_sub` on an `i64` live counter. Incrementing `BLOCK_LIVE` for a struct-literal `Block`.

## Falsify

Dropping a struct-literal `Block` changes `BLOCK_LIVE`, or `note_block_drop` can leave `BLOCK_LIVE` negative.

## Anchors

`BLOCK_LIVE`, `note_block_new`, `note_block_drop`, `Block::from_parts`, `Clone`, `Deserialize`, and `Drop` in `src/types.rs`.
Tests `drop_floors_live_at_zero`, `serde_notes_block_live`, and `wire_decode_notes_block_live` in the same file.
