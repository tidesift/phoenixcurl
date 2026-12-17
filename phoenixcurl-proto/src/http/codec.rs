//! Pluggable JSON codec seam, Phoenix Eternal REST response decoders, and Solana JSON-RPC 2.0
//! envelope decoding.

#[cfg(feature = "serde")]
use std::vec::Vec;

#[cfg(feature = "serde")]
use phoenixcurl_types::{ApiError, Empty, rpc::JsonRpcResponse};
#[cfg(feature = "serde")]
use serde::{Serialize, de::DeserializeOwned};

#[cfg(feature = "serde")]
use crate::error::{ApiErrorResponse, DecodeError, EncodeError, HttpStatusError, JsonError};

/// Pluggable JSON serialization / deserialization seam used across `phoenixcurl-proto`.
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub trait JsonCodec {
  /// Encodes `value` into compact UTF-8 JSON bytes.
  fn encode_vec<T: Serialize + ?Sized>(&self, value: &T) -> Result<Vec<u8>, EncodeError>;

  /// Decodes a value of type `T` from UTF-8 JSON bytes.
  fn decode_slice<T: DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, DecodeError>;
}

/// Default [`JsonCodec`] backed by `serde_json` (`no_std + alloc` and `std` compatible).
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct SerdeJson;

#[cfg(feature = "serde")]
impl JsonCodec for SerdeJson {
  #[inline]
  fn encode_vec<T: Serialize + ?Sized>(&self, value: &T) -> Result<Vec<u8>, EncodeError> {
    serde_json::to_vec(value).map_err(|err| EncodeError::Json(JsonError::from(err)))
  }

  #[inline]
  fn decode_slice<T: DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, DecodeError> {
    serde_json::from_slice(bytes).map_err(|err| DecodeError::Json(JsonError::from(err)))
  }
}

/// Crate-wide default [`JsonCodec`] alias.
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub type DefaultJsonCodec = SerdeJson;

#[cfg(feature = "serde")]
#[inline]
const fn is_success_status(status: u16) -> bool {
  status >= 200 && status < 300
}

#[cfg(feature = "serde")]
#[inline]
fn trim_ascii_whitespace(mut bytes: &[u8]) -> &[u8] {
  while let Some((&first, rest)) = bytes.split_first() {
    if first.is_ascii_whitespace() {
      bytes = rest;
    } else {
      break;
    }
  }
  while let Some((&last, rest)) = bytes.split_last() {
    if last.is_ascii_whitespace() {
      bytes = rest;
    } else {
      break;
    }
  }
  bytes
}

#[cfg(feature = "serde")]
fn decode_non_2xx_error<C: JsonCodec>(codec: &C, status: u16, body: &[u8]) -> DecodeError {
  let trimmed = trim_ascii_whitespace(body);
  if !trimmed.is_empty()
    && trimmed[0] == b'{'
    && let Ok(api_err) = codec.decode_slice::<ApiError>(trimmed)
  {
    return DecodeError::Api(ApiErrorResponse::new(status, api_err));
  }
  DecodeError::HttpStatus(HttpStatusError::from_bytes(status, body))
}

/// Decodes a Phoenix Eternal REST JSON response for any 2xx HTTP status.
///
/// Non-2xx responses carrying a structured Phoenix `ApiError` JSON object decode into
/// [`DecodeError::Api`]; empty or non-JSON error responses fall back to
/// [`DecodeError::HttpStatus`].
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub fn decode_phoenix_response<C: JsonCodec, T: DeserializeOwned>(
  codec: &C,
  status: u16,
  body: &[u8],
) -> Result<T, DecodeError> {
  if !is_success_status(status) {
    return Err(decode_non_2xx_error(codec, status, body));
  }
  codec.decode_slice(body)
}

/// Decodes a void Phoenix Eternal REST response (such as `204 No Content` on `POST /v1/auth/logout`
/// or `{}` on notification acknowledgements).
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub fn decode_phoenix_empty<C: JsonCodec>(
  codec: &C,
  status: u16,
  body: &[u8],
) -> Result<Empty, DecodeError> {
  if !is_success_status(status) {
    return Err(decode_non_2xx_error(codec, status, body));
  }
  let trimmed = trim_ascii_whitespace(body);
  if trimmed.is_empty() {
    return Ok(Empty);
  }
  codec.decode_slice(trimmed)
}

/// Decodes a Solana JSON-RPC 2.0 HTTP response envelope into `Result<T, DecodeError>`.
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub fn decode_solana_rpc_response<C: JsonCodec, T: DeserializeOwned>(
  codec: &C,
  status: u16,
  body: &[u8],
) -> Result<T, DecodeError> {
  if !is_success_status(status) {
    let trimmed = trim_ascii_whitespace(body);
    if !trimmed.is_empty()
      && trimmed[0] == b'{'
      && let Ok(env) = codec.decode_slice::<JsonRpcResponse<Empty>>(trimmed)
      && let Err(rpc_err) = env.into_result()
    {
      return Err(DecodeError::Rpc(rpc_err));
    }
    return Err(DecodeError::HttpStatus(HttpStatusError::from_bytes(
      status, body,
    )));
  }
  let envelope: JsonRpcResponse<T> = codec.decode_slice(body)?;
  envelope.into_result().map_err(DecodeError::Rpc)
}
