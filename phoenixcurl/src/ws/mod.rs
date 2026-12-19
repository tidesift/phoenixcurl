//! Synchronous and asynchronous WebSocket clients for Phoenix Eternal's `/v1/ws` stream API
//! built on [`tidecurl_transport`] and [`phoenixcurl_proto::ws`].

use core::{fmt, time::Duration};
use std::{collections::VecDeque, time::Instant};

use phoenixcurl_proto::{
  AUTHORIZATION_HEADER, BearerToken, DefaultJsonCodec, EndpointConfigError, EndpointOptions,
  Endpoints, JsonCodec, Network, WsProtocolError,
  ws::{WsEvent, WsOutbound, WsSession, WsSessionConfig},
};
use phoenixcurl_types::ws::WsSubscription;
use tidecurl_transport::{
  AsyncWsConnector, AsyncWsTransport, ResolvedWsConnectOptions, SyncWsConnector, SyncWsTransport,
  WsConnectOptions, WsFrame, WsOptionsError,
};
#[cfg(feature = "tokio-tungstenite")]
use tidecurl_transport::{TokioTungsteniteConnector, TokioTungsteniteTransport};
#[cfg(feature = "tungstenite")]
use tidecurl_transport::{TungsteniteConnector, TungsteniteTransport};
use vitrina::View;

/// Error returned by [`SyncWsClient`] and [`AsyncWsClient`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum WsClientError<E> {
  /// Phoenix endpoint configuration validation failed.
  #[error("invalid Phoenix endpoint configuration: {0}")]
  EndpointConfig(#[from] EndpointConfigError),

  /// WebSocket connection option validation failed.
  #[error("invalid WebSocket connection options: {0}")]
  Options(#[from] WsOptionsError),

  /// Phoenix Eternal WebSocket protocol encoding or decoding failed.
  #[error("Phoenix WebSocket protocol error: {0}")]
  Protocol(#[from] WsProtocolError),

  /// The backing WebSocket transport failed.
  #[error("WebSocket transport failed: {0}")]
  Transport(#[source] E),

  /// Keepalive pong timeout elapsed; the caller should close and reconnect.
  #[error("WebSocket keepalive pong timeout; reconnect required")]
  HeartbeatTimeout,

  /// The WebSocket stream closed cleanly or reached EOF.
  #[error("WebSocket connection closed")]
  Closed,
}

/// Configuration bundle for connecting a [`SyncWsClient`] or [`AsyncWsClient`] to Phoenix
/// Eternal's `/v1/ws` stream API.
///
/// Redacts endpoint override URLs and any configured [`BearerToken`] in `Debug` output so API keys
/// embedded in query strings and JWT credentials are never printed to diagnostic logs.
#[derive(Clone, PartialEq, Eq)]
pub struct WsClientOptions {
  endpoints: EndpointOptions,
  connect: WsConnectOptions,
  session: WsSessionConfig,
  bearer_token: Option<BearerToken>,
}

impl fmt::Debug for WsClientOptions {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("WsClientOptions")
      .field("network", &self.endpoints.network())
      .field(
        "rest_base_url",
        &self.endpoints.rest_base_url().map(|_| "[REDACTED]"),
      )
      .field("ws_url", &self.endpoints.ws_url().map(|_| "[REDACTED]"))
      .field(
        "solana_rpc_url",
        &self.endpoints.solana_rpc_url().map(|_| "[REDACTED]"),
      )
      .field(
        "solana_ws_url",
        &self.endpoints.solana_ws_url().map(|_| "[REDACTED]"),
      )
      .field("connect", &self.connect)
      .field("session", &self.session)
      .field("bearer_token", &self.bearer_token)
      .finish()
  }
}

impl Default for WsClientOptions {
  #[inline]
  fn default() -> Self {
    Self::mainnet()
  }
}

impl WsClientOptions {
  /// Creates WebSocket client options targeting Phoenix Mainnet.
  #[inline]
  pub fn mainnet() -> Self {
    Self::official(Network::Mainnet)
  }

  /// Creates WebSocket client options targeting Phoenix Beta.
  #[inline]
  pub fn beta() -> Self {
    Self::official(Network::Beta)
  }

  /// Creates WebSocket client options targeting `network`.
  #[inline]
  pub fn official(network: Network) -> Self {
    Self {
      endpoints: EndpointOptions::official(network),
      connect: WsConnectOptions::new(network.ws_url()),
      session: WsSessionConfig::default(),
      bearer_token: None,
    }
  }

  /// Replaces the Phoenix endpoint override options.
  #[must_use]
  #[inline]
  pub fn with_endpoints(mut self, endpoints: EndpointOptions) -> Self {
    self.endpoints = endpoints;
    self
  }

  /// Replaces the underlying [`WsConnectOptions`] (timeouts, extra handshake headers, reconnect
  /// policy).
  ///
  /// The target URL on `connect` is overwritten during [`resolve`](Self::resolve) with the
  /// resolved Phoenix `/v1/ws` URL, and any configured [`BearerToken`] is attached as a sensitive
  /// `Authorization` handshake header.
  #[must_use]
  #[inline]
  pub fn with_connect_options(mut self, connect: WsConnectOptions) -> Self {
    self.connect = connect;
    self
  }

  /// Replaces the Sans-I/O [`WsSessionConfig`].
  #[must_use]
  #[inline]
  pub const fn with_session_config(mut self, session: WsSessionConfig) -> Self {
    self.session = session;
    self
  }

  /// Attaches a sensitive `Authorization: Bearer <token>` handshake header.
  #[must_use]
  #[inline]
  pub fn with_bearer_token(mut self, token: BearerToken) -> Self {
    self.bearer_token = Some(token);
    self
  }

  /// Attaches an optional sensitive `Authorization: Bearer <token>` handshake header.
  #[must_use]
  #[inline]
  pub fn with_opt_bearer_token(mut self, token: Option<BearerToken>) -> Self {
    self.bearer_token = token;
    self
  }

  /// Returns the endpoint override options.
  #[inline]
  pub const fn endpoints(&self) -> &EndpointOptions {
    &self.endpoints
  }

  /// Returns the base transport connection options.
  #[inline]
  pub const fn connect_options(&self) -> &WsConnectOptions {
    &self.connect
  }

  /// Returns the Sans-I/O session configuration.
  #[inline]
  pub const fn session_config(&self) -> WsSessionConfig {
    self.session
  }

  /// Returns the configured [`BearerToken`], if any.
  #[inline]
  pub const fn bearer_token(&self) -> Option<&BearerToken> {
    self.bearer_token.as_ref()
  }

  /// Validates endpoints and transport connection options into resolved descriptors.
  pub fn resolve(
    &self,
  ) -> Result<
    (Endpoints, ResolvedWsConnectOptions, WsSessionConfig),
    WsClientError<core::convert::Infallible>,
  > {
    resolve_connect_parts(self)
  }
}

fn resolve_connect_parts<E>(
  options: &WsClientOptions,
) -> Result<(Endpoints, ResolvedWsConnectOptions, WsSessionConfig), WsClientError<E>> {
  let endpoints = options.endpoints.resolve()?;
  let mut connect = options.connect.clone().with_url(endpoints.ws_url());
  if let Some(ref token) = options.bearer_token {
    connect = connect
      .try_with_sensitive_header(AUTHORIZATION_HEADER, &token.authorization_header_value())?;
  }
  let resolved = connect.resolve()?;
  Ok((endpoints, resolved, options.session))
}

fn elapsed_ms(started_at: Instant) -> u64 {
  u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Mirrors `WsSession`'s internal `HeartbeatTracker` deadlines so clients can bound transport read
/// timeouts without polling busy-loops.
#[derive(Debug, Copy, Clone)]
struct HeartbeatClock {
  last_activity_ms: u64,
  awaiting_pong_since_ms: Option<u64>,
}

impl HeartbeatClock {
  const fn new() -> Self {
    Self {
      last_activity_ms: 0,
      awaiting_pong_since_ms: None,
    }
  }

  const fn record_activity(&mut self, now_ms: u64) {
    self.last_activity_ms = now_ms;
    self.awaiting_pong_since_ms = None;
  }

  const fn on_tick(&mut self, now_ms: u64, cfg: WsSessionConfig) {
    if let Some(sent_at) = self.awaiting_pong_since_ms {
      if now_ms.saturating_sub(sent_at) >= cfg.pong_timeout_ms() {
        self.awaiting_pong_since_ms = None;
      }
    } else if cfg.ping_interval_ms() > 0
      && now_ms.saturating_sub(self.last_activity_ms) >= cfg.ping_interval_ms()
    {
      self.awaiting_pong_since_ms = Some(now_ms);
    }
  }

  const fn next_delay(&self, now_ms: u64, cfg: WsSessionConfig) -> Option<Duration> {
    let deadline_ms = if let Some(sent_at) = self.awaiting_pong_since_ms {
      sent_at.saturating_add(cfg.pong_timeout_ms())
    } else if cfg.ping_interval_ms() > 0 {
      self.last_activity_ms.saturating_add(cfg.ping_interval_ms())
    } else {
      return None;
    };
    Some(Duration::from_millis(deadline_ms.saturating_sub(now_ms)))
  }
}

/// Synchronous Phoenix Eternal WebSocket client driving [`WsSession`] over any
/// [`SyncWsTransport`].
#[derive(Debug)]
pub struct SyncWsClient<T> {
  endpoints: Endpoints,
  session: WsSession,
  transport: T,
  events: VecDeque<WsEvent>,
  started_at: Instant,
  heartbeat: HeartbeatClock,
}

impl<T> SyncWsClient<T> {
  /// Returns the resolved Phoenix [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session(&self) -> &WsSession {
    &self.session
  }

  /// Returns a mutable reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session_mut(&mut self) -> &mut WsSession {
    &mut self.session
  }

  /// Returns a shared reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing WebSocket transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }

  /// Returns the duration until the next keepalive ping or pong-timeout deadline, if any.
  #[inline]
  pub fn next_timeout_delay(&self) -> Option<Duration> {
    if !self.session.is_connected() {
      return None;
    }
    self
      .heartbeat
      .next_delay(elapsed_ms(self.started_at), self.session.config())
  }

  fn tick_heartbeat(&mut self, now_ms: u64) {
    if !self.session.is_connected() {
      return;
    }
    self.heartbeat.on_tick(now_ms, self.session.config());
    self.session.tick(now_ms);
  }
}

impl<T: SyncWsTransport> SyncWsClient<T> {
  /// Establishes a synchronous Phoenix Eternal WebSocket connection using `connector` and
  /// `options`.
  pub fn connect<C>(
    connector: &C,
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<T::Error>>
  where
    C: SyncWsConnector<Transport = T>,
  {
    let (endpoints, resolved, session_cfg) = resolve_connect_parts(options)?;
    let transport = connector
      .connect(&resolved)
      .map_err(WsClientError::Transport)?;
    let started_at = Instant::now();
    let mut session = WsSession::new(session_cfg);
    let connected = session.on_connected(&DefaultJsonCodec::default(), 0)?;
    let mut events = VecDeque::with_capacity(4);
    events.push_back(connected);
    let mut client = Self {
      endpoints,
      session,
      transport,
      events,
      started_at,
      heartbeat: HeartbeatClock::new(),
    };
    client.flush_outbound()?;
    Ok(client)
  }

  /// Flushes all ready outbound frames from [`WsSession`] through the transport.
  ///
  /// Returns [`WsClientError::HeartbeatTimeout`] if [`WsSession`] signals
  /// [`WsOutbound::Reconnect`].
  pub fn flush_outbound(&mut self) -> Result<usize, WsClientError<T::Error>> {
    let mut sent = 0;
    while let Some(action) = self.session.pop_outbound() {
      match action {
        WsOutbound::SendText(text) => {
          self
            .transport
            .send_frame(WsFrame::Text(text))
            .map_err(WsClientError::Transport)?;
          sent += 1;
        }
        WsOutbound::SendPong(payload) => {
          self
            .transport
            .send_frame(WsFrame::Pong(payload))
            .map_err(WsClientError::Transport)?;
          sent += 1;
        }
        WsOutbound::SendPing(payload) => {
          self
            .transport
            .send_frame(WsFrame::Ping(payload))
            .map_err(WsClientError::Transport)?;
          sent += 1;
        }
        WsOutbound::Reconnect => {
          let _ = self.session.on_disconnected();
          return Err(WsClientError::HeartbeatTimeout);
        }
        _ => {}
      }
    }
    Ok(sent)
  }

  /// Advances keepalive timers to the current monotonic clock, flushing any scheduled RFC 6455
  /// `PING` frame and returning the number of frames sent (or [`WsClientError::HeartbeatTimeout`]
  /// if a pong timed out).
  pub fn tick_timeout(&mut self) -> Result<usize, WsClientError<T::Error>> {
    self.tick_heartbeat(elapsed_ms(self.started_at));
    self.flush_outbound()
  }

  /// Registers a channel subscription using [`DefaultJsonCodec`] and flushes its outbound
  /// `subscribe` frame.
  #[inline]
  pub fn subscribe(
    &mut self,
    subscription: WsSubscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    self.subscribe_with_codec(subscription, &DefaultJsonCodec::default())
  }

  /// Registers a channel subscription using a custom [`JsonCodec`] and flushes its outbound
  /// `subscribe` frame.
  pub fn subscribe_with_codec<C: JsonCodec>(
    &mut self,
    subscription: WsSubscription,
    codec: &C,
  ) -> Result<bool, WsClientError<T::Error>> {
    let added = self.session.subscribe(codec, subscription)?;
    self.flush_outbound()?;
    Ok(added)
  }

  /// Removes a tracked subscription using [`DefaultJsonCodec`] and flushes its outbound
  /// `unsubscribe` frame.
  #[inline]
  pub fn unsubscribe(
    &mut self,
    subscription: &WsSubscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    self.unsubscribe_with_codec(subscription, &DefaultJsonCodec::default())
  }

  /// Removes a tracked subscription using a custom [`JsonCodec`] and flushes its outbound
  /// `unsubscribe` frame.
  pub fn unsubscribe_with_codec<C: JsonCodec>(
    &mut self,
    subscription: &WsSubscription,
    codec: &C,
  ) -> Result<bool, WsClientError<T::Error>> {
    let removed = self.session.unsubscribe(codec, subscription)?;
    self.flush_outbound()?;
    Ok(removed)
  }

  /// Advances keepalive timers, flushes outbound frames, and waits up to `read_timeout` for the
  /// next [`WsEvent`].
  ///
  /// Returns `Ok(None)` when `read_timeout` (or a non-event heartbeat tick) elapses without an
  /// event ready. Automatically answers RFC 6455 `PING` frames and flushes `exchange` sequence-gap
  /// resubscribe frames when enabled in [`WsSessionConfig`].
  #[inline]
  pub fn next_event(
    &mut self,
    read_timeout: Option<Duration>,
  ) -> Result<Option<WsEvent>, WsClientError<T::Error>> {
    self.next_event_with_codec(read_timeout, &DefaultJsonCodec::default())
  }

  /// Same as [`next_event`](Self::next_event) using a custom [`JsonCodec`].
  pub fn next_event_with_codec<C: JsonCodec>(
    &mut self,
    read_timeout: Option<Duration>,
    codec: &C,
  ) -> Result<Option<WsEvent>, WsClientError<T::Error>> {
    loop {
      if let Some(ev) = self.events.pop_front() {
        return Ok(Some(ev));
      }
      self.tick_heartbeat(elapsed_ms(self.started_at));
      self.flush_outbound()?;

      let effective_timeout = match (read_timeout, self.next_timeout_delay()) {
        (Some(user), Some(session)) => Some(user.min(session)),
        (Some(user), None) => Some(user),
        (None, Some(session)) => Some(session),
        (None, None) => None,
      };

      match self
        .transport
        .read_frame(effective_timeout)
        .map_err(WsClientError::Transport)?
      {
        Some(WsFrame::Text(text)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          let produced = self.session.on_text_frame(codec, text.as_bytes(), now)?;
          self.events.extend(produced);
          self.flush_outbound()?;
        }
        Some(WsFrame::Binary(bytes)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          let produced = self.session.on_text_frame(codec, &bytes, now)?;
          self.events.extend(produced);
          self.flush_outbound()?;
        }
        Some(WsFrame::Ping(payload)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          self.session.on_ping(payload, now);
          self.flush_outbound()?;
        }
        Some(WsFrame::Pong(_)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          self.session.on_pong(now);
        }
        Some(WsFrame::Close) => {
          let _ = self.session.on_disconnected();
          return Err(WsClientError::Closed);
        }
        None => {
          self.tick_heartbeat(elapsed_ms(self.started_at));
          self.flush_outbound()?;
          return Ok(None);
        }
      }
    }
  }

  /// Marks the session disconnected and initiates a clean WebSocket close handshake.
  pub fn close(&mut self) -> Result<(), WsClientError<T::Error>> {
    let _ = self.session.on_disconnected();
    self.transport.close().map_err(WsClientError::Transport)
  }
}

/// Asynchronous Phoenix Eternal WebSocket client driving [`WsSession`] over any
/// [`AsyncWsTransport`].
#[derive(Debug)]
pub struct AsyncWsClient<T> {
  endpoints: Endpoints,
  session: WsSession,
  transport: T,
  events: VecDeque<WsEvent>,
  started_at: Instant,
  heartbeat: HeartbeatClock,
}

impl<T> AsyncWsClient<T> {
  /// Returns the resolved Phoenix [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns a shared reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session(&self) -> &WsSession {
    &self.session
  }

  /// Returns a mutable reference to the underlying Sans-I/O [`WsSession`].
  #[inline]
  pub const fn session_mut(&mut self) -> &mut WsSession {
    &mut self.session
  }

  /// Returns a shared reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing WebSocket transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing WebSocket transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }

  /// Returns the duration until the next keepalive ping or pong-timeout deadline, if any.
  #[inline]
  pub fn next_timeout_delay(&self) -> Option<Duration> {
    if !self.session.is_connected() {
      return None;
    }
    self
      .heartbeat
      .next_delay(elapsed_ms(self.started_at), self.session.config())
  }

  fn tick_heartbeat(&mut self, now_ms: u64) {
    if !self.session.is_connected() {
      return;
    }
    self.heartbeat.on_tick(now_ms, self.session.config());
    self.session.tick(now_ms);
  }
}

impl<T: AsyncWsTransport> AsyncWsClient<T> {
  /// Establishes an asynchronous Phoenix Eternal WebSocket connection using `connector` and
  /// `options`.
  pub async fn connect<C>(
    connector: &C,
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<T::Error>>
  where
    C: AsyncWsConnector<Transport = T>,
  {
    let (endpoints, resolved, session_cfg) = resolve_connect_parts(options)?;
    let transport = connector
      .connect(&resolved)
      .await
      .map_err(WsClientError::Transport)?;
    let started_at = Instant::now();
    let mut session = WsSession::new(session_cfg);
    let connected = session.on_connected(&DefaultJsonCodec::default(), 0)?;
    let mut events = VecDeque::with_capacity(4);
    events.push_back(connected);
    let mut client = Self {
      endpoints,
      session,
      transport,
      events,
      started_at,
      heartbeat: HeartbeatClock::new(),
    };
    client.flush_outbound().await?;
    Ok(client)
  }

  /// Flushes all ready outbound frames from [`WsSession`] through the transport asynchronously.
  ///
  /// Returns [`WsClientError::HeartbeatTimeout`] if [`WsSession`] signals
  /// [`WsOutbound::Reconnect`].
  pub async fn flush_outbound(&mut self) -> Result<usize, WsClientError<T::Error>> {
    let mut sent = 0;
    while let Some(action) = self.session.pop_outbound() {
      match action {
        WsOutbound::SendText(text) => {
          self
            .transport
            .send_frame(WsFrame::Text(text))
            .await
            .map_err(WsClientError::Transport)?;
          sent += 1;
        }
        WsOutbound::SendPong(payload) => {
          self
            .transport
            .send_frame(WsFrame::Pong(payload))
            .await
            .map_err(WsClientError::Transport)?;
          sent += 1;
        }
        WsOutbound::SendPing(payload) => {
          self
            .transport
            .send_frame(WsFrame::Ping(payload))
            .await
            .map_err(WsClientError::Transport)?;
          sent += 1;
        }
        WsOutbound::Reconnect => {
          let _ = self.session.on_disconnected();
          return Err(WsClientError::HeartbeatTimeout);
        }
        _ => {}
      }
    }
    Ok(sent)
  }

  /// Advances keepalive timers to the current monotonic clock, flushing any scheduled RFC 6455
  /// `PING` frame and returning the number of frames sent (or [`WsClientError::HeartbeatTimeout`]
  /// if a pong timed out).
  pub async fn tick_timeout(&mut self) -> Result<usize, WsClientError<T::Error>> {
    self.tick_heartbeat(elapsed_ms(self.started_at));
    self.flush_outbound().await
  }

  /// Registers a channel subscription using [`DefaultJsonCodec`] and flushes its outbound
  /// `subscribe` frame asynchronously.
  #[inline]
  pub async fn subscribe(
    &mut self,
    subscription: WsSubscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    self
      .subscribe_with_codec(subscription, &DefaultJsonCodec::default())
      .await
  }

  /// Registers a channel subscription using a custom [`JsonCodec`] and flushes its outbound
  /// `subscribe` frame asynchronously.
  pub async fn subscribe_with_codec<C: JsonCodec>(
    &mut self,
    subscription: WsSubscription,
    codec: &C,
  ) -> Result<bool, WsClientError<T::Error>> {
    let added = self.session.subscribe(codec, subscription)?;
    self.flush_outbound().await?;
    Ok(added)
  }

  /// Removes a tracked subscription using [`DefaultJsonCodec`] and flushes its outbound
  /// `unsubscribe` frame asynchronously.
  #[inline]
  pub async fn unsubscribe(
    &mut self,
    subscription: &WsSubscription,
  ) -> Result<bool, WsClientError<T::Error>> {
    self
      .unsubscribe_with_codec(subscription, &DefaultJsonCodec::default())
      .await
  }

  /// Removes a tracked subscription using a custom [`JsonCodec`] and flushes its outbound
  /// `unsubscribe` frame asynchronously.
  pub async fn unsubscribe_with_codec<C: JsonCodec>(
    &mut self,
    subscription: &WsSubscription,
    codec: &C,
  ) -> Result<bool, WsClientError<T::Error>> {
    let removed = self.session.unsubscribe(codec, subscription)?;
    self.flush_outbound().await?;
    Ok(removed)
  }

  /// Awaits the next [`WsEvent`], automatically answering RFC 6455 `PING` frames and flushing
  /// `exchange` sequence-gap resubscribe frames when enabled in [`WsSessionConfig`].
  #[inline]
  pub async fn next_event(&mut self) -> Result<WsEvent, WsClientError<T::Error>> {
    self
      .next_event_with_codec(&DefaultJsonCodec::default())
      .await
  }

  /// Same as [`next_event`](Self::next_event) using a custom [`JsonCodec`].
  pub async fn next_event_with_codec<C: JsonCodec>(
    &mut self,
    codec: &C,
  ) -> Result<WsEvent, WsClientError<T::Error>> {
    loop {
      if let Some(ev) = self.events.pop_front() {
        return Ok(ev);
      }
      let _ = self.tick_timeout().await?;
      match self
        .transport
        .read_frame()
        .await
        .map_err(WsClientError::Transport)?
      {
        Some(WsFrame::Text(text)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          let produced = self.session.on_text_frame(codec, text.as_bytes(), now)?;
          self.events.extend(produced);
          self.flush_outbound().await?;
        }
        Some(WsFrame::Binary(bytes)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          let produced = self.session.on_text_frame(codec, &bytes, now)?;
          self.events.extend(produced);
          self.flush_outbound().await?;
        }
        Some(WsFrame::Ping(payload)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          self.session.on_ping(payload, now);
          self.flush_outbound().await?;
        }
        Some(WsFrame::Pong(_)) => {
          let now = elapsed_ms(self.started_at);
          self.heartbeat.record_activity(now);
          self.session.on_pong(now);
        }
        Some(WsFrame::Close) | None => {
          let _ = self.session.on_disconnected();
          return Err(WsClientError::Closed);
        }
      }
    }
  }

  /// Marks the session disconnected and initiates a clean WebSocket close handshake asynchronously.
  pub async fn close(&mut self) -> Result<(), WsClientError<T::Error>> {
    let _ = self.session.on_disconnected();
    self
      .transport
      .close()
      .await
      .map_err(WsClientError::Transport)
  }
}

/// Blocking Phoenix Eternal WebSocket client backed by
/// [`tidecurl_transport::TungsteniteTransport`].
#[cfg(feature = "tungstenite")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "tungstenite", feature = "serde")))
)]
pub type TungsteniteWsClient = SyncWsClient<TungsteniteTransport>;

#[cfg(feature = "tungstenite")]
impl TungsteniteWsClient {
  /// Connects to Phoenix Eternal `/v1/ws` synchronously using `tungstenite` and the shared default
  /// `rustls` configuration.
  pub fn connect_default(
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<<TungsteniteTransport as SyncWsTransport>::Error>> {
    let connector = TungsteniteConnector::new();
    Self::connect(&connector, options)
  }
}

/// Asynchronous Phoenix Eternal WebSocket client backed by
/// [`tidecurl_transport::TokioTungsteniteTransport`].
#[cfg(feature = "tokio-tungstenite")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "std", feature = "tokio-tungstenite", feature = "serde")))
)]
pub type TokioTungsteniteWsClient = AsyncWsClient<TokioTungsteniteTransport>;

#[cfg(feature = "tokio-tungstenite")]
impl TokioTungsteniteWsClient {
  /// Connects to Phoenix Eternal `/v1/ws` asynchronously using `tokio-tungstenite` and the shared
  /// default `rustls` configuration.
  pub async fn connect_default(
    options: &WsClientOptions,
  ) -> Result<Self, WsClientError<<TokioTungsteniteTransport as AsyncWsTransport>::Error>> {
    let connector = TokioTungsteniteConnector::new();
    Self::connect(&connector, options).await
  }
}
