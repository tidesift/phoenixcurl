//! Pluggable JSON codec seam, Phoenix Eternal REST response decoders, and Solana JSON-RPC 2.0
//! envelope decoding built on `tidecurl_utils`.

#[cfg(feature = "serde")]
use phoenixcurl_types::{ApiError, Empty, rpc::JsonRpcResponse};
#[cfg(feature = "serde")]
use serde::de::DeserializeOwned;
#[cfg(feature = "serde")]
use tidecurl_utils::http::{is_success_status, trim_ascii_whitespace};
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use tidecurl_utils::{DefaultJsonCodec, JsonCodec, SerdeJson};

#[cfg(feature = "serde")]
use crate::error::{ApiErrorResponse, DecodeError, HttpStatusError};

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
  codec.decode_slice(body).map_err(DecodeError::from)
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
  codec.decode_slice(trimmed).map_err(DecodeError::from)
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
