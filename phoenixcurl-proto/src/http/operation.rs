//! Transport-blind HTTP request descriptors and the [`HttpOperation`] trait for Phoenix Eternal
//! REST and Solana JSON-RPC 2.0 endpoints.

use std::{string::String, vec::Vec};

use vitrina::View;

use crate::{
  auth::{AccessTokenSource, BearerToken},
  error::AuthError,
  http::body::EncodedBody,
  network::{AUTHORIZATION_HEADER, CONTENT_TYPE_HEADER, EndpointSurface, HttpMethod},
};
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::codec::JsonCodec,
};

/// Complete transport-blind HTTP request encoded by an [`HttpOperation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
pub struct EncodedRequest {
  /// Target HTTP surface (`PhoenixRest` or `SolanaRpc`).
  #[view(get(const))]
  surface: EndpointSurface,
  /// HTTP method (`GET` or `POST`).
  #[view(get(const))]
  method: HttpMethod,
  /// Exact request path and query string (always `"/"` for Solana JSON-RPC requests).
  path_and_query: String,
  /// Serialized HTTP request body.
  body: EncodedBody,
  /// Whether this route requires a Bearer JWT access token.
  #[view(get(const))]
  requires_auth: bool,
  /// Rate-limit weight consumed by this request.
  #[view(get(const))]
  weight: u32,
  /// Attached Bearer JWT access token, when authorized.
  bearer_token: Option<BearerToken>,
}

impl EncodedRequest {
  /// Constructs a new unauthorized [`EncodedRequest`].
  #[inline]
  pub fn new(
    surface: EndpointSurface,
    method: HttpMethod,
    path_and_query: impl Into<String>,
    body: EncodedBody,
    requires_auth: bool,
    weight: u32,
  ) -> Self {
    Self {
      surface,
      method,
      path_and_query: path_and_query.into(),
      body,
      requires_auth,
      weight,
      bearer_token: None,
    }
  }

  /// Returns `Some("application/json")` when a JSON body is present, or `None` otherwise.
  #[inline]
  pub const fn content_type(&self) -> Option<&'static str> {
    self.body.content_type()
  }

  /// Attaches a [`BearerToken`] to this request, returning `self`.
  #[inline]
  pub fn with_bearer_token(mut self, token: BearerToken) -> Self {
    self.bearer_token = Some(token);
    self
  }

  /// Attaches a [`BearerToken`] to this request in place.
  #[inline]
  pub fn set_bearer_token(&mut self, token: BearerToken) {
    self.bearer_token = Some(token);
  }

  /// Populates the Bearer JWT access token from `source` if [`requires_auth`](Self::requires_auth)
  /// is `true`.
  ///
  /// Public routes leave `bearer_token` untouched and return `Ok(())`.
  pub fn authorize_with<S: AccessTokenSource>(&mut self, source: &S) -> Result<(), AuthError> {
    if !self.requires_auth {
      return Ok(());
    }
    let token = source.bearer_token().ok_or(AuthError::NoActiveSession)?;
    self.bearer_token = Some(token);
    Ok(())
  }

  /// Collects all HTTP headers to emit on the wire (`content-type` when a body is present, plus
  /// `authorization: Bearer <token>` when authorized).
  pub fn headers(&self) -> Vec<(&'static str, String)> {
    let mut out = Vec::with_capacity(2);
    if let Some(content_type) = self.content_type() {
      out.push((CONTENT_TYPE_HEADER, String::from(content_type)));
    }
    if let Some(token) = &self.bearer_token {
      out.push((AUTHORIZATION_HEADER, token.authorization_header_value()));
    }
    out
  }
}

/// Transport-blind HTTP operation pairing request encoding with typed response decoding across
/// Phoenix Eternal REST `/v1/*` and Solana JSON-RPC 2.0 endpoints.
pub trait HttpOperation {
  /// Typed payload decoded from a successful HTTP response.
  type Response;

  /// Target HTTP surface (`PhoenixRest` or `SolanaRpc`).
  const SURFACE: EndpointSurface = EndpointSurface::PhoenixRest;

  /// Whether this route requires a Bearer JWT access token.
  const REQUIRES_AUTH: bool = false;

  /// Rate-limit weight consumed by this operation.
  const WEIGHT: u32 = 1;

  /// Encodes this operation into a transport-blind [`EncodedRequest`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError>;

  /// Decodes an HTTP response `(status, body)` into [`Self::Response`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError>;
}
