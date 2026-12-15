# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Added

- Initialize the three-crate `phoenixcurl` workspace (`phoenixcurl-types`, `phoenixcurl-proto`, `phoenixcurl`) and CI workflows.
- Implement Layer 0 `phoenixcurl-types` models for Phoenix Eternal Perpetuals on Solana and its companion programs (Flight builder codes, Ember vaults, Hawkeye views, Flicker TWAP): lossless `Decimal` seam, native `packvec::ThinVec<T>` and `packvec::Utf8Bytes` (`packvec` 0.1.1 with `vitrina` support), `vitrina::View` accessors/builders, pure `no_std` Base58 `Pubkey`/`Signature` wire primitives, strongly-typed IDs, closed and open enumerations, Phoenix Eternal REST `/v1/*` and `/v1/ix/*` payloads, WebSocket `/v1/ws` subscription/control/push frames with out-of-order key support, decoded Solana account structs, Solana JSON-RPC 2.0 envelopes, and offline `serde`/`strict-serde` unit tests.
