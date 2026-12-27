# flat-input-prevout-offset

Status: current
Symbols: `FlatInputMeta`; `FlatInputMeta.prevout_off`; `FlatInputRef::prevout`; `FlatInputRef::prevout_index`

## Choice

`FlatInputMeta` stores a `u32` offset to the 36-byte prevout in the raw block. It does not store a copied `OutPoint`. The struct stays 24 bytes.

## Because

Live `FlatInputMeta` holds `prevout_off`, `sequence`, `script_sig`, `wit_item_start`, and `wit_item_len`. `FlatInputRef::prevout_index` reads four bytes at `prevout_off + 32`. `prevout()` rebuilds an `OutPoint` from that slice. A compile-time assert requires `size_of::<FlatInputMeta>() == 24`. Storing a full `OutPoint` would copy 36 bytes into every input row and grow the table. The raw block already holds those bytes.

A later agent that inlined `OutPoint` on `FlatInputMeta` would break the 24-byte assert and duplicate the prevout. A later agent that stored only the hash and dropped the index bytes from the raw slice would lose the coinbase index `0xffffffff` path that reads those four bytes.

## Rejected

A copied `OutPoint` on `FlatInputMeta`. Dropping `prevout_off` and scanning the raw block for each input. Changing the 24-byte layout without updating the size assert.

## Falsify

`size_of::<FlatInputMeta>()` is no longer 24, or `prevout_index` stops reading four bytes at `prevout_off + 32`.

## Anchors

`FlatInputMeta`, `FlatInputRef::prevout`, and `FlatInputRef::prevout_index` in `src/flat_block.rs`.
The `size_of::<FlatInputMeta>() == 24` assert in the same file.
