# large-tx-slice-window

Status: current
Symbols: `LARGE_TX_SLICE_LIVE`; `LARGE_TX_SLICE_BYTES`; `TX_SLICE_LARGE_MIN`; `TX_SLICE_LARGE_MAX`; `tx_slice_heap_bytes`

## Choice

`LARGE_TX_SLICE_LIVE` and `LARGE_TX_SLICE_BYTES` count a `Box<[Transaction]>` only when `n_tx * size_of::<Transaction>()` is in 786_432..=1_572_864. Drop floors the live count at 0.

## Because

Live `note_block_new` and `note_block_drop` compute `tx_slice_heap_bytes` and test `TX_SLICE_LARGE_MIN..=TX_SLICE_LARGE_MAX`. Those bounds are 768 KiB and 1.5 MiB, covering the 1.00 MiB and 1.25 MiB classes. When `size_of::<Transaction>()` is 256, 4096 transactions are 1_048_576 bytes and 5120 transactions are 1_310_720 bytes. `LARGE_TX_SLICE_LIVE` uses the same `fetch_update` floor as `BLOCK_LIVE`: decrement only when the counter is greater than 0. `LARGE_TX_SLICE_BYTES` uses `saturating_sub` on a `u64`. The test `dest_ba_1mib_classes_are_tx_slice_widths` asserts those widths sit inside the window when the transaction size is 256.

A later agent that counted every transaction slice would mix small heaps into this class. A later agent that used `fetch_sub` on the live count would let an unmatched drop go negative.

## Rejected

Counting every `Box<[Transaction]>` in `LARGE_TX_SLICE_LIVE`. A window that excludes 4096- or 5120-transaction slices at 256-byte `Transaction`. `fetch_sub` on the live count.

## Falsify

A 4096-transaction slice at `Transaction` size 256 is outside the window, a heap below 786_432 increments `LARGE_TX_SLICE_LIVE`, or drop can leave `LARGE_TX_SLICE_LIVE` negative.

## Anchors

`LARGE_TX_SLICE_LIVE`, `LARGE_TX_SLICE_BYTES`, `TX_SLICE_LARGE_MIN`, `TX_SLICE_LARGE_MAX`, `tx_slice_heap_bytes`, `note_block_new`, and `note_block_drop` in `src/types.rs`.
Test `dest_ba_1mib_classes_are_tx_slice_widths` in the same file.
