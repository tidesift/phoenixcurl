//! Transport-blind Phoenix Eternal WebSocket (`/v1/ws`) session state machine.
//!
//! Models live-verified `wss://perp-api.phoenix.trade/v1/ws` behavior without owning sockets or
//! timers:
//! - Tracks desired and confirmed subscriptions, automatically replaying subscriptions on
//!   reconnect (`on_connected`).
//! - Immediately answers RFC 6455 control `PING` frames via `WsOutbound::SendPong` (Phoenix
//!   sends a control ping immediately upon upgrade).
//! - Tracks contiguous `sequenceNumber` values on the `exchange` channel, emitting
//!   `WsEvent::ExchangeSequenceGap` and queuing a clean unsubscribe/resubscribe cycle whenever a
//!   delta gap is detected.

use std::{boxed::Box, collections::VecDeque, string::String, vec::Vec};

#[cfg(feature = "serde")]
use phoenixcurl_types::WsSubscriptionStatusKind;
#[cfg(feature = "serde")]
use phoenixcurl_types::ws::{WsClientMessage, WsExchangeMessage};
use phoenixcurl_types::{
  ClientId, SlotU64,
  ws::{WsErrorMessage, WsServerMessage, WsSubscription, WsSubscriptionStatusMessage},
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{EncodeError, WsProtocolError},
  http::codec::JsonCodec,
};

/// Default client WebSocket ping cadence in milliseconds (`20_000` ms).
pub const DEFAULT_WS_PING_INTERVAL_MS: u64 = 20_000;

/// Default maximum time to wait for inbound activity after sending a ping before requesting
/// reconnect (`10_000` ms).
pub const DEFAULT_WS_PONG_TIMEOUT_MS: u64 = 10_000;

/// Configuration for [`WsSession`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct WsSessionConfig {
  /// Interval in milliseconds between client-initiated protocol pings when idle.
  #[view(new(init(value = DEFAULT_WS_PING_INTERVAL_MS)))]
  ping_interval_ms: u64,
  /// Maximum milliseconds to wait for peer activity after a client ping before signaling
  /// reconnect.
  #[view(new(init(value = DEFAULT_WS_PONG_TIMEOUT_MS)))]
  pong_timeout_ms: u64,
  /// Whether to automatically queue an unsubscribe/resubscribe cycle for `exchange` when a
  /// sequence gap is detected (`true` by default).
  #[view(new(init(value = true)))]
  auto_resubscribe_on_exchange_gap: bool,
}

impl Default for WsSessionConfig {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

/// Sequence gap detected on the Phoenix Eternal `exchange` WebSocket channel.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct ExchangeSequenceGap {
  /// Next contiguous sequence number expected (`last_sequence + 1`).
  expected: u64,
  /// Sequence number received in the out-of-sequence delta.
  received: u64,
  /// Solana slot reported by the out-of-sequence delta.
  slot: SlotU64,
}

/// Outbound transport action emitted by [`WsSession`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum WsOutbound {
  /// Send a UTF-8 JSON text frame over the WebSocket connection.
  SendText(String),
  /// Send an RFC 6455 control `PONG` frame echoing the server's ping payload.
  SendPong(Vec<u8>),
  /// Send an RFC 6455 control `PING` frame for liveness probing.
  SendPing(Vec<u8>),
  /// Close and reconnect the underlying WebSocket transport (for example, after pong timeout).
  Reconnect,
}

/// Inbound protocol event produced by [`WsSession`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum WsEvent {
  /// Underlying transport connected and any pending subscriptions were queued.
  Connected,
  /// Underlying transport disconnected; active confirmations and sequence baselines were cleared.
  Disconnected,
  /// Server confirmed a subscribe or unsubscribe request (`channel: "subscriptionStatus"`).
  SubscriptionStatus(Box<WsSubscriptionStatusMessage>),
  /// Server sent an error control frame (`channel: "error"`).
  ServerError(Box<WsErrorMessage>),
  /// A sequence number gap occurred on the `exchange` channel; resynchronization is required.
  ExchangeSequenceGap(ExchangeSequenceGap),
  /// Decoded Phoenix Eternal server data frame (`exchange`, `l2Book`, `allMids`, etc.).
  Message(Box<WsServerMessage>),
}

/// Transport-blind Sans-I/O state machine driving a Phoenix Eternal `/v1/ws` connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsSession {
  config: WsSessionConfig,
  connected: bool,
  client_id: Option<ClientId>,
  desired: Vec<WsSubscription>,
  confirmed: Vec<WsSubscription>,
  last_exchange_seq: Option<u64>,
  last_activity_ms: u64,
  awaiting_pong_since_ms: Option<u64>,
  outbound: VecDeque<WsOutbound>,
}

impl WsSession {
  /// Creates a new disconnected [`WsSession`] with `config`.
  #[inline]
  pub fn new(config: WsSessionConfig) -> Self {
    Self {
      config,
      connected: false,
      client_id: None,
      desired: Vec::new(),
      confirmed: Vec::new(),
      last_exchange_seq: None,
      last_activity_ms: 0,
      awaiting_pong_since_ms: None,
      outbound: VecDeque::new(),
    }
  }

  /// Returns the session configuration.
  #[inline]
  pub const fn config(&self) -> WsSessionConfig {
    self.config
  }

  /// Returns `true` if the session currently believes the transport is connected.
  #[inline]
  pub const fn is_connected(&self) -> bool {
    self.connected
  }

  /// Returns the server-assigned `clientId` observed on `subscriptionStatus` frames, if any.
  #[inline]
  pub fn client_id(&self) -> Option<&ClientId> {
    self.client_id.as_ref()
  }

  /// Returns the desired subscriptions maintained across reconnects.
  #[inline]
  pub fn desired_subscriptions(&self) -> &[WsSubscription] {
    &self.desired
  }

  /// Returns the subscriptions currently confirmed by the server on this connection.
  #[inline]
  pub fn confirmed_subscriptions(&self) -> &[WsSubscription] {
    &self.confirmed
  }

  /// Returns the last contiguous sequence number applied on the `exchange` channel, if any.
  #[inline]
  pub const fn last_exchange_sequence(&self) -> Option<u64> {
    self.last_exchange_seq
  }

  /// Drains all queued outbound actions in FIFO order.
  pub fn drain_outbound(&mut self) -> Vec<WsOutbound> {
    self.outbound.drain(..).collect()
  }

  /// Pops the next queued outbound action, if any.
  #[inline]
  pub fn pop_outbound(&mut self) -> Option<WsOutbound> {
    self.outbound.pop_front()
  }

  /// Marks the transport as connected at `now_ms`, clearing stale connection state and queuing
  /// `subscribe` frames for every desired subscription.
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  pub fn on_connected<C: JsonCodec>(
    &mut self,
    codec: &C,
    now_ms: u64,
  ) -> Result<WsEvent, WsProtocolError> {
    self.connected = true;
    self.client_id = None;
    self.confirmed.clear();
    self.last_exchange_seq = None;
    self.last_activity_ms = now_ms;
    self.awaiting_pong_since_ms = None;

    for sub in &self.desired {
      let msg = WsClientMessage::subscribe(sub.clone());
      let text = encode_client_message(codec, &msg)?;
      self.outbound.push_back(WsOutbound::SendText(text));
    }
    Ok(WsEvent::Connected)
  }

  /// Marks the transport as disconnected, resetting confirmation and sequence state while
  /// preserving desired subscriptions for automatic replay on the next `on_connected`.
  pub fn on_disconnected(&mut self) -> WsEvent {
    self.connected = false;
    self.client_id = None;
    self.confirmed.clear();
    self.last_exchange_seq = None;
    self.awaiting_pong_since_ms = None;
    self.outbound.clear();
    WsEvent::Disconnected
  }

  /// Registers `subscription` as desired (deduplicated) and queues a `subscribe` frame if
  /// currently connected.
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  pub fn subscribe<C: JsonCodec>(
    &mut self,
    codec: &C,
    subscription: WsSubscription,
  ) -> Result<bool, WsProtocolError> {
    if self.desired.iter().any(|s| s == &subscription) {
      return Ok(false);
    }
    self.desired.push(subscription.clone());
    if self.connected {
      let msg = WsClientMessage::subscribe(subscription);
      let text = encode_client_message(codec, &msg)?;
      self.outbound.push_back(WsOutbound::SendText(text));
    }
    Ok(true)
  }

  /// Removes `subscription` from desired subscriptions and queues an `unsubscribe` frame if
  /// currently connected.
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  pub fn unsubscribe<C: JsonCodec>(
    &mut self,
    codec: &C,
    subscription: &WsSubscription,
  ) -> Result<bool, WsProtocolError> {
    let Some(pos) = self.desired.iter().position(|s| s == subscription) else {
      return Ok(false);
    };
    let removed = self.desired.remove(pos);
    self.confirmed.retain(|s| s != &removed);
    if matches!(removed, WsSubscription::Exchange(_)) {
      self.last_exchange_seq = None;
    }
    if self.connected {
      let msg = WsClientMessage::unsubscribe(removed);
      let text = encode_client_message(codec, &msg)?;
      self.outbound.push_back(WsOutbound::SendText(text));
    }
    Ok(true)
  }

  /// Handles an inbound RFC 6455 protocol `PING` frame by queuing an immediate matching `PONG`.
  pub fn on_ping(&mut self, payload: Vec<u8>, now_ms: u64) {
    self.last_activity_ms = now_ms;
    self.awaiting_pong_since_ms = None;
    self.outbound.push_back(WsOutbound::SendPong(payload));
  }

  /// Handles an inbound RFC 6455 protocol `PONG` frame, clearing any pending liveness timeout.
  pub fn on_pong(&mut self, now_ms: u64) {
    self.last_activity_ms = now_ms;
    self.awaiting_pong_since_ms = None;
  }

  /// Advances idle ping and pong-timeout checks at caller-supplied timestamp `now_ms`.
  pub fn tick(&mut self, now_ms: u64) {
    if !self.connected {
      return;
    }
    if let Some(sent_at) = self.awaiting_pong_since_ms {
      if now_ms.saturating_sub(sent_at) >= self.config.pong_timeout_ms() {
        self.awaiting_pong_since_ms = None;
        self.outbound.push_back(WsOutbound::Reconnect);
      }
      return;
    }
    if self.config.ping_interval_ms() > 0
      && now_ms.saturating_sub(self.last_activity_ms) >= self.config.ping_interval_ms()
    {
      self.awaiting_pong_since_ms = Some(now_ms);
      self.outbound.push_back(WsOutbound::SendPing(Vec::new()));
    }
  }

  /// Decodes and processes a UTF-8 JSON text frame received from `wss://perp-api.phoenix.trade/v1/ws`.
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  pub fn on_text_frame<C: JsonCodec>(
    &mut self,
    codec: &C,
    payload: &[u8],
    now_ms: u64,
  ) -> Result<Vec<WsEvent>, WsProtocolError> {
    self.last_activity_ms = now_ms;
    self.awaiting_pong_since_ms = None;

    let msg: WsServerMessage = codec
      .decode_slice(payload)
      .map_err(WsProtocolError::Decode)?;
    let mut events = Vec::with_capacity(2);

    match msg {
      WsServerMessage::SubscriptionStatus(status) => {
        if let Some(cid) = status.client_id() {
          self.client_id = Some(cid.clone());
        }
        match status.status() {
          WsSubscriptionStatusKind::Subscribed => {
            if !self.confirmed.iter().any(|s| s == status.subscription()) {
              self.confirmed.push(status.subscription().clone());
            }
          }
          WsSubscriptionStatusKind::Unsubscribed => {
            self.confirmed.retain(|s| s != status.subscription());
            if matches!(status.subscription(), WsSubscription::Exchange(_)) {
              self.last_exchange_seq = None;
            }
          }
        }
        events.push(WsEvent::SubscriptionStatus(status));
      }
      WsServerMessage::Error(err) => {
        events.push(WsEvent::ServerError(err));
      }
      WsServerMessage::Exchange(exchange) => {
        if let Some(gap) = self.track_exchange_sequence(&exchange) {
          events.push(WsEvent::ExchangeSequenceGap(gap));
          if self.config.auto_resubscribe_on_exchange_gap() {
            self.queue_exchange_resubscribe(codec)?;
          }
        }
        events.push(WsEvent::Message(Box::new(WsServerMessage::Exchange(
          exchange,
        ))));
      }
      other => {
        events.push(WsEvent::Message(Box::new(other)));
      }
    }

    Ok(events)
  }

  #[cfg(feature = "serde")]
  fn track_exchange_sequence(&mut self, msg: &WsExchangeMessage) -> Option<ExchangeSequenceGap> {
    let seq = msg.sequence_number().get();
    match msg {
      WsExchangeMessage::EncodedSnapshot(_) | WsExchangeMessage::Snapshot(_) => {
        self.last_exchange_seq = Some(seq);
        None
      }
      WsExchangeMessage::Delta(delta) => {
        let Some(prev) = self.last_exchange_seq else {
          self.last_exchange_seq = Some(seq);
          return None;
        };
        let expected = prev.saturating_add(1);
        if seq == expected {
          self.last_exchange_seq = Some(seq);
          None
        } else {
          self.last_exchange_seq = None;
          Some(ExchangeSequenceGap::new(expected, seq, delta.slot()))
        }
      }
      _ => None,
    }
  }

  #[cfg(feature = "serde")]
  fn queue_exchange_resubscribe<C: JsonCodec>(&mut self, codec: &C) -> Result<(), WsProtocolError> {
    let Some(exchange_sub) = self
      .desired
      .iter()
      .find(|s| matches!(s, WsSubscription::Exchange(_)))
      .cloned()
    else {
      return Ok(());
    };
    let unsub = WsClientMessage::unsubscribe(exchange_sub.clone());
    let resub = WsClientMessage::subscribe(exchange_sub);
    self
      .outbound
      .push_back(WsOutbound::SendText(encode_client_message(codec, &unsub)?));
    self
      .outbound
      .push_back(WsOutbound::SendText(encode_client_message(codec, &resub)?));
    Ok(())
  }
}

impl Default for WsSession {
  #[inline]
  fn default() -> Self {
    Self::new(WsSessionConfig::default())
  }
}

#[cfg(feature = "serde")]
fn encode_client_message<C: JsonCodec>(
  codec: &C,
  msg: &WsClientMessage,
) -> Result<String, WsProtocolError> {
  let bytes = codec.encode_vec(msg).map_err(WsProtocolError::Encode)?;
  String::from_utf8(bytes).map_err(|_| {
    WsProtocolError::Encode(EncodeError::InvalidParameter(
      phoenixcurl_types::Utf8Bytes::from_static("encoded WebSocket frame was not valid UTF-8"),
    ))
  })
}
