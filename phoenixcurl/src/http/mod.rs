//! Synchronous and asynchronous HTTP clients for Phoenix Eternal REST `/v1/*` and Solana
//! JSON-RPC 2.0 endpoints built on [`tidecurl_transport`] and [`phoenixcurl_proto`].

use std::time::{SystemTime, UNIX_EPOCH};

use phoenixcurl_proto::{
  AUTHORIZATION_HEADER, AccessTokenSource, AuthError, BearerToken, DecodeError, EncodeError,
  EncodedRequest, EndpointConfigError, EndpointOptions, Endpoints, JwtSessionTracker, Network,
  PhoenixResponseHeaders, RateLimitBudget,
};
#[cfg(feature = "serde")]
use phoenixcurl_proto::{
  DefaultJsonCodec, HttpOperation, JsonCodec,
  http::auth::{LoginWallet, LogoutAuthSession, RefreshAuthSession},
};
use phoenixcurl_types::rest::auth::AuthSession;
#[cfg(feature = "serde")]
use phoenixcurl_types::rest::auth::WalletLoginRequest;
pub use tidecurl_transport::FailedResponse;
#[cfg(any(feature = "ureq", feature = "reqwest"))]
use tidecurl_transport::HttpClientOptions;
#[cfg(feature = "reqwest")]
use tidecurl_transport::ReqwestTransport;
#[cfg(feature = "ureq")]
use tidecurl_transport::UreqTransport;
#[cfg(feature = "serde")]
use tidecurl_transport::http_types::Response;
use tidecurl_transport::{
  AsyncHttpTransport, HttpOptionsError, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
  http_types::{HeaderMap, HeaderValue, header::CONTENT_TYPE},
};
use vitrina::View;

#[inline]
fn system_time_secs() -> u64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_or(0, |d| d.as_secs())
}

/// Error returned by [`SyncHttpClient`] and [`AsyncHttpClient`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum HttpClientError<E> {
  /// Phoenix endpoint configuration validation failed.
  #[error("invalid Phoenix endpoint configuration: {0}")]
  EndpointConfig(#[from] EndpointConfigError),

  /// HTTP transport option or header validation failed.
  #[error("invalid HTTP client options or header: {0}")]
  Options(#[from] HttpOptionsError),

  /// Bearer JWT authentication or session lookup failed before any network I/O.
  #[error("Phoenix authentication error: {0}")]
  Auth(#[from] AuthError),

  /// Encoding the Phoenix REST or Solana JSON-RPC HTTP operation failed before any network I/O.
  #[error("failed to encode Phoenix HTTP request: {0}")]
  Encode(#[from] EncodeError),

  /// The backing HTTP transport failed (DNS, TCP, TLS, timeout, or I/O error).
  #[error("HTTP transport failed: {0}")]
  Transport(#[source] E),

  /// Decoding the HTTP response status or body failed, retaining the full [`RawHttpResponse`]
  /// inside [`FailedResponse`].
  #[error("failed to decode Phoenix HTTP response: {0}")]
  Decode(#[from] FailedResponse<DecodeError>),
}

/// Converts a protocol-layer [`EncodedRequest`] into a wire-ready [`RawHttpRequest`] targeting
/// `endpoints`.
///
/// Routes requests according to `EncodedRequest::surface` (`PhoenixRest` joins against
/// `rest_base_url`; `SolanaRpc` preserves `solana_rpc_url` verbatim so RPC provider API keys in
/// paths or query strings stay intact), omits `Content-Type` on bodyless `GET` requests, and marks
/// any `Authorization: Bearer ...` header as sensitive so it is redacted in `Debug` output.
pub fn build_raw_request(
  endpoints: &Endpoints,
  request: &EncodedRequest,
) -> Result<RawHttpRequest, HttpOptionsError> {
  let method = request.method();
  let url = endpoints.resolve_url(request.surface(), request.path_and_query());
  let body = request.body().clone();
  let content_type = request.content_type();

  let mut raw = RawHttpRequest::new(method, url.as_str()).with_body(body);
  if let Some(ct) = content_type {
    raw = raw.with_header(CONTENT_TYPE, HeaderValue::from_static(ct));
  }
  if let Some(token) = request.bearer_token() {
    raw =
      raw.try_with_sensitive_header(AUTHORIZATION_HEADER, &token.authorization_header_value())?;
  }
  Ok(raw)
}

/// Parses Phoenix Eternal operational response headers (`x-phoenix-ctr-hash` and `retry-after`)
/// from an [`http::HeaderMap`](HeaderMap).
///
/// Works on headers from both successful
/// [`http::Response`](tidecurl_transport::http_types::Response) values and failed
/// [`RawHttpResponse`] values inside [`FailedResponse`].
pub fn parse_response_headers(headers: &HeaderMap) -> PhoenixResponseHeaders {
  PhoenixResponseHeaders::parse(
    headers
      .iter()
      .filter_map(|(name, value)| value.to_str().ok().map(|val| (name.as_str(), val))),
  )
}

/// Parses Phoenix operational response headers from `headers`, reconciles any `retry-after`
/// backoff into `budget` at `now_ms`, and returns the parsed [`PhoenixResponseHeaders`].
pub fn apply_response_headers(
  budget: &mut RateLimitBudget,
  now_ms: u64,
  headers: &HeaderMap,
) -> PhoenixResponseHeaders {
  let parsed = parse_response_headers(headers);
  budget.apply_response_headers(now_ms, &parsed);
  parsed
}

/// Synchronous Phoenix Eternal REST and Solana JSON-RPC HTTP client backed by any
/// [`SyncHttpTransport`].
///
/// [`Endpoints`], [`BearerToken`], and [`JwtSessionTracker`] redact endpoint URLs and JWT
/// credentials in `Debug` output.
#[derive(Debug, Clone)]
pub struct SyncHttpClient<T> {
  endpoints: Endpoints,
  bearer_token: Option<BearerToken>,
  session: JwtSessionTracker,
  transport: T,
}

impl<T> SyncHttpClient<T> {
  /// Constructs a client targeting validated `endpoints` using `transport`.
  #[inline]
  pub const fn new(endpoints: Endpoints, transport: T) -> Self {
    Self {
      endpoints,
      bearer_token: None,
      session: JwtSessionTracker::new(),
      transport,
    }
  }

  /// Constructs a client targeting the canonical URLs of `network` using `transport`.
  #[inline]
  pub fn official(network: Network, transport: T) -> Self {
    Self::new(Endpoints::official(network), transport)
  }

  /// Validates `options` and constructs a client using `transport`.
  #[inline]
  pub fn from_endpoint_options(
    options: &EndpointOptions,
    transport: T,
  ) -> Result<Self, EndpointConfigError> {
    Ok(Self::new(options.resolve()?, transport))
  }

  /// Installs a static [`BearerToken`] for authenticated Phoenix Eternal REST routes, clearing any
  /// active [`JwtSessionTracker`] state.
  #[must_use]
  #[inline]
  pub fn with_bearer_token(mut self, token: BearerToken) -> Self {
    self.set_bearer_token(token);
    self
  }

  /// Installs an optional static [`BearerToken`], clearing any stored static token when `None`.
  #[must_use]
  #[inline]
  pub fn with_opt_bearer_token(mut self, token: Option<BearerToken>) -> Self {
    match token {
      Some(tok) => self.set_bearer_token(tok),
      None => self.clear_bearer_token(),
    }
    self
  }

  /// Replaces the static [`BearerToken`] in place and clears any active [`JwtSessionTracker`]
  /// state.
  #[inline]
  pub fn set_bearer_token(&mut self, token: BearerToken) {
    self.session.invalidate();
    self.bearer_token = Some(token);
  }

  /// Clears any stored static [`BearerToken`].
  #[inline]
  pub fn clear_bearer_token(&mut self) {
    self.bearer_token = None;
  }

  /// Installs an authenticated [`AuthSession`] at the current wall-clock time, rotating any
  /// existing session into Phoenix's 30-second grace window.
  #[must_use]
  #[inline]
  pub fn with_session(mut self, session: AuthSession) -> Self {
    self.set_session(session);
    self
  }

  /// Replaces the underlying [`JwtSessionTracker`] and clears any static [`BearerToken`].
  #[must_use]
  #[inline]
  pub fn with_session_tracker(mut self, session: JwtSessionTracker) -> Self {
    self.bearer_token = None;
    self.session = session;
    self
  }

  /// Installs or rotates an [`AuthSession`] in place at the current wall-clock time.
  #[inline]
  pub fn set_session(&mut self, session: AuthSession) {
    self.bearer_token = None;
    self.session.rotate(system_time_secs(), session);
  }

  /// Clears any active [`JwtSessionTracker`] session and grace-window token.
  #[inline]
  pub fn clear_session(&mut self) {
    self.session.invalidate();
  }

  /// Returns the validated Phoenix [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the [`JwtSessionTracker`].
  #[inline]
  pub const fn session(&self) -> &JwtSessionTracker {
    &self.session
  }

  /// Returns a mutable reference to the [`JwtSessionTracker`].
  #[inline]
  pub const fn session_mut(&mut self) -> &mut JwtSessionTracker {
    &mut self.session
  }

  /// Returns the active [`BearerToken`] from the tracked JWT session or static token override, if
  /// any.
  #[inline]
  pub fn bearer_token(&self) -> Option<BearerToken> {
    self
      .session
      .bearer_token()
      .or_else(|| self.bearer_token.clone())
  }

  /// Returns a shared reference to the backing transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }
}

impl<T> AccessTokenSource for SyncHttpClient<T> {
  #[inline]
  fn bearer_token(&self) -> Option<BearerToken> {
    SyncHttpClient::bearer_token(self)
  }
}

impl<T: SyncHttpTransport> SyncHttpClient<T> {
  /// Dispatches an already-encoded [`EncodedRequest`] synchronously and returns the raw HTTP
  /// response.
  ///
  /// When `request.requires_auth()` is `true` and no [`BearerToken`] is already attached to
  /// `request`, authorizes it from this client's session or static token (returning
  /// [`HttpClientError::Auth`] before any network I/O if unauthenticated). Public Phoenix REST and
  /// Solana JSON-RPC requests never receive the client's Phoenix JWT automatically.
  pub fn send_encoded(
    &self,
    request: &EncodedRequest,
  ) -> Result<RawHttpResponse, HttpClientError<T::Error>> {
    let raw = if request.requires_auth() && request.bearer_token().is_none() {
      let mut authorized = request.clone();
      authorized.authorize_with(self)?;
      build_raw_request(&self.endpoints, &authorized)?
    } else {
      build_raw_request(&self.endpoints, request)?
    };
    self.transport.send(raw).map_err(HttpClientError::Transport)
  }

  /// Encodes, authorizes (when required), transmits, and decodes a typed [`HttpOperation`] using
  /// [`DefaultJsonCodec`], returning the full HTTP [`Response`] carrying
  /// [`Op::Response`](HttpOperation::Response).
  ///
  /// Call `.into_body()` on the returned [`Response`] to unwrap the decoded payload.
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  #[inline]
  pub fn execute<Op: HttpOperation>(
    &self,
    operation: &Op,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    self.execute_with_codec(operation, &DefaultJsonCodec::default())
  }

  /// Encodes, authorizes (when required), transmits, and decodes a typed [`HttpOperation`] using a
  /// custom [`JsonCodec`], returning the full HTTP [`Response`] carrying
  /// [`Op::Response`](HttpOperation::Response).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  #[inline]
  pub fn execute_with_codec<Op: HttpOperation, C: JsonCodec>(
    &self,
    operation: &Op,
    codec: &C,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    self.execute_authorized_with_codec(operation, self, codec)
  }

  /// Encodes, authorizes against an external [`AccessTokenSource`], transmits, and decodes a typed
  /// [`HttpOperation`] using [`DefaultJsonCodec`], returning the full HTTP [`Response`] carrying
  /// [`Op::Response`](HttpOperation::Response).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  #[inline]
  pub fn execute_authorized<Op: HttpOperation, S: AccessTokenSource>(
    &self,
    operation: &Op,
    token_source: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    self.execute_authorized_with_codec(operation, token_source, &DefaultJsonCodec::default())
  }

  /// Encodes, authorizes against an external [`AccessTokenSource`], transmits, and decodes a typed
  /// [`HttpOperation`] using a custom [`JsonCodec`], returning the full HTTP [`Response`] carrying
  /// [`Op::Response`](HttpOperation::Response).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn execute_authorized_with_codec<Op: HttpOperation, S: AccessTokenSource, C: JsonCodec>(
    &self,
    operation: &Op,
    token_source: &S,
    codec: &C,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let mut encoded = operation.encode(codec)?;
    encoded.authorize_with(token_source)?;
    let response = self.send_encoded(&encoded)?;
    Ok(response.decode_with(|raw| operation.decode(codec, raw.status_code(), raw.body()))?)
  }

  /// Exchanges a signed wallet login challenge via `POST /v1/auth/login/wallet`, installs the
  /// resulting [`AuthSession`] into this client's [`JwtSessionTracker`], and returns the full HTTP
  /// [`Response`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn login_wallet(
    &mut self,
    request: WalletLoginRequest,
  ) -> Result<Response<AuthSession>, HttpClientError<T::Error>> {
    let response = self.execute(&LoginWallet::new(request))?;
    self.set_session(response.body().clone());
    Ok(response)
  }

  /// Rotates the active single-use refresh token via `POST /v1/auth/refresh`, moving the previous
  /// access token into the 30-second rotation grace window and returning the full HTTP
  /// [`Response`].
  ///
  /// Automatically invalidates the tracked session if Phoenix returns a terminal refresh error
  /// (`invalid_refresh_token`, `refresh_expired`, or `session_missing`).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn refresh_session(&mut self) -> Result<Response<AuthSession>, HttpClientError<T::Error>> {
    let request = self.session.refresh_request()?;
    match self.execute(&RefreshAuthSession::new(request)) {
      Ok(next) => {
        self.set_session(next.body().clone());
        Ok(next)
      }
      Err(err) => {
        if let HttpClientError::Decode(ref failed) = err
          && failed.error().is_terminal_auth_refresh_error()
        {
          self.session.invalidate();
        }
        Err(err)
      }
    }
  }

  /// Revokes the active refresh token via `POST /v1/auth/logout`, clears stored session state, and
  /// returns the full HTTP [`Response`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn logout_session(&mut self) -> Result<Response<()>, HttpClientError<T::Error>> {
    let request = self.session.refresh_request()?;
    let response = self.execute(&LogoutAuthSession::new(request))?;
    self.session.invalidate();
    self.bearer_token = None;
    Ok(response.map(|_| ()))
  }
}

/// Asynchronous Phoenix Eternal REST and Solana JSON-RPC HTTP client backed by any
/// [`AsyncHttpTransport`].
///
/// [`Endpoints`], [`BearerToken`], and [`JwtSessionTracker`] redact endpoint URLs and JWT
/// credentials in `Debug` output.
#[derive(Debug, Clone)]
pub struct AsyncHttpClient<T> {
  endpoints: Endpoints,
  bearer_token: Option<BearerToken>,
  session: JwtSessionTracker,
  transport: T,
}

impl<T> AsyncHttpClient<T> {
  /// Constructs an async client targeting validated `endpoints` using `transport`.
  #[inline]
  pub const fn new(endpoints: Endpoints, transport: T) -> Self {
    Self {
      endpoints,
      bearer_token: None,
      session: JwtSessionTracker::new(),
      transport,
    }
  }

  /// Constructs an async client targeting the canonical URLs of `network` using `transport`.
  #[inline]
  pub fn official(network: Network, transport: T) -> Self {
    Self::new(Endpoints::official(network), transport)
  }

  /// Validates `options` and constructs an async client using `transport`.
  #[inline]
  pub fn from_endpoint_options(
    options: &EndpointOptions,
    transport: T,
  ) -> Result<Self, EndpointConfigError> {
    Ok(Self::new(options.resolve()?, transport))
  }

  /// Installs a static [`BearerToken`] for authenticated Phoenix Eternal REST routes, clearing any
  /// active [`JwtSessionTracker`] state.
  #[must_use]
  #[inline]
  pub fn with_bearer_token(mut self, token: BearerToken) -> Self {
    self.set_bearer_token(token);
    self
  }

  /// Installs an optional static [`BearerToken`], clearing any stored static token when `None`.
  #[must_use]
  #[inline]
  pub fn with_opt_bearer_token(mut self, token: Option<BearerToken>) -> Self {
    match token {
      Some(tok) => self.set_bearer_token(tok),
      None => self.clear_bearer_token(),
    }
    self
  }

  /// Replaces the static [`BearerToken`] in place and clears any active [`JwtSessionTracker`]
  /// state.
  #[inline]
  pub fn set_bearer_token(&mut self, token: BearerToken) {
    self.session.invalidate();
    self.bearer_token = Some(token);
  }

  /// Clears any stored static [`BearerToken`].
  #[inline]
  pub fn clear_bearer_token(&mut self) {
    self.bearer_token = None;
  }

  /// Installs an authenticated [`AuthSession`] at the current wall-clock time, rotating any
  /// existing session into Phoenix's 30-second grace window.
  #[must_use]
  #[inline]
  pub fn with_session(mut self, session: AuthSession) -> Self {
    self.set_session(session);
    self
  }

  /// Replaces the underlying [`JwtSessionTracker`] and clears any static [`BearerToken`].
  #[must_use]
  #[inline]
  pub fn with_session_tracker(mut self, session: JwtSessionTracker) -> Self {
    self.bearer_token = None;
    self.session = session;
    self
  }

  /// Installs or rotates an [`AuthSession`] in place at the current wall-clock time.
  #[inline]
  pub fn set_session(&mut self, session: AuthSession) {
    self.bearer_token = None;
    self.session.rotate(system_time_secs(), session);
  }

  /// Clears any active [`JwtSessionTracker`] session and grace-window token.
  #[inline]
  pub fn clear_session(&mut self) {
    self.session.invalidate();
  }

  /// Returns the validated Phoenix [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the [`JwtSessionTracker`].
  #[inline]
  pub const fn session(&self) -> &JwtSessionTracker {
    &self.session
  }

  /// Returns a mutable reference to the [`JwtSessionTracker`].
  #[inline]
  pub const fn session_mut(&mut self) -> &mut JwtSessionTracker {
    &mut self.session
  }

  /// Returns the active [`BearerToken`] from the tracked JWT session or static token override, if
  /// any.
  #[inline]
  pub fn bearer_token(&self) -> Option<BearerToken> {
    self
      .session
      .bearer_token()
      .or_else(|| self.bearer_token.clone())
  }

  /// Returns a shared reference to the backing transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }
}

impl<T> AccessTokenSource for AsyncHttpClient<T> {
  #[inline]
  fn bearer_token(&self) -> Option<BearerToken> {
    AsyncHttpClient::bearer_token(self)
  }
}

impl<T: AsyncHttpTransport> AsyncHttpClient<T> {
  /// Dispatches an already-encoded [`EncodedRequest`] asynchronously and returns the raw HTTP
  /// response.
  ///
  /// When `request.requires_auth()` is `true` and no [`BearerToken`] is already attached to
  /// `request`, authorizes it from this client's session or static token (returning
  /// [`HttpClientError::Auth`] before any network I/O if unauthenticated). Public Phoenix REST and
  /// Solana JSON-RPC requests never receive the client's Phoenix JWT automatically.
  pub async fn send_encoded(
    &self,
    request: &EncodedRequest,
  ) -> Result<RawHttpResponse, HttpClientError<T::Error>> {
    let raw = if request.requires_auth() && request.bearer_token().is_none() {
      let mut authorized = request.clone();
      authorized.authorize_with(self)?;
      build_raw_request(&self.endpoints, &authorized)?
    } else {
      build_raw_request(&self.endpoints, request)?
    };
    self
      .transport
      .send(raw)
      .await
      .map_err(HttpClientError::Transport)
  }

  /// Encodes, authorizes (when required), transmits asynchronously, and decodes a typed
  /// [`HttpOperation`] using [`DefaultJsonCodec`], returning the full HTTP [`Response`] carrying
  /// [`Op::Response`](HttpOperation::Response).
  ///
  /// Call `.into_body()` on the returned [`Response`] to unwrap the decoded payload.
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  #[inline]
  pub async fn execute<Op: HttpOperation>(
    &self,
    operation: &Op,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    self
      .execute_with_codec(operation, &DefaultJsonCodec::default())
      .await
  }

  /// Encodes, authorizes (when required), transmits asynchronously, and decodes a typed
  /// [`HttpOperation`] using a custom [`JsonCodec`], returning the full HTTP [`Response`] carrying
  /// [`Op::Response`](HttpOperation::Response).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  #[inline]
  pub async fn execute_with_codec<Op: HttpOperation, C: JsonCodec>(
    &self,
    operation: &Op,
    codec: &C,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    self
      .execute_authorized_with_codec(operation, self, codec)
      .await
  }

  /// Encodes, authorizes against an external [`AccessTokenSource`], transmits asynchronously, and
  /// decodes a typed [`HttpOperation`] using [`DefaultJsonCodec`], returning the full HTTP
  /// [`Response`] carrying [`Op::Response`](HttpOperation::Response).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  #[inline]
  pub async fn execute_authorized<Op: HttpOperation, S: AccessTokenSource>(
    &self,
    operation: &Op,
    token_source: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    self
      .execute_authorized_with_codec(operation, token_source, &DefaultJsonCodec::default())
      .await
  }

  /// Encodes, authorizes against an external [`AccessTokenSource`], transmits asynchronously, and
  /// decodes a typed [`HttpOperation`] using a custom [`JsonCodec`], returning the full HTTP
  /// [`Response`] carrying [`Op::Response`](HttpOperation::Response).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn execute_authorized_with_codec<
    Op: HttpOperation,
    S: AccessTokenSource,
    C: JsonCodec,
  >(
    &self,
    operation: &Op,
    token_source: &S,
    codec: &C,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let mut encoded = operation.encode(codec)?;
    encoded.authorize_with(token_source)?;
    let response = self.send_encoded(&encoded).await?;
    Ok(response.decode_with(|raw| operation.decode(codec, raw.status_code(), raw.body()))?)
  }

  /// Exchanges a signed wallet login challenge asynchronously via `POST /v1/auth/login/wallet`,
  /// installs the resulting [`AuthSession`] into this client's [`JwtSessionTracker`], and returns
  /// the full HTTP [`Response`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn login_wallet(
    &mut self,
    request: WalletLoginRequest,
  ) -> Result<Response<AuthSession>, HttpClientError<T::Error>> {
    let response = self.execute(&LoginWallet::new(request)).await?;
    self.set_session(response.body().clone());
    Ok(response)
  }

  /// Rotates the active single-use refresh token asynchronously via `POST /v1/auth/refresh`,
  /// moving the previous access token into the 30-second rotation grace window and returning the
  /// full HTTP [`Response`].
  ///
  /// Automatically invalidates the tracked session if Phoenix returns a terminal refresh error
  /// (`invalid_refresh_token`, `refresh_expired`, or `session_missing`).
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn refresh_session(
    &mut self,
  ) -> Result<Response<AuthSession>, HttpClientError<T::Error>> {
    let request = self.session.refresh_request()?;
    match self.execute(&RefreshAuthSession::new(request)).await {
      Ok(next) => {
        self.set_session(next.body().clone());
        Ok(next)
      }
      Err(err) => {
        if let HttpClientError::Decode(ref failed) = err
          && failed.error().is_terminal_auth_refresh_error()
        {
          self.session.invalidate();
        }
        Err(err)
      }
    }
  }

  /// Revokes the active refresh token asynchronously via `POST /v1/auth/logout`, clears stored
  /// session state, and returns the full HTTP [`Response`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn logout_session(&mut self) -> Result<Response<()>, HttpClientError<T::Error>> {
    let request = self.session.refresh_request()?;
    let response = self.execute(&LogoutAuthSession::new(request)).await?;
    self.session.invalidate();
    self.bearer_token = None;
    Ok(response.map(|_| ()))
  }
}

/// Blocking Phoenix Eternal HTTP client backed by [`tidecurl_transport::UreqTransport`].
#[cfg(feature = "ureq")]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "ureq"))))]
pub type UreqHttpClient = SyncHttpClient<UreqTransport>;

#[cfg(feature = "ureq")]
impl UreqHttpClient {
  /// Creates a blocking `ureq` client targeting Phoenix Mainnet with default transport settings.
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_network(Network::Mainnet)
  }

  /// Creates a blocking `ureq` client targeting Phoenix Beta with default transport settings.
  #[inline]
  pub fn beta() -> Self {
    Self::for_network(Network::Beta)
  }

  /// Creates a blocking `ureq` client targeting `network` with default transport settings.
  #[inline]
  pub fn for_network(network: Network) -> Self {
    Self::official(network, UreqTransport::new())
  }

  /// Validates both `endpoints` and `http` options and constructs a configured `ureq` client.
  pub fn from_options(
    endpoints: &EndpointOptions,
    http: &HttpClientOptions,
  ) -> Result<Self, HttpClientError<core::convert::Infallible>> {
    let endpoints = endpoints.resolve()?;
    let transport = UreqTransport::from_options(http)?;
    Ok(Self::new(endpoints, transport))
  }
}

/// Asynchronous Phoenix Eternal HTTP client backed by [`tidecurl_transport::ReqwestTransport`].
#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "reqwest"))))]
pub type ReqwestHttpClient = AsyncHttpClient<ReqwestTransport>;

#[cfg(feature = "reqwest")]
impl ReqwestHttpClient {
  /// Creates an async `reqwest` client targeting Phoenix Mainnet with default transport settings.
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_network(Network::Mainnet)
  }

  /// Creates an async `reqwest` client targeting Phoenix Beta with default transport settings.
  #[inline]
  pub fn beta() -> Self {
    Self::for_network(Network::Beta)
  }

  /// Creates an async `reqwest` client targeting `network` with default transport settings.
  #[inline]
  pub fn for_network(network: Network) -> Self {
    Self::official(network, ReqwestTransport::new())
  }

  /// Validates both `endpoints` and `http` options and constructs a configured `reqwest` client.
  pub fn from_options(
    endpoints: &EndpointOptions,
    http: &HttpClientOptions,
  ) -> Result<Self, HttpClientError<core::convert::Infallible>> {
    let endpoints = endpoints.resolve()?;
    let transport = ReqwestTransport::from_options(http)?;
    Ok(Self::new(endpoints, transport))
  }
}
