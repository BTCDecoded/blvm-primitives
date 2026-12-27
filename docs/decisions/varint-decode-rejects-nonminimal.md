# varint-decode-rejects-nonminimal

Status: current
Symbols: `decode_varint`; `encode_varint`; `VarIntError::InvalidEncoding`

## Choice

`decode_varint` accepts only the canonical compact size. A `0xfd` prefix with a value below `0xfd`, a `0xfe` prefix with a value at most `0xffff`, or a `0xff` prefix with a value at most `0xffffffff` is `InvalidEncoding`. The same integer in a longer form is not accepted.

## Because

Live `decode_varint` reads the prefix, then rejects a payload that would have fit in a shorter form. `encode_varint` always writes the shortest form, so a round trip never produces those longer encodings. Bitcoin's `CVarInt` uses the same canonical rule. Accepting a non-minimal encoding would let two byte strings decode to the same count and then disagree on how many bytes were consumed, which shifts every later field. The test `decode_varint_rejects_every_non_minimal_three_byte_value` rejects every `0xfd` payload from 0 through 252. `decode_varint_rejects_a_non_minimal_encoding` rejects `[0xfd, 0x01, 0x00]`.

The module header states the encoding widths. It does not say that decode rejects a longer form of a value that fits in a shorter one.

A later agent that returned the decoded integer and ignored the minimum would accept two encodings of one count. A later agent that only checked the prefix length would still accept a non-minimal payload.

## Rejected

Accepting any encoding that fits the prefix width. Treating a non-minimal compact size as the same value with a longer consumed length. Checking only that enough bytes are present.

## Falsify

`decode_varint(&[0xfd, 0x01, 0x00])` returns `Ok`, a `0xfe` payload at most `0xffff` returns `Ok`, or a `0xff` payload at most `0xffffffff` returns `Ok`.

## Anchors

`decode_varint` and `encode_varint` in `src/serialization/varint.rs`.
Test `test_encode_decode_round_trip` in the same file.
Test `decode_varint_rejects_every_non_minimal_three_byte_value` in `tests/line_qa_prim_varint_nonminimal.rs`.
Test `decode_varint_rejects_a_non_minimal_encoding` in `tests/line_qa_prim_rejects.rs`.
