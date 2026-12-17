//! Protocol encoding, decoding, binary account parsing, WebSocket, auth, and endpoint
//! configuration errors for Phoenix Perpetuals.

#[cfg(any(feature = "std", feature = "alloc"))]
use std::boxed::Box;

#[cfg(any(feature = "std", feature = "alloc"))]
use phoenixcurl_types::{ApiError, JsonRpcError, Utf8Bytes};
use thiserror::Error;
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::utf8_from_string;

/// Opaque JSON serialization or deserialization error wrapper.
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error)]
#[error("{message}")]
pub struct JsonError {
  message: Utf8Bytes,
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
impl JsonError {
  /// Creates a [`JsonError`] from a descriptive message.
  #[inline]
  pub fn new(message: impl Into<Utf8Bytes>) -> Self {
    Self {
      message: message.into(),
    }
  }

  /// Returns the underlying diagnostic message.
  #[inline]
  pub fn message(&self) -> &str {
    self.message.as_str()
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
impl From<serde_json::Error> for JsonError {
  #[inline]
  fn from(err: serde_json::Error) -> Self {
    use std::string::ToString as _;
    Self {
      message: utf8_from_string(err.to_string()),
    }
  }
}

/// Error returned while decoding raw on-chain Solana account bytes or Base64 account payloads.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(view = copy, is(attrs(inline)))]
#[non_exhaustive]
pub enum AccountDecodeError {
  /// Input buffer ended before the expected field bytes could be read.
  #[error("account buffer truncated")]
  BufferTooShort,
  /// Leading 8-byte Anchor account discriminant did not match the expected value.
  #[error("account Anchor discriminant mismatch")]
  DiscriminantMismatch,
  /// Boolean byte was neither `0` nor `1`.
  #[error("invalid boolean byte in account data")]
  InvalidBool,
  /// Order book side discriminant byte was neither `0` (bid) nor `1` (ask).
  #[error("invalid order book side byte in account data")]
  InvalidSide,
  /// Compact-u16 shortvec encoding was malformed or overflowed `u16`.
  #[error("invalid Solana compact-u16 encoding")]
  InvalidCompactU16,
  /// Base64 input contained invalid characters, padding, or length.
  #[error("invalid Base64 account payload")]
  InvalidBase64,
  /// Account encoding is not supported by the pure Layer 1A decoder (for example, `base64+zstd`
  /// without an external decompressor).
  #[error("unsupported account encoding for direct binary decode")]
  UnsupportedEncoding,
}

/// Error returned while encoding a Phoenix Eternal REST or Solana JSON-RPC request.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum EncodeError {
  /// JSON serialization failed.
  #[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  #[error("json encode error: {0}")]
  Json(JsonError),
  /// Path, query, or RPC parameter failed local validation.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("invalid request parameter: {0}")]
  InvalidParameter(Utf8Bytes),
}

/// Non-2xx HTTP response whose body could not be decoded as a structured Phoenix `ApiError`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("HTTP {status}: {body}")]
#[view(get(attrs(inline)))]
pub struct HttpStatusError {
  /// Raw HTTP status code.
  #[view(get(const))]
  status: u16,
  /// Truncated UTF-8 preview of the raw response body.
  body: Utf8Bytes,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl HttpStatusError {
  /// Maximum preview byte length preserved from raw error response bodies (`1024` bytes).
  pub const MAX_BODY_PREVIEW_BYTES: usize = 1024;

  /// Creates an [`HttpStatusError`] from an HTTP status code and raw response body bytes.
  #[inline]
  pub fn from_bytes(status: u16, bytes: &[u8]) -> Self {
    let preview = match core::str::from_utf8(bytes) {
      Ok(s) => truncate_utf8(s, Self::MAX_BODY_PREVIEW_BYTES),
      Err(_) => {
        let len = bytes.len().min(Self::MAX_BODY_PREVIEW_BYTES);
        let lossy = std::string::String::from_utf8_lossy(&bytes[..len]);
        return Self {
          status,
          body: utf8_from_string(lossy.into_owned()),
        };
      }
    };
    Self {
      status,
      body: Utf8Bytes::copy_from_str(preview),
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[inline]
fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
  if s.len() <= max_bytes {
    return s;
  }
  let mut idx = max_bytes;
  while idx > 0 && !s.is_char_boundary(idx) {
    idx -= 1;
  }
  &s[..idx]
}

/// Structured Phoenix Eternal API error envelope paired with its HTTP status code.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("HTTP {status} {body}")]
#[view(get(attrs(inline)))]
pub struct ApiErrorResponse {
  /// Raw HTTP status code.
  #[view(get(const))]
  status: u16,
  /// Decoded Phoenix [`ApiError`].
  #[view(skip)]
  body: Box<ApiError>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl ApiErrorResponse {
  /// Creates an [`ApiErrorResponse`] pairing an HTTP status code with a decoded [`ApiError`].
  #[inline]
  pub fn new(status: u16, body: ApiError) -> Self {
    Self {
      status,
      body: Box::new(body),
    }
  }

  /// Borrows the inner [`ApiError`].
  #[inline]
  pub fn api_error(&self) -> &ApiError {
    &self.body
  }

  /// Consumes `self` and returns the inner [`ApiError`].
  #[inline]
  pub fn into_api_error(self) -> ApiError {
    *self.body
  }
}

/// Error returned while decoding a Phoenix Eternal REST or Solana JSON-RPC 2.0 response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum DecodeError {
  /// JSON deserialization failed.
  #[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  #[error("json decode error: {0}")]
  Json(JsonError),
  /// Non-2xx Phoenix REST response carrying a structured `ApiError`.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("{0}")]
  Api(ApiErrorResponse),
  /// Solana JSON-RPC 2.0 response returned an `error` object.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("{0}")]
  Rpc(JsonRpcError),
  /// Non-2xx HTTP response with an empty, HTML, or unrecognized error body.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("{0}")]
  HttpStatus(HttpStatusError),
  /// Raw binary Solana account decoding failed.
  #[error("account decode error: {0}")]
  Account(#[from] AccountDecodeError),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl DecodeError {
  /// Returns the HTTP status code when this error came from a non-2xx HTTP response.
  #[inline]
  pub const fn http_status(&self) -> Option<u16> {
    match self {
      Self::Api(resp) => Some(resp.status()),
      Self::HttpStatus(err) => Some(err.status()),
      _ => None,
    }
  }

  /// Returns the structured Phoenix [`ApiError`] when this error is [`DecodeError::Api`].
  #[inline]
  pub fn api_error(&self) -> Option<&ApiError> {
    match self {
      Self::Api(resp) => Some(resp.api_error()),
      _ => None,
    }
  }

  /// Returns the Solana [`JsonRpcError`] when this error is [`DecodeError::Rpc`].
  #[inline]
  pub fn rpc_error(&self) -> Option<&JsonRpcError> {
    match self {
      Self::Rpc(err) => Some(err),
      _ => None,
    }
  }

  /// Returns `true` if this error indicates HTTP 429 rate limiting.
  #[inline]
  pub fn is_rate_limited(&self) -> bool {
    matches!(self.http_status(), Some(429))
      || self
        .api_error()
        .and_then(ApiError::code)
        .is_some_and(phoenixcurl_types::ApiErrorCode::is_rate_limit)
  }

  /// Returns `true` if this error indicates an HTTP 401 or 403 authentication failure.
  #[inline]
  pub fn is_auth_error(&self) -> bool {
    matches!(self.http_status(), Some(401 | 403))
      || self
        .api_error()
        .and_then(ApiError::code)
        .is_some_and(phoenixcurl_types::ApiErrorCode::is_auth_error)
  }

  /// Returns `true` if this error is a terminal JWT refresh error requiring full re-login
  /// (`invalid_refresh_token`, `refresh_expired`, or `session_missing`).
  #[inline]
  pub fn is_terminal_auth_refresh_error(&self) -> bool {
    self
      .api_error()
      .is_some_and(ApiError::is_terminal_auth_refresh_error)
  }
}

/// Error returned by wallet/transaction signing or JWT authentication boundaries.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum AuthError {
  /// Bearer token string was empty or contained invalid header characters.
  #[error("invalid bearer token")]
  InvalidToken,
  /// No active JWT session is available to refresh or authorize requests.
  #[error("no active JWT session")]
  NoActiveSession,
  /// External signer backend failed.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("signer failed: {0}")]
  Signer(Utf8Bytes),
}

/// Error returned by the transport-blind Phoenix WebSocket session state machine.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum WsProtocolError {
  /// JSON frame encoding failed.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("websocket encode error: {0}")]
  Encode(EncodeError),
  /// JSON frame decoding failed.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("websocket decode error: {0}")]
  Decode(DecodeError),
}

/// Which endpoint URL field failed validation in `Endpoints`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum EndpointUrlField {
  /// Phoenix Eternal REST API base URL.
  #[error("rest_base_url")]
  RestBase,
  /// Phoenix Eternal WebSocket URL.
  #[error("ws_url")]
  WsUrl,
  /// Solana JSON-RPC HTTP URL.
  #[error("solana_rpc_url")]
  SolanaRpc,
  /// Solana WebSocket URL.
  #[error("solana_ws_url")]
  SolanaWs,
}

/// Specific reason an endpoint URL override was rejected.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum InvalidEndpointUrlReason {
  /// URL was empty after trimming.
  #[error("URL must not be empty")]
  Empty,
  /// URL scheme did not match the expected transport (`http://`/`https://` or `ws://`/`wss://`).
  #[error("unsupported URL scheme")]
  InvalidScheme,
  /// URL contained whitespace or ASCII control characters.
  #[error("URL must not contain whitespace or control characters")]
  InvalidCharacters,
  /// URL contained an unexpected query string or fragment.
  #[error("URL must not contain unexpected query or fragment")]
  UnexpectedQueryOrFragment,
  /// URL lacked a non-empty host authority.
  #[error("URL must include a non-empty host")]
  MissingHost,
}

/// Validation error returned when resolving `EndpointOptions`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("invalid {field}: {reason}")]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct EndpointConfigError {
  /// Which endpoint URL field failed validation.
  field: EndpointUrlField,
  /// Why the URL was rejected.
  reason: InvalidEndpointUrlReason,
}
