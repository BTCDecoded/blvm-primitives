# max-tx-count-weight-over-60

Status: current
Symbols: `MAX_TRANSACTIONS_PER_BLOCK`; `MAX_BLOCK_WEIGHT`

## Choice

`MAX_TRANSACTIONS_PER_BLOCK` is `MAX_BLOCK_WEIGHT / 60`. Consensus does not fix a transaction-count limit. The bound follows from BIP141 weight, using a loose per-transaction minimum of about 60 weight units so the cap sits above any block that can pass the weight check.

## Because

Live `MAX_BLOCK_WEIGHT` is `4_000_000`, so the constant is `66_666`. The test comment records that mainnet has included blocks with 12k+ transactions, and that a 10k cap panicked in `compute_block_tx_ids`. The test `max_transactions_per_block_covers_observed_mainnet_dense_blocks` asserts the bound is at least `13_000`. A real minimum per transaction is higher than 60 WU, so `MAX_BLOCK_WEIGHT / 60` is an upper bound used for allocation and loop limits, not a consensus rule of its own.

A later agent that capped the constant at 10_000 would reject dense mainnet blocks the weight rule still accepts. A later agent that used a tight per-transaction minimum would risk the same reject if a block packed more transactions than that minimum allows.

## Rejected

A 10_000 transaction cap. A bound that ignores `MAX_BLOCK_WEIGHT`. A per-transaction minimum so tight that a weight-valid dense block exceeds the count.

## Falsify

`MAX_TRANSACTIONS_PER_BLOCK` is no longer `MAX_BLOCK_WEIGHT / 60`, or the constant is below 13_000 while `MAX_BLOCK_WEIGHT` remains 4_000_000.

## Anchors

`MAX_TRANSACTIONS_PER_BLOCK` and `MAX_BLOCK_WEIGHT` in `src/constants.rs`.
Test `max_transactions_per_block_covers_observed_mainnet_dense_blocks` in the same file.
