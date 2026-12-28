# genesis-hash-internal-reversed

Status: current
Symbols: `GENESIS_BLOCK_HASH`; `GENESIS_BLOCK_HASH_INTERNAL`; `reverse_hash32`

## Choice

`GENESIS_BLOCK_HASH` is the display form, leading zero bytes first. `GENESIS_BLOCK_HASH_INTERNAL` is that array reversed. Wire fields, P2P locators, and typical `double_sha256(header)` output use the internal layout.

## Because

Live `GENESIS_BLOCK_HASH` starts with `0x00, 0x00, 0x00, 0x00, 0x00, 0x19, ...`. `GENESIS_BLOCK_HASH_INTERNAL` is `reverse_hash32(GENESIS_BLOCK_HASH)`. Bitcoin displays block hashes with the leading zeros first. The bytes that appear in a header `prev_block_hash` and in a GetHeaders locator are the reverse of that display string. Using the display array on the wire would fail a genesis parent check. The test `genesis_internal_is_reversed_display_form` reverses the display array and asserts equality with the internal constant.

A later agent that used one array for both display and wire would put the genesis hash on the wire backwards. A later agent that reversed the display constant in place would break every caller that prints the hash.

## Rejected

One genesis hash array for both display and wire. Storing the internal layout in `GENESIS_BLOCK_HASH`. Computing the internal form by reversing at each call site instead of the constant.

## Falsify

`GENESIS_BLOCK_HASH_INTERNAL` is no longer the reverse of `GENESIS_BLOCK_HASH`, or `GENESIS_BLOCK_HASH` no longer starts with the display leading zeros.

## Anchors

`GENESIS_BLOCK_HASH`, `GENESIS_BLOCK_HASH_INTERNAL`, and `reverse_hash32` in `src/constants.rs`.
Test `genesis_internal_is_reversed_display_form` in the same file.
