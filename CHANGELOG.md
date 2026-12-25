# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Changed

- **Breaking (`phoenixcurl`):** Preserve the full HTTP response on both successful and failed calls:
  - `HttpClientError::Decode` now wraps `FailedResponse<DecodeError>` (re-exported from `phoenixcurl` and `phoenixcurl::http`) instead of a bare `DecodeError`, preserving the HTTP status, version, headers, and raw body bytes on decode failures.
  - Every `SyncHttpClient` / `AsyncHttpClient` `execute*` method now returns `Result<http::Response<Op::Response>, HttpClientError<T::Error>>` (call `.into_body()` for the decoded payload); `login_wallet` and `refresh_session` now return `Result<http::Response<AuthSession>, HttpClientError<T::Error>>`, and `logout_session` returns `Result<http::Response<()>, HttpClientError<T::Error>>`.
  - `parse_response_headers` and `apply_response_headers` now accept `&HeaderMap` instead of `&RawHttpResponse` so they work uniformly on both successful `http::Response` values and failed `FailedResponse` responses.
  - `send_encoded()` is unchanged.
- Migrate `phoenixcurl-proto` onto `tidecurl-utils = "0.0.1"` (`uri` and `base64` features): adopt `ValidatedEndpoint` / `EndpointUrlError`, `HttpMethod`, `CONTENT_TYPE_JSON`, `EncodedBody`, `QueryBuilder`, `HttpStatusError`, `JsonError`, `JsonCodec`, `SerdeJson`, `DefaultJsonCodec`, `SlidingWindowBudget`, `parse_retry_after_secs`, SIMD `base64::decode`, `L2Book`, `HeartbeatTracker`, `SequenceTracker`, and `SubscriptionSet`, removing duplicated protocol plumbing and the direct `serde_json` runtime dependency from `phoenixcurl-proto`.

### Added

- Initialize the three-crate `phoenixcurl` workspace (`phoenixcurl-types`, `phoenixcurl-proto`, `phoenixcurl`) and CI workflows.
- Implement Layer 0 `phoenixcurl-types` models for Phoenix Eternal Perpetuals on Solana and its companion programs (Flight builder codes, Ember vaults, Hawkeye views, Flicker TWAP): lossless `Decimal` seam, native `packvec::ThinVec<T>` and `packvec::Utf8Bytes` (`packvec` 0.1.1 with `vitrina` support), `vitrina::View` accessors/builders, pure `no_std` Base58 `Pubkey`/`Signature` wire primitives, strongly-typed IDs, closed and open enumerations, Phoenix Eternal REST `/v1/*` and `/v1/ix/*` payloads, WebSocket `/v1/ws` subscription/control/push frames with out-of-order key support, decoded Solana account structs, Solana JSON-RPC 2.0 envelopes, and offline `serde`/`strict-serde` unit tests.
- Implement Layer 1A `phoenixcurl-proto` transport-blind Sans-I/O protocol core (`no_std` core + independent `alloc`/`std` tiers, `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`): canonical mainnet/beta endpoints paired with verified `ProgramIds`, zero-crypto JWT lifecycle tracker with 30-second rotation grace window (`BearerToken`, `JwtSessionTracker`, `AccessTokenSource`, `WalletChallengeSigner`, `TransactionSigner`), safe `#![forbid(unsafe_code)]` little-endian Solana account binary decoders (`BinaryCursor`, `compact-u16` shortvec, pure Base64 decoder, mainnet `GlobalConfiguration` discriminant verification), sliding-window rate-limit budget with `x-phoenix-ctr-hash` and `retry-after` parsing, pluggable `JsonCodec` (`SerdeJson`), typed Phoenix Eternal REST `/v1/*` + `/v1/ix/*` + `/v1/auth/*` and Solana JSON-RPC 2.0 operations, transport-blind `/v1/ws` session state machine (RFC 6455 ping/pong, reconnect subscription replay, `exchange` sequence-gap detection and auto-resubscribe) with `L2BookState`, and offline unit tests.
- Implement Layer 2 HTTP and WebSocket clients in `phoenixcurl` built on `tidecurl-transport` (`0.0.1`), gated behind optional features (`transport`, `ureq`, `reqwest`, `tungstenite`, `tokio-tungstenite`):
  - `phoenixcurl::http`: `SyncHttpClient<T>`, `AsyncHttpClient<T>`, `UreqHttpClient`, `ReqwestHttpClient`, `build_raw_request`, `parse_response_headers`, `apply_response_headers`, and `HttpClientError<E>` routing Phoenix Eternal REST `/v1/*` and Solana JSON-RPC 2.0 operations with automatic Bearer JWT / `JwtSessionTracker` authorization, wallet login/refresh/logout lifecycle helpers, `x-phoenix-ctr-hash` + `retry-after` header reconciliation, and redacted `Debug` output.
  - `phoenixcurl::ws`: `SyncWsClient<T>`, `AsyncWsClient<T>`, `TungsteniteWsClient`, `TokioTungsteniteWsClient`, `WsClientOptions`, and `WsClientError<E>` driving `WsSession` on `/v1/ws` with automatic RFC 6455 Ping/Pong replies, monotonic idle ping / pong-timeout keepalive timers, `exchange` channel sequence-gap auto-resubscribe flushing, and redacted endpoint/credential `Debug` output.
