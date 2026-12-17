//! Request body containers, path-segment escaping, and RFC 3986 query-string formatting.

#[cfg(feature = "serde")]
use core::fmt::Write as _;
#[cfg(feature = "serde")]
use std::string::String;
use std::vec::Vec;

use vitrina::View;

/// Serialized HTTP request body produced by an `HttpOperation`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum EncodedBody {
  /// No request body (`GET` operations).
  #[default]
  #[view(skip)]
  Empty,
  /// Compact UTF-8 JSON body (`POST` operations and Solana JSON-RPC requests).
  Json(Vec<u8>),
}

impl EncodedBody {
  /// Returns `true` if there is no body payload.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.as_bytes().is_empty()
  }

  /// Returns `true` if this body is [`EncodedBody::Empty`].
  #[inline]
  pub const fn is_none(&self) -> bool {
    matches!(self, Self::Empty)
  }

  /// Returns the raw body bytes (empty slice for [`EncodedBody::Empty`]).
  #[inline]
  pub fn as_bytes(&self) -> &[u8] {
    match self {
      Self::Empty => &[],
      Self::Json(bytes) => bytes.as_slice(),
    }
  }

  /// Returns the byte length of the serialized body (`0` for [`EncodedBody::Empty`]).
  #[inline]
  pub fn len(&self) -> usize {
    self.as_bytes().len()
  }

  /// Returns `Some("application/json")` when a JSON body is present, or `None` for empty bodies.
  #[inline]
  pub const fn content_type(&self) -> Option<&'static str> {
    match self {
      Self::Empty => None,
      Self::Json(_) => Some(crate::network::CONTENT_TYPE_JSON),
    }
  }
}

#[cfg(feature = "serde")]
const HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";

#[cfg(feature = "serde")]
pub(crate) fn push_percent_encoded(out: &mut String, input: &str) {
  for &b in input.as_bytes() {
    if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
      out.push(b as char);
    } else {
      out.push('%');
      out.push(HEX_UPPER[(b >> 4) as usize] as char);
      out.push(HEX_UPPER[(b & 0x0F) as usize] as char);
    }
  }
}

#[cfg(feature = "serde")]
pub(crate) fn encode_path_with_segment(prefix: &str, segment: &str) -> String {
  let mut out = String::with_capacity(prefix.len() + segment.len());
  out.push_str(prefix);
  push_percent_encoded(&mut out, segment);
  out
}

#[cfg(feature = "serde")]
pub(crate) fn encode_path_with_middle_segment(prefix: &str, segment: &str, suffix: &str) -> String {
  let mut out = String::with_capacity(prefix.len() + segment.len() + suffix.len());
  out.push_str(prefix);
  push_percent_encoded(&mut out, segment);
  out.push_str(suffix);
  out
}

#[cfg(feature = "serde")]
pub(crate) fn validate_non_empty_segment<'a>(
  field: &'static str,
  value: &'a str,
) -> Result<&'a str, crate::error::EncodeError> {
  if value.trim().is_empty() {
    let mut msg = String::from(field);
    msg.push_str(" must not be empty");
    return Err(crate::error::EncodeError::InvalidParameter(
      crate::utf8_from_string(msg),
    ));
  }
  Ok(value)
}

/// Deterministic query-string builder with RFC 3986 percent-encoding.
#[cfg(feature = "serde")]
#[derive(Debug, Default)]
pub(crate) struct QueryBuilder {
  buf: String,
}

#[cfg(feature = "serde")]
impl QueryBuilder {
  #[inline]
  pub(crate) fn new() -> Self {
    Self { buf: String::new() }
  }

  #[inline]
  fn push_sep(&mut self) {
    if !self.buf.is_empty() {
      self.buf.push('&');
    }
  }

  pub(crate) fn push_str(&mut self, key: &str, value: &str) {
    self.push_sep();
    self.buf.push_str(key);
    self.buf.push('=');
    push_percent_encoded(&mut self.buf, value);
  }

  pub(crate) fn push_u64(&mut self, key: &str, value: u64) {
    self.push_sep();
    self.buf.push_str(key);
    self.buf.push('=');
    let _ = write!(self.buf, "{value}");
  }

  pub(crate) fn push_i64(&mut self, key: &str, value: i64) {
    self.push_sep();
    self.buf.push_str(key);
    self.buf.push('=');
    let _ = write!(self.buf, "{value}");
  }

  pub(crate) fn push_u8(&mut self, key: &str, value: u8) {
    self.push_sep();
    self.buf.push_str(key);
    self.buf.push('=');
    let _ = write!(self.buf, "{value}");
  }

  pub(crate) fn finish(self, path: &str) -> String {
    if self.buf.is_empty() {
      return String::from(path);
    }
    let mut out = String::with_capacity(path.len() + 1 + self.buf.len());
    out.push_str(path);
    out.push('?');
    out.push_str(&self.buf);
    out
  }
}
