# serde-json-pin-1-0-157

Status: current
Symbols: `serde_json`; `MempoolConfig.spam_filter_config`

## Choice

This crate depends on `serde_json` `=1.0.157`. The requirement is an exact pin, not a caret range.

## Because

Live `Cargo.toml` sets `serde_json = "=1.0.157"`. `Cargo.lock` resolves serde_json 1.0.157. `MempoolConfig.spam_filter_config` is `Option<serde_json::Value>`, so the JSON crate is a normal dependency, not a test-only one. Tests also round-trip `Block` and `SharedByteString` through `serde_json`. `serde-pin-1-0-228` records the serde pin; this record is the JSON crate. Protocol and node pin the same `=1.0.157`.

A later agent that wrote `serde_json = "1.0"` would let a newer 1.0 patch resolve into `spam_filter_config` and the serde tests. A later agent that moved `serde_json` to dev-dependencies would drop the production `Value` field's crate from the normal graph.

## Rejected

A caret or bare `1.0.157` requirement. Making `serde_json` a dev-dependency while `spam_filter_config` stays `Option<serde_json::Value>`. Pinning a different serde_json patch than protocol and node.

## Falsify

The `serde_json` requirement is no longer `=1.0.157`, or `spam_filter_config` no longer uses `serde_json::Value` while this pin remains the JSON dependency.

## Anchors

The `serde_json` line in `Cargo.toml`.
`MempoolConfig.spam_filter_config` in `src/config.rs`.
