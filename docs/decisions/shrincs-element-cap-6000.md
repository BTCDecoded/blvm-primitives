# shrincs-element-cap-6000

Status: current
Symbols: `MAX_SHRINCS_SCRIPT_ELEMENT_SIZE`; `MAX_SCRIPT_ELEMENT_SIZE`; `SHRINCS_STATELESS_INDICATOR`

## Choice

Tapscripts that contain `OP_CHECKSHRINCS*` raise the script-element cap from 520 to 6000. Other scripts keep `MAX_SCRIPT_ELEMENT_SIZE` at 520.

## Because

Live `MAX_SHRINCS_SCRIPT_ELEMENT_SIZE` is `6000`. Live `MAX_SCRIPT_ELEMENT_SIZE` is `520`. The rustdoc on the 6000 constant names Hashcover tapscripts that contain those opcodes. The same file documents a stateless SHRINCS signature as 5,777 bytes. Consensus starts `max_element_size` at 520, then raises it to 6000 when the tapscript scan sees `OP_CHECKSHRINCS`, `OP_CHECKSHRINCSVERIFY`, or `OP_CHECKSHRINCSADD` and the checkshrincs flag is set. A 5,777-byte signature does not fit under 520.

A later agent that reused 520 for every script would reject a valid SHRINCS signature push. A later agent that set the default cap to 6000 would accept oversized elements in scripts that never contain those opcodes.

## Rejected

Keeping 520 for CHECKSHRINCS tapscripts. Raising `MAX_SCRIPT_ELEMENT_SIZE` itself to 6000. A cap below 5,777.

## Falsify

`MAX_SHRINCS_SCRIPT_ELEMENT_SIZE` is no longer 6000, or consensus stops raising the tapscript element cap when those opcodes are present.

## Anchors

`MAX_SHRINCS_SCRIPT_ELEMENT_SIZE` and `MAX_SCRIPT_ELEMENT_SIZE` in `src/constants.rs`.
The 5,777-byte stateless signature note on `SHRINCS_STATELESS_INDICATOR` in the same file.
