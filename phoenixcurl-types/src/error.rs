//! Error models, HTTP and JSON-RPC error payloads, empty response markers, and parse/validation
//! errors for Phoenix Perpetuals.

use core::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use thiserror::Error;
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::Utf8Bytes;

/// Transparent numeric HTTP or Phoenix API error code (`i32`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ApiErrorCode(i32);

impl ApiErrorCode {
  /// HTTP 400 Bad Request (`400`).
  pub const BAD_REQUEST: Self = Self(400);
  /// HTTP 401 Unauthorized (`401`).
  pub const UNAUTHORIZED: Self = Self(401);
  /// HTTP 403 Forbidden (`403`).
  pub const FORBIDDEN: Self = Self(403);
  /// HTTP 404 Not Found (`404`).
  pub const NOT_FOUND: Self = Self(404);
  /// HTTP 409 Conflict (`409`).
  pub const CONFLICT: Self = Self(409);
  /// HTTP 422 Unprocessable Entity (`422`).
  pub const UNPROCESSABLE_ENTITY: Self = Self(422);
  /// HTTP 429 Too Many Requests (`429`).
  pub const RATE_LIMITED: Self = Self(429);
  /// HTTP 500 Internal Server Error (`500`).
  pub const INTERNAL_SERVER_ERROR: Self = Self(500);
  /// HTTP 503 Service Unavailable (`503`).
  pub const SERVICE_UNAVAILABLE: Self = Self(503);

  /// Creates an [`ApiErrorCode`] from its raw numeric value.
  #[inline]
  pub const fn new(code: i32) -> Self {
    Self(code)
  }

  /// Returns the raw numeric error code.
  #[inline]
  pub const fn get(self) -> i32 {
    self.0
  }

  /// Returns `true` if this error indicates rate limiting (`429`).
  #[inline]
  pub const fn is_rate_limit(self) -> bool {
    self.0 == 429
  }

  /// Returns `true` if this error indicates an authentication or authorization failure (`401`/`403`).
  #[inline]
  pub const fn is_auth_error(self) -> bool {
    matches!(self.0, 401 | 403)
  }
}

impl From<i32> for ApiErrorCode {
  #[inline]
  fn from(code: i32) -> Self {
    Self(code)
  }
}

impl From<ApiErrorCode> for i32 {
  #[inline]
  fn from(code: ApiErrorCode) -> Self {
    code.0
  }
}

impl fmt::Display for ApiErrorCode {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

/// Empty payload placeholder for void REST responses and parameterless WebSocket channels.
///
/// Accepts `null`, `{}`, or unit on deserialization and serializes as `{}`. Under `strict-serde`,
/// rejects any field inside a JSON object.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy)]
pub struct Empty;

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor},
    ser::SerializeMap,
  };

  impl Serialize for Empty {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let map = serializer.serialize_map(Some(0))?;
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for Empty {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct EmptyVisitor;

      impl<'de> Visitor<'de> for EmptyVisitor {
        type Value = Empty;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("null or an empty JSON object")
        }

        fn visit_unit<E: DeError>(self) -> Result<Self::Value, E> {
          Ok(Empty)
        }

        fn visit_none<E: DeError>(self) -> Result<Self::Value, E> {
          Ok(Empty)
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          #[cfg(feature = "strict-serde")]
          {
            struct RejectKey;

            impl Visitor<'_> for RejectKey {
              type Value = ();

              fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("no fields")
              }

              fn visit_str<E: DeError>(self, key: &str) -> Result<(), E> {
                Err(E::unknown_field(key, &[]))
              }
            }

            struct RejectKeySeed;

            impl<'de> serde::de::DeserializeSeed<'de> for RejectKeySeed {
              type Value = ();

              fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
                deserializer.deserialize_str(RejectKey)
              }
            }

            if map.next_key_seed(RejectKeySeed)?.is_some() {
              return Err(A::Error::custom("unexpected field in empty object"));
            }
          }
          #[cfg(not(feature = "strict-serde"))]
          while map
            .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
            .is_some()
          {}
          Ok(Empty)
        }
      }

      deserializer.deserialize_any(EmptyVisitor)
    }
  }
};

/// Structured error payload returned by Phoenix Eternal REST endpoints.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("Phoenix API error: {error}")]
#[view(new(attrs(inline)), with(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApiError {
  /// Machine-readable or primary error string (for example, `"invalid_refresh_token"`).
  #[view(new(into), get(const = false))]
  error: Utf8Bytes,
  /// Optional human-readable error message.
  #[view(option, default(value = None), get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  message: Option<Utf8Bytes>,
  /// Optional numeric HTTP or application error code.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  code: Option<ApiErrorCode>,
  /// Optional structured detail string.
  #[view(option, default(value = None), get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  details: Option<Utf8Bytes>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl ApiError {
  /// Returns `true` if this error signals a terminal JWT refresh failure requiring full re-login
  /// (`invalid_refresh_token`, `refresh_expired`, or `session_missing`).
  #[inline]
  pub fn is_terminal_auth_refresh_error(&self) -> bool {
    matches!(
      self.error.as_str(),
      "invalid_refresh_token" | "refresh_expired" | "session_missing"
    )
  }
}

/// Solana JSON-RPC 2.0 error object returned inside a failed RPC response.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("Solana JSON-RPC error {code}: {message}")]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct JsonRpcError {
  /// Standard or Solana-specific JSON-RPC error code.
  code: i64,
  /// Human-readable error description.
  #[view(new(into), get(const = false))]
  message: Utf8Bytes,
}

/// Cursor pagination metadata returned by paginated Phoenix Eternal history endpoints.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Pagination {
  /// Opaque cursor to request the next page, if present.
  #[view(option, default(value = None), get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist beyond the current result set.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  has_more: Option<bool>,
  /// Optional total matching item count reported by the server.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total: Option<u64>,
}

/// Error returned when parsing a [`Decimal`](crate::decimal::Decimal) fails.
#[derive(Debug, Clone, PartialEq, Error)]
#[error("invalid decimal value: {0}")]
pub struct ParseDecimalError(rust_decimal::Error);

impl ParseDecimalError {
  #[inline]
  pub(crate) const fn new(inner: rust_decimal::Error) -> Self {
    Self(inner)
  }
}

/// Error returned when parsing a closed enumeration from a wire string fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("invalid value for {expected}")]
#[view(view = copy, get(const, attrs(inline)))]
pub struct ParseEnumError {
  /// Name of the target enumeration type.
  expected: &'static str,
}

impl ParseEnumError {
  /// Creates a [`ParseEnumError`] naming the expected enum type.
  #[inline]
  pub const fn new(expected: &'static str) -> Self {
    Self { expected }
  }
}

/// Error returned when decoding a Base58 Solana identifier fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum Base58Error {
  /// Input contained a character outside the Bitcoin/Solana Base58 alphabet.
  #[error("invalid Base58 character")]
  InvalidCharacter,
  /// Decoded byte length did not match the expected fixed size.
  #[error("invalid Base58 byte length")]
  InvalidLength,
}

/// Error returned when parsing a Solana [`Pubkey`](crate::solana::Pubkey) from Base58 fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, Error, View)]
#[error("invalid Solana pubkey: expected Base58-encoded 32-byte key")]
#[view(view = copy)]
pub struct InvalidPubkeyError;

impl InvalidPubkeyError {
  /// Creates a new [`InvalidPubkeyError`].
  #[inline]
  pub const fn new() -> Self {
    Self
  }
}

impl From<Base58Error> for InvalidPubkeyError {
  #[inline]
  fn from(_: Base58Error) -> Self {
    Self
  }
}

/// Error returned when parsing a Solana [`Signature`](crate::solana::Signature) from Base58 fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, Error, View)]
#[error("invalid Solana signature: expected Base58-encoded 64-byte signature")]
#[view(view = copy)]
pub struct InvalidSignatureError;

impl InvalidSignatureError {
  /// Creates a new [`InvalidSignatureError`].
  #[inline]
  pub const fn new() -> Self {
    Self
  }
}

impl From<Base58Error> for InvalidSignatureError {
  #[inline]
  fn from(_: Base58Error) -> Self {
    Self
  }
}
