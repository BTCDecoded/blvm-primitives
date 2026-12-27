# safe-arith-production-manual

Status: current
Symbols: `safe_add`; `safe_sub`; `make_arithmetic_overflow_error`

## Choice

With `production`, `safe_add` and `safe_sub` use manual overflow checks on the same-sign paths and `checked_*` on mixed signs. Without `production`, both functions use only `checked_add` or `checked_sub`. Overflow and underflow still return `TransactionValidation`.

## Because

Live production `safe_add` handles both-positive and both-negative with manual bounds, and mixed signs with `checked_add`. Production `safe_sub` returns `Ok(a - b)` when both arguments are non-negative or both are negative, and uses `checked_sub` on mixed signs. Non-production builds call `checked_add` or `checked_sub` only. Add overflow uses the message `Arithmetic overflow`. Sub underflow uses `Arithmetic underflow`. The tests `safe_add_rejects_overflow` and `safe_sub_rejects_underflow` require those message fragments. Consensus re-exports `blvm_primitives::crypto`, and consensus tests import `int_ops::{safe_add, safe_sub}`.

A later agent that replaced both functions with `checked_add` and `checked_sub` in production would drop the manual paths. A later agent that used one error string for both add and sub would fail the underflow test.

## Rejected

Always using `checked_add` and `checked_sub` in production. One shared error string for add and sub. Dropping the non-production `checked_*` path.

## Falsify

Production `safe_add(i64::MAX, 1)` succeeds, production `safe_sub(i64::MIN, 1)` succeeds, or those failures no longer mention `Arithmetic overflow` and `Arithmetic underflow`.

## Anchors

`safe_add` and `safe_sub` in `src/crypto/int_ops.rs`.
Tests in `src/crypto/int_ops.rs`, `tests/line_qa_prim_crypto.rs`, and `tests/line_qa_prim_rejects.rs`.
