#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(all(not(feature = "std"), not(test), feature = "alloc"))]
extern crate alloc as std;

#[cfg(all(not(feature = "std"), test))]
#[allow(unused_extern_crates, reason = "unit tests use std in no_std builds")]
extern crate std;

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pure Phoenix Perpetuals wire data models.
pub use phoenixcurl_types as types;

#[cfg(any(feature = "std", feature = "alloc"))]
#[inline]
pub(crate) fn utf8_from_string(s: std::string::String) -> phoenixcurl_types::Utf8Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    phoenixcurl_types::Utf8Bytes::from(s)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    phoenixcurl_types::Utf8Bytes::copy_from_str(s.as_str())
  }
}

/// Safe `#![forbid(unsafe_code)]` little-endian Solana account binary decoders, compact-u16
/// shortvec codecs, and Base64 decoding helpers.
pub mod accounts;
/// Zero-crypto JWT session lifecycle tracking and wallet/transaction signing boundaries.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod auth;
/// Configurable and validated Phoenix Eternal REST, WebSocket, and Solana RPC/WS endpoints.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod endpoints;
/// Protocol encoding, response decoding, account decoding, WebSocket, and configuration errors.
pub mod error;
/// Transport-blind Phoenix Eternal REST `/v1/*` and Solana JSON-RPC 2.0 operations.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod http;
/// Phoenix Eternal networks, canonical endpoints, Solana program suites, headers, and constants.
pub mod network;
/// Deterministic sliding-window rate-limit budget and Phoenix response header parsing.
pub mod rate_limit;
/// Transport-blind Phoenix Eternal WebSocket (`/v1/ws`) session state machine and L2 order book.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod ws;

pub use accounts::{
  BinaryCursor, decode_conditional_order_header, decode_ember_vault_state, decode_escrow_header,
  decode_flight_builder_state, decode_flight_global_state, decode_global_configuration,
  decode_market_header, decode_orderbook_header, decode_permission_account,
  decode_spline_collection_header, decode_stop_losses_header, read_compact_u16,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use accounts::{decode_base64, encode_compact_u16};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use auth::{
  AccessTokenSource, BearerToken, JwtSessionTracker, TransactionSigner, WalletChallengeSigner,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use endpoints::{EndpointOptions, Endpoints};
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use error::JsonError;
pub use error::{
  AccountDecodeError, AuthError, DecodeError, EncodeError, EndpointConfigError, EndpointUrlField,
  InvalidEndpointUrlReason, WsProtocolError,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use error::{ApiErrorResponse, HttpStatusError};
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use http::{DefaultJsonCodec, JsonCodec, SerdeJson};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use http::{EncodedBody, EncodedRequest, HttpOperation};
pub use network::{
  AUTHORIZATION_HEADER, CONTENT_TYPE_HEADER, CONTENT_TYPE_JSON, DEFAULT_ACCESS_TOKEN_TTL_SECS,
  DEFAULT_REFRESH_TOKEN_TTL_SECS, EndpointSurface, GLOBAL_CONFIGURATION_DISCRIMINANT, HttpMethod,
  JWT_REFRESH_GRACE_WINDOW_SECS, MAINNET_REST_URL, MAINNET_WS_URL, Network, RETRY_AFTER_HEADER,
  SOLANA_DEVNET_RPC_URL, SOLANA_DEVNET_WS_URL, SOLANA_MAINNET_RPC_URL, SOLANA_MAINNET_WS_URL,
  X_PHOENIX_CTR_HASH_HEADER,
};
pub use rate_limit::{
  DEFAULT_RATE_LIMIT_REQUESTS_PER_MIN, DEFAULT_RATE_LIMIT_WINDOW_MS, RateLimitConfig,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use rate_limit::{PhoenixResponseHeaders, RateLimitBudget};

#[cfg(test)]
mod tests;
