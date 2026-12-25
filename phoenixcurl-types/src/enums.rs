//! Closed and open protocol enumerations for Phoenix Eternal REST, WebSocket, and Solana
//! program account/instruction surfaces.

use core::time::Duration;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::Utf8Bytes;
use crate::error::ParseEnumError;

/// Order book side (`"bid"` or `"ask"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Side {
  /// Buy / bid side (`"bid"`).
  #[view(str = "bid")]
  #[cfg_attr(feature = "serde", serde(rename = "bid"))]
  Bid,
  /// Sell / ask side (`"ask"`).
  #[view(str = "ask")]
  #[cfg_attr(feature = "serde", serde(rename = "ask"))]
  Ask,
}

impl Side {
  /// Returns the opposite book side (`Bid` <-> `Ask`).
  #[inline]
  pub const fn opposite(self) -> Self {
    match self {
      Self::Bid => Self::Ask,
      Self::Ask => Self::Bid,
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "bid" => Ok(Self::Bid),
      "ask" => Ok(Self::Ask),
      _ => Err(ParseEnumError::new("Side")),
    }
  }
}

closed_str_enum_impls!(Side, ParseEnumError);

/// Perpetual position direction (`"long"` or `"short"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PositionSide {
  /// Long perpetual position (`"long"`).
  #[view(str = "long")]
  #[cfg_attr(feature = "serde", serde(rename = "long"))]
  Long,
  /// Short perpetual position (`"short"`).
  #[view(str = "short")]
  #[cfg_attr(feature = "serde", serde(rename = "short"))]
  Short,
}

impl PositionSide {
  /// Returns the opposite position side (`Long` <-> `Short`).
  #[inline]
  pub const fn opposite(self) -> Self {
    match self {
      Self::Long => Self::Short,
      Self::Short => Self::Long,
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "long" => Ok(Self::Long),
      "short" => Ok(Self::Short),
      _ => Err(ParseEnumError::new("PositionSide")),
    }
  }
}

closed_str_enum_impls!(PositionSide, ParseEnumError);

/// On-chain self-trade prevention policy (`"abort"`, `"cancelProvide"`, or `"decrementTake"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SelfTradeBehavior {
  /// Abort the incoming transaction on self-cross (`"abort"`).
  #[view(str = "abort")]
  #[cfg_attr(feature = "serde", serde(rename = "abort"))]
  Abort,
  /// Cancel the resting maker order and continue filling (`"cancelProvide"`).
  #[view(str = "cancelProvide")]
  #[cfg_attr(feature = "serde", serde(rename = "cancelProvide"))]
  CancelProvide,
  /// Decrement both incoming and resting sizes by the overlapping amount (`"decrementTake"`).
  #[view(str = "decrementTake")]
  #[cfg_attr(feature = "serde", serde(rename = "decrementTake"))]
  DecrementTake,
}

impl SelfTradeBehavior {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "abort" => Ok(Self::Abort),
      "cancelProvide" => Ok(Self::CancelProvide),
      "decrementTake" => Ok(Self::DecrementTake),
      _ => Err(ParseEnumError::new("SelfTradeBehavior")),
    }
  }
}

closed_str_enum_impls!(SelfTradeBehavior, ParseEnumError);

/// Order time-in-force policy (`"gtc"`, `"ioc"`, `"fok"`, or `"postOnly"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TimeInForce {
  /// Good-til-cancelled (`"gtc"`).
  #[view(str = "gtc")]
  #[cfg_attr(feature = "serde", serde(rename = "gtc"))]
  Gtc,
  /// Immediate-or-cancel (`"ioc"`).
  #[view(str = "ioc")]
  #[cfg_attr(feature = "serde", serde(rename = "ioc"))]
  Ioc,
  /// Fill-or-kill (`"fok"`).
  #[view(str = "fok")]
  #[cfg_attr(feature = "serde", serde(rename = "fok"))]
  Fok,
  /// Post-only maker order (`"postOnly"`).
  #[view(str = "postOnly")]
  #[cfg_attr(feature = "serde", serde(rename = "postOnly"))]
  PostOnly,
}

impl TimeInForce {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "gtc" => Ok(Self::Gtc),
      "ioc" => Ok(Self::Ioc),
      "fok" => Ok(Self::Fok),
      "postOnly" => Ok(Self::PostOnly),
      _ => Err(ParseEnumError::new("TimeInForce")),
    }
  }
}

closed_str_enum_impls!(TimeInForce, ParseEnumError);

/// Subaccount margin mode (`"cross"` or `"isolated"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MarginMode {
  /// Cross-margin subaccount (`"cross"`).
  #[view(str = "cross")]
  #[cfg_attr(feature = "serde", serde(rename = "cross"))]
  Cross,
  /// Isolated-margin subaccount (`"isolated"`).
  #[view(str = "isolated")]
  #[cfg_attr(feature = "serde", serde(rename = "isolated"))]
  Isolated,
}

impl MarginMode {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "cross" => Ok(Self::Cross),
      "isolated" => Ok(Self::Isolated),
      _ => Err(ParseEnumError::new("MarginMode")),
    }
  }
}

closed_str_enum_impls!(MarginMode, ParseEnumError);

/// Conditional order trigger kind (`"takeProfit"` or `"stopLoss"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ConditionalOrderKind {
  /// Take-profit conditional order (`"takeProfit"`).
  #[view(str = "takeProfit")]
  #[cfg_attr(feature = "serde", serde(rename = "takeProfit"))]
  TakeProfit,
  /// Stop-loss conditional order (`"stopLoss"`).
  #[view(str = "stopLoss")]
  #[cfg_attr(feature = "serde", serde(rename = "stopLoss"))]
  StopLoss,
}

impl ConditionalOrderKind {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "takeProfit" => Ok(Self::TakeProfit),
      "stopLoss" => Ok(Self::StopLoss),
      _ => Err(ParseEnumError::new("ConditionalOrderKind")),
    }
  }
}

closed_str_enum_impls!(ConditionalOrderKind, ParseEnumError);

/// Reference price source used to evaluate conditional triggers (`"mark"`, `"index"`, or `"last"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TriggerPriceKind {
  /// Mark price (`"mark"`).
  #[view(str = "mark")]
  #[cfg_attr(feature = "serde", serde(rename = "mark"))]
  Mark,
  /// Index / oracle price (`"index"`).
  #[view(str = "index")]
  #[cfg_attr(feature = "serde", serde(rename = "index"))]
  Index,
  /// Last traded price (`"last"`).
  #[view(str = "last")]
  #[cfg_attr(feature = "serde", serde(rename = "last"))]
  Last,
}

impl TriggerPriceKind {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "mark" => Ok(Self::Mark),
      "index" => Ok(Self::Index),
      "last" => Ok(Self::Last),
      _ => Err(ParseEnumError::new("TriggerPriceKind")),
    }
  }
}

closed_str_enum_impls!(TriggerPriceKind, ParseEnumError);

/// Candlestick timeframe accepted by Phoenix Eternal REST (`/v1/candles/{symbol}`,
/// `/v1/candles_v2/{symbol}`) and WebSocket (`candles`) endpoints.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CandleTimeframe {
  /// 1-second bar (`"1s"`).
  #[view(str = "1s")]
  #[cfg_attr(feature = "serde", serde(rename = "1s"))]
  S1,
  /// 5-second bar (`"5s"`).
  #[view(str = "5s")]
  #[cfg_attr(feature = "serde", serde(rename = "5s"))]
  S5,
  /// 1-minute bar (`"1m"`).
  #[view(str = "1m")]
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  M1,
  /// 5-minute bar (`"5m"`).
  #[view(str = "5m")]
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  M5,
  /// 15-minute bar (`"15m"`).
  #[view(str = "15m")]
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  M15,
  /// 30-minute bar (`"30m"`).
  #[view(str = "30m")]
  #[cfg_attr(feature = "serde", serde(rename = "30m"))]
  M30,
  /// 1-hour bar (`"1h"`).
  #[view(str = "1h")]
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  H1,
  /// 4-hour bar (`"4h"`).
  #[view(str = "4h")]
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  H4,
  /// 1-day bar (`"1d"`).
  #[view(str = "1d")]
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  D1,
  /// 1-week bar (`"1w"`).
  #[view(str = "1w")]
  #[cfg_attr(feature = "serde", serde(rename = "1w"))]
  W1,
}

impl CandleTimeframe {
  /// Returns the fixed [`Duration`] represented by this candlestick bucket.
  #[inline]
  pub const fn as_duration(self) -> Duration {
    let secs = match self {
      Self::S1 => 1,
      Self::S5 => 5,
      Self::M1 => 60,
      Self::M5 => 5 * 60,
      Self::M15 => 15 * 60,
      Self::M30 => 30 * 60,
      Self::H1 => 60 * 60,
      Self::H4 => 4 * 60 * 60,
      Self::D1 => 24 * 60 * 60,
      Self::W1 => 7 * 24 * 60 * 60,
    };
    Duration::from_secs(secs)
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "1s" => Ok(Self::S1),
      "5s" => Ok(Self::S5),
      "1m" => Ok(Self::M1),
      "5m" => Ok(Self::M5),
      "15m" => Ok(Self::M15),
      "30m" => Ok(Self::M30),
      "1h" => Ok(Self::H1),
      "4h" => Ok(Self::H4),
      "1d" => Ok(Self::D1),
      "1w" => Ok(Self::W1),
      _ => Err(ParseEnumError::new("CandleTimeframe")),
    }
  }
}

closed_str_enum_impls!(CandleTimeframe, ParseEnumError);

/// Client WebSocket request action (`"subscribe"` or `"unsubscribe"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum WsClientAction {
  /// Subscribe to a channel (`"subscribe"`).
  #[view(str = "subscribe")]
  #[cfg_attr(feature = "serde", serde(rename = "subscribe"))]
  Subscribe,
  /// Unsubscribe from a channel (`"unsubscribe"`).
  #[view(str = "unsubscribe")]
  #[cfg_attr(feature = "serde", serde(rename = "unsubscribe"))]
  Unsubscribe,
}

impl WsClientAction {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "subscribe" => Ok(Self::Subscribe),
      "unsubscribe" => Ok(Self::Unsubscribe),
      _ => Err(ParseEnumError::new("WsClientAction")),
    }
  }
}

closed_str_enum_impls!(WsClientAction, ParseEnumError);

/// Wire snapshot encoding requested on the WebSocket `exchange` channel (`"json"` or
/// `"base64+zstd"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum WsEncoding {
  /// Plain JSON snapshot payload (`"json"`).
  #[view(str = "json")]
  #[cfg_attr(feature = "serde", serde(rename = "json"))]
  Json,
  /// Base64-encoded Zstandard compressed snapshot payload (`"base64+zstd"`, server default).
  #[view(str = "base64+zstd")]
  #[cfg_attr(feature = "serde", serde(rename = "base64+zstd"))]
  Base64Zstd,
}

impl WsEncoding {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "json" => Ok(Self::Json),
      "base64+zstd" => Ok(Self::Base64Zstd),
      _ => Err(ParseEnumError::new("WsEncoding")),
    }
  }
}

closed_str_enum_impls!(WsEncoding, ParseEnumError);

/// Status emitted on WebSocket `subscriptionStatus` control frames (`"subscribed"` or
/// `"unsubscribed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum WsSubscriptionStatusKind {
  /// Channel subscription is active (`"subscribed"`).
  #[view(str = "subscribed")]
  #[cfg_attr(feature = "serde", serde(rename = "subscribed"))]
  Subscribed,
  /// Channel subscription was removed (`"unsubscribed"`).
  #[view(str = "unsubscribed")]
  #[cfg_attr(feature = "serde", serde(rename = "unsubscribed"))]
  Unsubscribed,
}

impl WsSubscriptionStatusKind {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "subscribed" => Ok(Self::Subscribed),
      "unsubscribed" => Ok(Self::Unsubscribed),
      _ => Err(ParseEnumError::new("WsSubscriptionStatusKind")),
    }
  }
}

closed_str_enum_impls!(WsSubscriptionStatusKind, ParseEnumError);

/// Message discriminator inside WebSocket `exchange` channel frames (`"snapshot"`,
/// `"encodedSnapshot"`, or `"delta"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExchangeMessageType {
  /// Decoded JSON exchange snapshot (`"snapshot"`).
  #[view(str = "snapshot")]
  #[cfg_attr(feature = "serde", serde(rename = "snapshot"))]
  Snapshot,
  /// Encoded / compressed exchange snapshot (`"encodedSnapshot"`).
  #[view(str = "encodedSnapshot")]
  #[cfg_attr(feature = "serde", serde(rename = "encodedSnapshot"))]
  EncodedSnapshot,
  /// Monotonically sequenced incremental exchange delta (`"delta"`).
  #[view(str = "delta")]
  #[cfg_attr(feature = "serde", serde(rename = "delta"))]
  Delta,
}

impl ExchangeMessageType {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "snapshot" => Ok(Self::Snapshot),
      "encodedSnapshot" => Ok(Self::EncodedSnapshot),
      "delta" => Ok(Self::Delta),
      _ => Err(ParseEnumError::new("ExchangeMessageType")),
    }
  }
}

closed_str_enum_impls!(ExchangeMessageType, ParseEnumError);

/// Solana JSON-RPC commitment level (`"processed"`, `"confirmed"`, or `"finalized"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Commitment {
  /// Most recent block that reached 1 confirmation by the connected node (`"processed"`).
  #[view(str = "processed")]
  #[cfg_attr(feature = "serde", serde(rename = "processed"))]
  Processed,
  /// Block voted on by supermajority of the cluster (`"confirmed"`).
  #[view(str = "confirmed")]
  #[cfg_attr(feature = "serde", serde(rename = "confirmed"))]
  Confirmed,
  /// Rooted block finalized by the cluster (`"finalized"`).
  #[view(str = "finalized")]
  #[cfg_attr(feature = "serde", serde(rename = "finalized"))]
  Finalized,
}

impl Commitment {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "processed" => Ok(Self::Processed),
      "confirmed" => Ok(Self::Confirmed),
      "finalized" => Ok(Self::Finalized),
      _ => Err(ParseEnumError::new("Commitment")),
    }
  }
}

closed_str_enum_impls!(Commitment, ParseEnumError);

/// Solana JSON-RPC account data encoding (`"base64"`, `"base64+zstd"`, `"base58"`, or
/// `"jsonParsed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AccountEncoding {
  /// Standard Base64 binary encoding (`"base64"`).
  #[view(str = "base64")]
  #[cfg_attr(feature = "serde", serde(rename = "base64"))]
  Base64,
  /// Base64-encoded Zstandard compressed binary encoding (`"base64+zstd"`).
  #[view(str = "base64+zstd")]
  #[cfg_attr(feature = "serde", serde(rename = "base64+zstd"))]
  Base64Zstd,
  /// Legacy Base58 encoding for small accounts (`"base58"`).
  #[view(str = "base58")]
  #[cfg_attr(feature = "serde", serde(rename = "base58"))]
  Base58,
  /// RPC-parsed JSON representation (`"jsonParsed"`).
  #[view(str = "jsonParsed")]
  #[cfg_attr(feature = "serde", serde(rename = "jsonParsed"))]
  JsonParsed,
}

impl AccountEncoding {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "base64" => Ok(Self::Base64),
      "base64+zstd" => Ok(Self::Base64Zstd),
      "base58" => Ok(Self::Base58),
      "jsonParsed" => Ok(Self::JsonParsed),
      _ => Err(ParseEnumError::new("AccountEncoding")),
    }
  }
}

closed_str_enum_impls!(AccountEncoding, ParseEnumError);

/// The 15 on-chain Phoenix Eternal Solana account kinds and their Anchor discriminant seeds
/// (`SHA-256("account:<snake_name>")[..8]`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum PhoenixAccountKind {
  /// Global exchange configuration account (`account:global_configuration`).
  #[view(str = "global_configuration")]
  #[cfg_attr(feature = "serde", serde(rename = "global_configuration"))]
  GlobalConfiguration,
  /// Perpetual market state account (`account:market`).
  #[view(str = "market")]
  #[cfg_attr(feature = "serde", serde(rename = "market"))]
  Market,
  /// FIFO order book header and arena account (`account:orderbook`).
  #[view(str = "orderbook")]
  #[cfg_attr(feature = "serde", serde(rename = "orderbook"))]
  OrderbookHeader,
  /// On-chain Spline Liquidity collection account (`account:spline_collection`).
  #[view(str = "spline_collection")]
  #[cfg_attr(feature = "serde", serde(rename = "spline_collection"))]
  SplineCollectionHeader,
  /// Trader subaccount state (`account:trader`).
  #[view(str = "trader")]
  #[cfg_attr(feature = "serde", serde(rename = "trader"))]
  Trader,
  /// Active trader buffer header (`account:active_trader_buffer`).
  #[view(str = "active_trader_buffer")]
  #[cfg_attr(feature = "serde", serde(rename = "active_trader_buffer"))]
  ActiveTraderBufferHeader,
  /// Active trader buffer arena (`account:active_trader_buffer_arena`).
  #[view(str = "active_trader_buffer_arena")]
  #[cfg_attr(feature = "serde", serde(rename = "active_trader_buffer_arena"))]
  ActiveTraderBufferArenaHeader,
  /// Global trader index header (`account:global_trader_index`).
  #[view(str = "global_trader_index")]
  #[cfg_attr(feature = "serde", serde(rename = "global_trader_index"))]
  GlobalTraderIndexHeader,
  /// Global trader index arena (`account:global_trader_index_arena`).
  #[view(str = "global_trader_index_arena")]
  #[cfg_attr(feature = "serde", serde(rename = "global_trader_index_arena"))]
  GlobalTraderIndexArenaHeader,
  /// Perpetual asset registry map (`account:perp_asset_map`).
  #[view(str = "perp_asset_map")]
  #[cfg_attr(feature = "serde", serde(rename = "perp_asset_map"))]
  PerpAssetMap,
  /// Global withdrawal queue header (`account:withdraw_queue`).
  #[view(str = "withdraw_queue")]
  #[cfg_attr(feature = "serde", serde(rename = "withdraw_queue"))]
  WithdrawQueueHeader,
  /// Delegated signer permission account (`account:permission_account`).
  #[view(str = "permission_account")]
  #[cfg_attr(feature = "serde", serde(rename = "permission_account"))]
  PermissionAccount,
  /// Per-trader stop-loss registry account (`account:stop_losses`).
  #[view(str = "stop_losses")]
  #[cfg_attr(feature = "serde", serde(rename = "stop_losses"))]
  StopLosses,
  /// Builder fee T+1 escrow account (`account:escrow`).
  #[view(str = "escrow")]
  #[cfg_attr(feature = "serde", serde(rename = "escrow"))]
  EscrowHeader,
  /// Conditional TP/SL order header account (`account:conditional_order`).
  #[view(str = "conditional_order")]
  #[cfg_attr(feature = "serde", serde(rename = "conditional_order"))]
  ConditionalOrderHeader,
}

impl PhoenixAccountKind {
  /// Returns the full Anchor discriminant hash preimage (`"account:<snake_name>"`).
  #[inline]
  pub const fn anchor_seed(self) -> &'static str {
    match self {
      Self::GlobalConfiguration => "account:global_configuration",
      Self::Market => "account:market",
      Self::OrderbookHeader => "account:orderbook",
      Self::SplineCollectionHeader => "account:spline_collection",
      Self::Trader => "account:trader",
      Self::ActiveTraderBufferHeader => "account:active_trader_buffer",
      Self::ActiveTraderBufferArenaHeader => "account:active_trader_buffer_arena",
      Self::GlobalTraderIndexHeader => "account:global_trader_index",
      Self::GlobalTraderIndexArenaHeader => "account:global_trader_index_arena",
      Self::PerpAssetMap => "account:perp_asset_map",
      Self::WithdrawQueueHeader => "account:withdraw_queue",
      Self::PermissionAccount => "account:permission_account",
      Self::StopLosses => "account:stop_losses",
      Self::EscrowHeader => "account:escrow",
      Self::ConditionalOrderHeader => "account:conditional_order",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "global_configuration" => Ok(Self::GlobalConfiguration),
      "market" => Ok(Self::Market),
      "orderbook" => Ok(Self::OrderbookHeader),
      "spline_collection" => Ok(Self::SplineCollectionHeader),
      "trader" => Ok(Self::Trader),
      "active_trader_buffer" => Ok(Self::ActiveTraderBufferHeader),
      "active_trader_buffer_arena" => Ok(Self::ActiveTraderBufferArenaHeader),
      "global_trader_index" => Ok(Self::GlobalTraderIndexHeader),
      "global_trader_index_arena" => Ok(Self::GlobalTraderIndexArenaHeader),
      "perp_asset_map" => Ok(Self::PerpAssetMap),
      "withdraw_queue" => Ok(Self::WithdrawQueueHeader),
      "permission_account" => Ok(Self::PermissionAccount),
      "stop_losses" => Ok(Self::StopLosses),
      "escrow" => Ok(Self::EscrowHeader),
      "conditional_order" => Ok(Self::ConditionalOrderHeader),
      _ => Err(ParseEnumError::new("PhoenixAccountKind")),
    }
  }
}

closed_str_enum_impls!(PhoenixAccountKind, ParseEnumError);

/// On-chain Flight builder-code Solana account kinds (`account:global_state`,
/// `account:builder_state`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum FlightAccountKind {
  /// Global Flight program state PDA (`account:global_state`).
  #[view(str = "global_state")]
  #[cfg_attr(feature = "serde", serde(rename = "global_state"))]
  GlobalState,
  /// Per-builder fee and registration state PDA (`account:builder_state`).
  #[view(str = "builder_state")]
  #[cfg_attr(feature = "serde", serde(rename = "builder_state"))]
  BuilderState,
}

impl FlightAccountKind {
  /// Returns the full Anchor discriminant hash preimage (`"account:<snake_name>"`).
  #[inline]
  pub const fn anchor_seed(self) -> &'static str {
    match self {
      Self::GlobalState => "account:global_state",
      Self::BuilderState => "account:builder_state",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "global_state" => Ok(Self::GlobalState),
      "builder_state" => Ok(Self::BuilderState),
      _ => Err(ParseEnumError::new("FlightAccountKind")),
    }
  }
}

closed_str_enum_impls!(FlightAccountKind, ParseEnumError);

/// Core trader instruction kinds for the Phoenix Eternal Solana program
/// (`SHA-256("global:<snake_name>")[..8]`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum PhoenixInstructionKind {
  /// Place a market order (`place_market_order`).
  #[view(str = "place_market_order")]
  #[cfg_attr(feature = "serde", serde(rename = "place_market_order"))]
  PlaceMarketOrder,
  /// Place a delegated market order (`place_market_order_delegated`).
  #[view(str = "place_market_order_delegated")]
  #[cfg_attr(feature = "serde", serde(rename = "place_market_order_delegated"))]
  PlaceMarketOrderDelegated,
  /// Place a single limit order (`place_limit_order`).
  #[view(str = "place_limit_order")]
  #[cfg_attr(feature = "serde", serde(rename = "place_limit_order"))]
  PlaceLimitOrder,
  /// Place multiple limit orders in one instruction (`place_multi_limit_order`).
  #[view(str = "place_multi_limit_order")]
  #[cfg_attr(feature = "serde", serde(rename = "place_multi_limit_order"))]
  PlaceMultiLimitOrder,
  /// Place multiple limit orders v2 (`place_multi_limit_order_v2`).
  #[view(str = "place_multi_limit_order_v2")]
  #[cfg_attr(feature = "serde", serde(rename = "place_multi_limit_order_v2"))]
  PlaceMultiLimitOrderV2,
  /// Place a limit order with attached TP/SL conditionals (`place_limit_order_with_conditionals`).
  #[view(str = "place_limit_order_with_conditionals")]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "place_limit_order_with_conditionals")
  )]
  PlaceLimitOrderWithConditionals,
  /// Cancel resting orders by sequence ID (`cancel_orders_by_id`).
  #[view(str = "cancel_orders_by_id")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_orders_by_id"))]
  CancelOrdersById,
  /// Cancel resting orders up to a limit tick (`cancel_up_to`).
  #[view(str = "cancel_up_to")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_up_to"))]
  CancelUpTo,
  /// Cancel all resting orders on a market (`cancel_all`).
  #[view(str = "cancel_all")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_all"))]
  CancelAll,
  /// Cancel all resting and conditional orders (`cancel_all_plus_conditional`).
  #[view(str = "cancel_all_plus_conditional")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_all_plus_conditional"))]
  CancelAllPlusConditional,
  /// Initialize a trader's conditional orders account (`create_conditional_orders_account`).
  #[view(str = "create_conditional_orders_account")]
  #[cfg_attr(feature = "serde", serde(rename = "create_conditional_orders_account"))]
  CreateConditionalOrdersAccount,
  /// Place a position-level conditional order (`place_position_conditional_order`).
  #[view(str = "place_position_conditional_order")]
  #[cfg_attr(feature = "serde", serde(rename = "place_position_conditional_order"))]
  PlacePositionConditionalOrder,
  /// Place a conditional order attached to a resting order (`place_attached_conditional_order`).
  #[view(str = "place_attached_conditional_order")]
  #[cfg_attr(feature = "serde", serde(rename = "place_attached_conditional_order"))]
  PlaceAttachedConditionalOrder,
  /// Cancel a conditional order (`cancel_conditional_order`).
  #[view(str = "cancel_conditional_order")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_conditional_order"))]
  CancelConditionalOrder,
  /// Place a stop-loss order (`place_stop_loss`).
  #[view(str = "place_stop_loss")]
  #[cfg_attr(feature = "serde", serde(rename = "place_stop_loss"))]
  PlaceStopLoss,
  /// Cancel a stop-loss order (`cancel_stop_loss`).
  #[view(str = "cancel_stop_loss")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_stop_loss"))]
  CancelStopLoss,
  /// Register a new trader account (`register_trader`).
  #[view(str = "register_trader")]
  #[cfg_attr(feature = "serde", serde(rename = "register_trader"))]
  RegisterTrader,
  /// Reallocate trader account storage (`realloc_trader`).
  #[view(str = "realloc_trader")]
  #[cfg_attr(feature = "serde", serde(rename = "realloc_trader"))]
  ReallocTrader,
  /// Close an empty trader account (`close_trader_account`).
  #[view(str = "close_trader_account")]
  #[cfg_attr(feature = "serde", serde(rename = "close_trader_account"))]
  CloseTraderAccount,
  /// Delegate trader permissions (`delegate_trader`).
  #[view(str = "delegate_trader")]
  #[cfg_attr(feature = "serde", serde(rename = "delegate_trader"))]
  DelegateTrader,
  /// Update trader preference bitflags (`update_trader_preference_bits`).
  #[view(str = "update_trader_preference_bits")]
  #[cfg_attr(feature = "serde", serde(rename = "update_trader_preference_bits"))]
  UpdateTraderPreferenceBits,
  /// Deposit USDC collateral into a trader account (`deposit_funds`).
  #[view(str = "deposit_funds")]
  #[cfg_attr(feature = "serde", serde(rename = "deposit_funds"))]
  DepositFunds,
  /// Withdraw USDC collateral from a trader account (`withdraw_funds`).
  #[view(str = "withdraw_funds")]
  #[cfg_attr(feature = "serde", serde(rename = "withdraw_funds"))]
  WithdrawFunds,
  /// Withdraw collateral with a protocol/builder fee (`withdraw_funds_with_fee`).
  #[view(str = "withdraw_funds_with_fee")]
  #[cfg_attr(feature = "serde", serde(rename = "withdraw_funds_with_fee"))]
  WithdrawFundsWithFee,
  /// Withdraw collateral down to a target leverage (`withdraw_to_target_leverage`).
  #[view(str = "withdraw_to_target_leverage")]
  #[cfg_attr(feature = "serde", serde(rename = "withdraw_to_target_leverage"))]
  WithdrawToTargetLeverage,
  /// Transfer collateral between subaccounts (`transfer_collateral`).
  #[view(str = "transfer_collateral")]
  #[cfg_attr(feature = "serde", serde(rename = "transfer_collateral"))]
  TransferCollateral,
  /// Transfer collateral from isolated child to parent subaccount
  /// (`transfer_collateral_child_to_parent`).
  #[view(str = "transfer_collateral_child_to_parent")]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "transfer_collateral_child_to_parent")
  )]
  TransferCollateralChildToParent,
  /// Synchronize parent state to child subaccount (`sync_parent_to_child`).
  #[view(str = "sync_parent_to_child")]
  #[cfg_attr(feature = "serde", serde(rename = "sync_parent_to_child"))]
  SyncParentToChild,
  /// Synchronize native SOL collateral balance (`sync_native`).
  #[view(str = "sync_native")]
  #[cfg_attr(feature = "serde", serde(rename = "sync_native"))]
  SyncNative,
  /// Withdraw native SOL collateral (`withdraw_native_sol`).
  #[view(str = "withdraw_native_sol")]
  #[cfg_attr(feature = "serde", serde(rename = "withdraw_native_sol"))]
  WithdrawNativeSol,
  /// Transfer native SOL collateral (`transfer_native_sol`).
  #[view(str = "transfer_native_sol")]
  #[cfg_attr(feature = "serde", serde(rename = "transfer_native_sol"))]
  TransferNativeSol,
  /// Swap native SOL collateral (`swap_native`).
  #[view(str = "swap_native")]
  #[cfg_attr(feature = "serde", serde(rename = "swap_native"))]
  SwapNative,
  /// Synchronize SPL spot collateral (`sync_spot`).
  #[view(str = "sync_spot")]
  #[cfg_attr(feature = "serde", serde(rename = "sync_spot"))]
  SyncSpot,
  /// Withdraw SPL spot collateral (`withdraw_spot`).
  #[view(str = "withdraw_spot")]
  #[cfg_attr(feature = "serde", serde(rename = "withdraw_spot"))]
  WithdrawSpot,
  /// Transfer SPL spot collateral (`transfer_spot`).
  #[view(str = "transfer_spot")]
  #[cfg_attr(feature = "serde", serde(rename = "transfer_spot"))]
  TransferSpot,
  /// Swap SPL spot collateral against USDC (`swap_spot_with_usdc`).
  #[view(str = "swap_spot_with_usdc")]
  #[cfg_attr(feature = "serde", serde(rename = "swap_spot_with_usdc"))]
  SwapSpotWithUsdc,
  /// Swap SPL spot collateral against native SOL (`swap_spot_with_sol`).
  #[view(str = "swap_spot_with_sol")]
  #[cfg_attr(feature = "serde", serde(rename = "swap_spot_with_sol"))]
  SwapSpotWithSol,
  /// Swap SPL spot collateral against another SPL spot asset (`swap_spot_with_spot`).
  #[view(str = "swap_spot_with_spot")]
  #[cfg_attr(feature = "serde", serde(rename = "swap_spot_with_spot"))]
  SwapSpotWithSpot,
  /// Create an escrow account for T+1 builder fee settlement (`create_escrow_account`).
  #[view(str = "create_escrow_account")]
  #[cfg_attr(feature = "serde", serde(rename = "create_escrow_account"))]
  CreateEscrowAccount,
  /// Accept an escrow settlement request (`accept_escrow_request`).
  #[view(str = "accept_escrow_request")]
  #[cfg_attr(feature = "serde", serde(rename = "accept_escrow_request"))]
  AcceptEscrowRequest,
  /// Cancel a pending escrow request (`cancel_escrow_request`).
  #[view(str = "cancel_escrow_request")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_escrow_request"))]
  CancelEscrowRequest,
  /// Claim accrued builder or protocol fees (`claim_fees`).
  #[view(str = "claim_fees")]
  #[cfg_attr(feature = "serde", serde(rename = "claim_fees"))]
  ClaimFees,
  /// Create a permission account (`create_permission`).
  #[view(str = "create_permission")]
  #[cfg_attr(feature = "serde", serde(rename = "create_permission"))]
  CreatePermission,
  /// Set permission bitmask (`set_permission`).
  #[view(str = "set_permission")]
  #[cfg_attr(feature = "serde", serde(rename = "set_permission"))]
  SetPermission,
  /// Set permission bitmask via delegate (`set_permission_delegated`).
  #[view(str = "set_permission_delegated")]
  #[cfg_attr(feature = "serde", serde(rename = "set_permission_delegated"))]
  SetPermissionDelegated,
  /// Revoke an active permission account (`revoke_permission`).
  #[view(str = "revoke_permission")]
  #[cfg_attr(feature = "serde", serde(rename = "revoke_permission"))]
  RevokePermission,
}

impl PhoenixInstructionKind {
  /// Returns the full Anchor discriminant hash preimage (`"global:<snake_name>"`).
  #[inline]
  pub const fn anchor_seed(self) -> &'static str {
    match self {
      Self::PlaceMarketOrder => "global:place_market_order",
      Self::PlaceMarketOrderDelegated => "global:place_market_order_delegated",
      Self::PlaceLimitOrder => "global:place_limit_order",
      Self::PlaceMultiLimitOrder => "global:place_multi_limit_order",
      Self::PlaceMultiLimitOrderV2 => "global:place_multi_limit_order_v2",
      Self::PlaceLimitOrderWithConditionals => "global:place_limit_order_with_conditionals",
      Self::CancelOrdersById => "global:cancel_orders_by_id",
      Self::CancelUpTo => "global:cancel_up_to",
      Self::CancelAll => "global:cancel_all",
      Self::CancelAllPlusConditional => "global:cancel_all_plus_conditional",
      Self::CreateConditionalOrdersAccount => "global:create_conditional_orders_account",
      Self::PlacePositionConditionalOrder => "global:place_position_conditional_order",
      Self::PlaceAttachedConditionalOrder => "global:place_attached_conditional_order",
      Self::CancelConditionalOrder => "global:cancel_conditional_order",
      Self::PlaceStopLoss => "global:place_stop_loss",
      Self::CancelStopLoss => "global:cancel_stop_loss",
      Self::RegisterTrader => "global:register_trader",
      Self::ReallocTrader => "global:realloc_trader",
      Self::CloseTraderAccount => "global:close_trader_account",
      Self::DelegateTrader => "global:delegate_trader",
      Self::UpdateTraderPreferenceBits => "global:update_trader_preference_bits",
      Self::DepositFunds => "global:deposit_funds",
      Self::WithdrawFunds => "global:withdraw_funds",
      Self::WithdrawFundsWithFee => "global:withdraw_funds_with_fee",
      Self::WithdrawToTargetLeverage => "global:withdraw_to_target_leverage",
      Self::TransferCollateral => "global:transfer_collateral",
      Self::TransferCollateralChildToParent => "global:transfer_collateral_child_to_parent",
      Self::SyncParentToChild => "global:sync_parent_to_child",
      Self::SyncNative => "global:sync_native",
      Self::WithdrawNativeSol => "global:withdraw_native_sol",
      Self::TransferNativeSol => "global:transfer_native_sol",
      Self::SwapNative => "global:swap_native",
      Self::SyncSpot => "global:sync_spot",
      Self::WithdrawSpot => "global:withdraw_spot",
      Self::TransferSpot => "global:transfer_spot",
      Self::SwapSpotWithUsdc => "global:swap_spot_with_usdc",
      Self::SwapSpotWithSol => "global:swap_spot_with_sol",
      Self::SwapSpotWithSpot => "global:swap_spot_with_spot",
      Self::CreateEscrowAccount => "global:create_escrow_account",
      Self::AcceptEscrowRequest => "global:accept_escrow_request",
      Self::CancelEscrowRequest => "global:cancel_escrow_request",
      Self::ClaimFees => "global:claim_fees",
      Self::CreatePermission => "global:create_permission",
      Self::SetPermission => "global:set_permission",
      Self::SetPermissionDelegated => "global:set_permission_delegated",
      Self::RevokePermission => "global:revoke_permission",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "place_market_order" => Ok(Self::PlaceMarketOrder),
      "place_market_order_delegated" => Ok(Self::PlaceMarketOrderDelegated),
      "place_limit_order" => Ok(Self::PlaceLimitOrder),
      "place_multi_limit_order" => Ok(Self::PlaceMultiLimitOrder),
      "place_multi_limit_order_v2" => Ok(Self::PlaceMultiLimitOrderV2),
      "place_limit_order_with_conditionals" => Ok(Self::PlaceLimitOrderWithConditionals),
      "cancel_orders_by_id" => Ok(Self::CancelOrdersById),
      "cancel_up_to" => Ok(Self::CancelUpTo),
      "cancel_all" => Ok(Self::CancelAll),
      "cancel_all_plus_conditional" => Ok(Self::CancelAllPlusConditional),
      "create_conditional_orders_account" => Ok(Self::CreateConditionalOrdersAccount),
      "place_position_conditional_order" => Ok(Self::PlacePositionConditionalOrder),
      "place_attached_conditional_order" => Ok(Self::PlaceAttachedConditionalOrder),
      "cancel_conditional_order" => Ok(Self::CancelConditionalOrder),
      "place_stop_loss" => Ok(Self::PlaceStopLoss),
      "cancel_stop_loss" => Ok(Self::CancelStopLoss),
      "register_trader" => Ok(Self::RegisterTrader),
      "realloc_trader" => Ok(Self::ReallocTrader),
      "close_trader_account" => Ok(Self::CloseTraderAccount),
      "delegate_trader" => Ok(Self::DelegateTrader),
      "update_trader_preference_bits" => Ok(Self::UpdateTraderPreferenceBits),
      "deposit_funds" => Ok(Self::DepositFunds),
      "withdraw_funds" => Ok(Self::WithdrawFunds),
      "withdraw_funds_with_fee" => Ok(Self::WithdrawFundsWithFee),
      "withdraw_to_target_leverage" => Ok(Self::WithdrawToTargetLeverage),
      "transfer_collateral" => Ok(Self::TransferCollateral),
      "transfer_collateral_child_to_parent" => Ok(Self::TransferCollateralChildToParent),
      "sync_parent_to_child" => Ok(Self::SyncParentToChild),
      "sync_native" => Ok(Self::SyncNative),
      "withdraw_native_sol" => Ok(Self::WithdrawNativeSol),
      "transfer_native_sol" => Ok(Self::TransferNativeSol),
      "swap_native" => Ok(Self::SwapNative),
      "sync_spot" => Ok(Self::SyncSpot),
      "withdraw_spot" => Ok(Self::WithdrawSpot),
      "transfer_spot" => Ok(Self::TransferSpot),
      "swap_spot_with_usdc" => Ok(Self::SwapSpotWithUsdc),
      "swap_spot_with_sol" => Ok(Self::SwapSpotWithSol),
      "swap_spot_with_spot" => Ok(Self::SwapSpotWithSpot),
      "create_escrow_account" => Ok(Self::CreateEscrowAccount),
      "accept_escrow_request" => Ok(Self::AcceptEscrowRequest),
      "cancel_escrow_request" => Ok(Self::CancelEscrowRequest),
      "claim_fees" => Ok(Self::ClaimFees),
      "create_permission" => Ok(Self::CreatePermission),
      "set_permission" => Ok(Self::SetPermission),
      "set_permission_delegated" => Ok(Self::SetPermissionDelegated),
      "revoke_permission" => Ok(Self::RevokePermission),
      _ => Err(ParseEnumError::new("PhoenixInstructionKind")),
    }
  }
}

closed_str_enum_impls!(PhoenixInstructionKind, ParseEnumError);

/// Core instruction kinds for the Flight builder-codes Solana program (`F1ight...`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum FlightInstructionKind {
  /// Register a new builder (`register_builder`).
  #[view(str = "register_builder")]
  #[cfg_attr(feature = "serde", serde(rename = "register_builder"))]
  RegisterBuilder,
  /// Update a builder's default fee configuration (`update_fee`).
  #[view(str = "update_fee")]
  #[cfg_attr(feature = "serde", serde(rename = "update_fee"))]
  UpdateFee,
  /// Wrap a Phoenix order instruction with default builder fee routing (`proxy_instruction`).
  #[view(str = "proxy_instruction")]
  #[cfg_attr(feature = "serde", serde(rename = "proxy_instruction"))]
  ProxyInstruction,
  /// Wrap a Phoenix order instruction with an explicit per-order fee override
  /// (`proxy_instruction_with_fee_override`).
  #[view(str = "proxy_instruction_with_fee_override")]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "proxy_instruction_with_fee_override")
  )]
  ProxyInstructionWithFeeOverride,
  /// Onboard a trader under a builder (`onboard_trader`).
  #[view(str = "onboard_trader")]
  #[cfg_attr(feature = "serde", serde(rename = "onboard_trader"))]
  OnboardTrader,
  /// Configure the builder's authorized onboarder signer (`set_onboarder_signer`).
  #[view(str = "set_onboarder_signer")]
  #[cfg_attr(feature = "serde", serde(rename = "set_onboarder_signer"))]
  SetOnboarderSigner,
}

impl FlightInstructionKind {
  /// Returns the full Anchor discriminant hash preimage (`"global:<snake_name>"`).
  #[inline]
  pub const fn anchor_seed(self) -> &'static str {
    match self {
      Self::RegisterBuilder => "global:register_builder",
      Self::UpdateFee => "global:update_fee",
      Self::ProxyInstruction => "global:proxy_instruction",
      Self::ProxyInstructionWithFeeOverride => "global:proxy_instruction_with_fee_override",
      Self::OnboardTrader => "global:onboard_trader",
      Self::SetOnboarderSigner => "global:set_onboarder_signer",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "register_builder" => Ok(Self::RegisterBuilder),
      "update_fee" => Ok(Self::UpdateFee),
      "proxy_instruction" => Ok(Self::ProxyInstruction),
      "proxy_instruction_with_fee_override" => Ok(Self::ProxyInstructionWithFeeOverride),
      "onboard_trader" => Ok(Self::OnboardTrader),
      "set_onboarder_signer" => Ok(Self::SetOnboarderSigner),
      _ => Err(ParseEnumError::new("FlightInstructionKind")),
    }
  }
}

closed_str_enum_impls!(FlightInstructionKind, ParseEnumError);

/// Instruction kinds for the Ember vault companion program (`EMBER...`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum EmberInstructionKind {
  /// Deposit into an Ember liquidity vault (`deposit`).
  #[view(str = "deposit")]
  #[cfg_attr(feature = "serde", serde(rename = "deposit"))]
  Deposit,
  /// Withdraw from an Ember liquidity vault (`withdraw`).
  #[view(str = "withdraw")]
  #[cfg_attr(feature = "serde", serde(rename = "withdraw"))]
  Withdraw,
}

impl EmberInstructionKind {
  /// Returns the full Anchor discriminant hash preimage (`"global:<snake_name>"`).
  #[inline]
  pub const fn anchor_seed(self) -> &'static str {
    match self {
      Self::Deposit => "global:deposit",
      Self::Withdraw => "global:withdraw",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "deposit" => Ok(Self::Deposit),
      "withdraw" => Ok(Self::Withdraw),
      _ => Err(ParseEnumError::new("EmberInstructionKind")),
    }
  }
}

closed_str_enum_impls!(EmberInstructionKind, ParseEnumError);

/// Read/simulation view instruction kinds for the Hawkeye companion program (`RiSeVw...`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum HawkeyeInstructionKind {
  /// Compute trader aggregate margin metrics (`view_margin`).
  #[view(str = "view_margin")]
  #[cfg_attr(feature = "serde", serde(rename = "view_margin"))]
  Margin,
  /// Compute trader margin for a specific asset (`view_margin_for_asset`).
  #[view(str = "view_margin_for_asset")]
  #[cfg_attr(feature = "serde", serde(rename = "view_margin_for_asset"))]
  MarginForAsset,
  /// Compute estimated position liquidation price (`view_liquidation_price`).
  #[view(str = "view_liquidation_price")]
  #[cfg_attr(feature = "serde", serde(rename = "view_liquidation_price"))]
  LiquidationPrice,
  /// Read on-chain best bid/offer (`view_bbo`).
  #[view(str = "view_bbo")]
  #[cfg_attr(feature = "serde", serde(rename = "view_bbo"))]
  Bbo,
  /// Read on-chain funding metrics (`view_funding`).
  #[view(str = "view_funding")]
  #[cfg_attr(feature = "serde", serde(rename = "view_funding"))]
  Funding,
  /// Simulate order fill quote across FIFO + Spline liquidity (`view_order_quote`).
  #[view(str = "view_order_quote")]
  #[cfg_attr(feature = "serde", serde(rename = "view_order_quote"))]
  OrderQuote,
}

impl HawkeyeInstructionKind {
  /// Returns the full Anchor discriminant hash preimage (`"global:<snake_name>"`).
  #[inline]
  pub const fn anchor_seed(self) -> &'static str {
    match self {
      Self::Margin => "global:view_margin",
      Self::MarginForAsset => "global:view_margin_for_asset",
      Self::LiquidationPrice => "global:view_liquidation_price",
      Self::Bbo => "global:view_bbo",
      Self::Funding => "global:view_funding",
      Self::OrderQuote => "global:view_order_quote",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "view_margin" => Ok(Self::Margin),
      "view_margin_for_asset" => Ok(Self::MarginForAsset),
      "view_liquidation_price" => Ok(Self::LiquidationPrice),
      "view_bbo" => Ok(Self::Bbo),
      "view_funding" => Ok(Self::Funding),
      "view_order_quote" => Ok(Self::OrderQuote),
      _ => Err(ParseEnumError::new("HawkeyeInstructionKind")),
    }
  }
}

closed_str_enum_impls!(HawkeyeInstructionKind, ParseEnumError);

/// On-chain TWAP instruction kinds for the Flicker companion program (`FLickry...`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum FlickerInstructionKind {
  /// Create a TWAP execution account (`create_twap_account`).
  #[view(str = "create_twap_account")]
  #[cfg_attr(feature = "serde", serde(rename = "create_twap_account"))]
  CreateTwapAccount,
  /// Schedule a new TWAP order (`place_twap_order`).
  #[view(str = "place_twap_order")]
  #[cfg_attr(feature = "serde", serde(rename = "place_twap_order"))]
  PlaceTwapOrder,
  /// Execute the next slice of an active TWAP order (`execute_twap_order`).
  #[view(str = "execute_twap_order")]
  #[cfg_attr(feature = "serde", serde(rename = "execute_twap_order"))]
  ExecuteTwapOrder,
  /// Cancel an active TWAP order (`cancel_twap_order`).
  #[view(str = "cancel_twap_order")]
  #[cfg_attr(feature = "serde", serde(rename = "cancel_twap_order"))]
  CancelTwapOrder,
  /// Close an inactive TWAP account and reclaim rent (`close_inactive_twap_account`).
  #[view(str = "close_inactive_twap_account")]
  #[cfg_attr(feature = "serde", serde(rename = "close_inactive_twap_account"))]
  CloseInactiveTwapAccount,
}

impl FlickerInstructionKind {
  /// Returns the full Anchor discriminant hash preimage (`"global:<snake_name>"`).
  #[inline]
  pub const fn anchor_seed(self) -> &'static str {
    match self {
      Self::CreateTwapAccount => "global:create_twap_account",
      Self::PlaceTwapOrder => "global:place_twap_order",
      Self::ExecuteTwapOrder => "global:execute_twap_order",
      Self::CancelTwapOrder => "global:cancel_twap_order",
      Self::CloseInactiveTwapAccount => "global:close_inactive_twap_account",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "create_twap_account" => Ok(Self::CreateTwapAccount),
      "place_twap_order" => Ok(Self::PlaceTwapOrder),
      "execute_twap_order" => Ok(Self::ExecuteTwapOrder),
      "cancel_twap_order" => Ok(Self::CancelTwapOrder),
      "close_inactive_twap_account" => Ok(Self::CloseInactiveTwapAccount),
      _ => Err(ParseEnumError::new("FlickerInstructionKind")),
    }
  }
}

closed_str_enum_impls!(FlickerInstructionKind, ParseEnumError);

/// Global exchange operational state returned by `GET /v1/view/exchange/status`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum RunningState {
  /// Unspecified or unknown running state (`"unknown"`).
  #[default]
  Unknown,
  /// Normal active trading (`"active"`).
  Active,
  /// Trading temporarily paused (`"paused"`).
  Paused,
  /// Only maker post-only orders allowed (`"postOnly"`).
  PostOnly,
  /// Only position-reducing orders allowed (`"reduceOnly"`).
  ReduceOnly,
  /// Exchange halted (`"halted"`).
  Halted,
  /// Exchange suspended (`"suspended"`).
  Suspended,
  /// Scheduled or emergency maintenance (`"maintenance"`).
  Maintenance,
  /// Unrecognized wire value (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl RunningState {
  /// Returns the wire-format string representation.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Unknown => "unknown",
      Self::Active => "active",
      Self::Paused => "paused",
      Self::PostOnly => "postOnly",
      Self::ReduceOnly => "reduceOnly",
      Self::Halted => "halted",
      Self::Suspended => "suspended",
      Self::Maintenance => "maintenance",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "unknown" => Some(Self::Unknown),
      "active" => Some(Self::Active),
      "paused" => Some(Self::Paused),
      "postOnly" => Some(Self::PostOnly),
      "reduceOnly" => Some(Self::ReduceOnly),
      "halted" => Some(Self::Halted),
      "suspended" => Some(Self::Suspended),
      "maintenance" => Some(Self::Maintenance),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(RunningState, "an exchange running state string");

/// Per-market lifecycle trading status.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum MarketStatus {
  /// Newly created market not yet active (`"uninitialized"`).
  Uninitialized,
  /// Active for normal trading (`"active"`).
  Active,
  /// Post-only mode (`"postOnly"`).
  PostOnly,
  /// Reduce-only mode (`"reduceOnly"`).
  ReduceOnly,
  /// Temporarily paused (`"paused"`).
  Paused,
  /// Market closed outside session hours (`"closed"`).
  Closed,
  /// Permanently delisted (`"delisted"`).
  Delisted,
  /// Final settlement in progress (`"settling"`).
  Settling,
  /// Permanently tombstoned market (`"tombstoned"`).
  Tombstoned,
  /// Unrecognized wire value (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl MarketStatus {
  /// Returns the wire-format string representation.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Uninitialized => "uninitialized",
      Self::Active => "active",
      Self::PostOnly => "postOnly",
      Self::ReduceOnly => "reduceOnly",
      Self::Paused => "paused",
      Self::Closed => "closed",
      Self::Delisted => "delisted",
      Self::Settling => "settling",
      Self::Tombstoned => "tombstoned",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "uninitialized" => Some(Self::Uninitialized),
      "active" => Some(Self::Active),
      "postOnly" => Some(Self::PostOnly),
      "reduceOnly" => Some(Self::ReduceOnly),
      "paused" => Some(Self::Paused),
      "closed" => Some(Self::Closed),
      "delisted" => Some(Self::Delisted),
      "settling" => Some(Self::Settling),
      "tombstoned" => Some(Self::Tombstoned),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(MarketStatus, "a market status string");

/// Market asset-class classification (`metadata.assetClass` on `/v1/view/exchange/markets`).
///
/// May be omitted or `null` for uncategorized or pre-IPO markets (such as `SPCX`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum AssetClass {
  /// Crypto perpetual market (`"crypto"`).
  Crypto,
  /// Equities / single-stock perpetual market (`"equities"`).
  Equities,
  /// Commodity perpetual market (`"commodities"`).
  Commodities,
  /// Foreign exchange perpetual market (`"forex"`).
  Forex,
  /// Exchange-traded fund perpetual market (`"etf"`).
  Etf,
  /// Explicit miscellaneous asset class (`"other"`).
  Misc,
  /// Unrecognized wire value (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl AssetClass {
  /// Returns the wire-format string representation.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Crypto => "crypto",
      Self::Equities => "equities",
      Self::Commodities => "commodities",
      Self::Forex => "forex",
      Self::Etf => "etf",
      Self::Misc => "other",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "crypto" => Some(Self::Crypto),
      "equities" => Some(Self::Equities),
      "commodities" => Some(Self::Commodities),
      "forex" => Some(Self::Forex),
      "etf" => Some(Self::Etf),
      "other" => Some(Self::Misc),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(AssetClass, "an asset class string");

/// Phoenix Eternal WebSocket `/v1/ws` channel discriminator (`"channel"`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsChannel {
  /// Sequenced exchange snapshot and delta feed (`"exchange"`).
  Exchange,
  /// L2 aggregated order book feed (`"l2Book"`).
  L2Book,
  /// Order book feed (`"orderbook"`).
  Orderbook,
  /// All-markets mid-price map (`"allMids"`).
  AllMids,
  /// Market statistics v2 stream (`"marketStatsV2"`).
  MarketStatsV2,
  /// Spot multi-collateral statistics stream (`"spotCollateralStats"`).
  SpotCollateralStats,
  /// Mark-price updates (`"markPrice"`).
  MarkPrice,
  /// Funding-rate updates (`"fundingRate"`).
  FundingRate,
  /// Market fills stream (`"fills"`).
  Fills,
  /// Public trades stream (`"trades"`).
  Trades,
  /// Real-time OHLCV candle updates (subscriptions use `"candles"`, server pushes use `"candle"`).
  Candles,
  /// Per-market metadata/state updates (`"market"`).
  Market,
  /// Trader subaccount state updates (`"traderState"`).
  TraderState,
  /// Flicker TWAP order state updates (`"twap"`).
  Twap,
  /// Subscription lifecycle control acknowledgement (`"subscriptionStatus"`).
  SubscriptionStatus,
  /// Server error control frame (`"error"`).
  Error,
  /// Unrecognized channel name (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl WsChannel {
  /// Returns the wire-format `"channel"` string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Exchange => "exchange",
      Self::L2Book => "l2Book",
      Self::Orderbook => "orderbook",
      Self::AllMids => "allMids",
      Self::MarketStatsV2 => "marketStatsV2",
      Self::SpotCollateralStats => "spotCollateralStats",
      Self::MarkPrice => "markPrice",
      Self::FundingRate => "fundingRate",
      Self::Fills => "fills",
      Self::Trades => "trades",
      Self::Candles => "candles",
      Self::Market => "market",
      Self::TraderState => "traderState",
      Self::Twap => "twap",
      Self::SubscriptionStatus => "subscriptionStatus",
      Self::Error => "error",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "exchange" => Some(Self::Exchange),
      "l2Book" => Some(Self::L2Book),
      "orderbook" => Some(Self::Orderbook),
      "allMids" => Some(Self::AllMids),
      "marketStatsV2" => Some(Self::MarketStatsV2),
      "spotCollateralStats" => Some(Self::SpotCollateralStats),
      "markPrice" => Some(Self::MarkPrice),
      "fundingRate" => Some(Self::FundingRate),
      "fills" => Some(Self::Fills),
      "trades" => Some(Self::Trades),
      "candles" | "candle" => Some(Self::Candles),
      "market" => Some(Self::Market),
      "traderState" => Some(Self::TraderState),
      "twap" => Some(Self::Twap),
      "subscriptionStatus" => Some(Self::SubscriptionStatus),
      "error" => Some(Self::Error),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(WsChannel, "a WebSocket channel string");

/// Order execution type reported on REST order history and state models.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum OrderType {
  /// Standard limit order (`"limit"`).
  Limit,
  /// Market order (`"market"`).
  Market,
  /// Post-only maker limit order (`"postOnly"`).
  PostOnly,
  /// Immediate-or-cancel order (`"immediateOrCancel"`).
  ImmediateOrCancel,
  /// Stop-loss conditional order (`"stopLoss"`).
  StopLoss,
  /// Take-profit conditional order (`"takeProfit"`).
  TakeProfit,
  /// Flicker TWAP order (`"twap"`).
  Twap,
  /// Unrecognized wire value (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl OrderType {
  /// Returns the wire-format string representation.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Limit => "limit",
      Self::Market => "market",
      Self::PostOnly => "postOnly",
      Self::ImmediateOrCancel => "immediateOrCancel",
      Self::StopLoss => "stopLoss",
      Self::TakeProfit => "takeProfit",
      Self::Twap => "twap",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "limit" => Some(Self::Limit),
      "market" => Some(Self::Market),
      "postOnly" => Some(Self::PostOnly),
      "immediateOrCancel" => Some(Self::ImmediateOrCancel),
      "stopLoss" => Some(Self::StopLoss),
      "takeProfit" => Some(Self::TakeProfit),
      "twap" => Some(Self::Twap),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(OrderType, "an order type string");

/// Order lifecycle status reported on order history and conditional order endpoints.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum OrderStatus {
  /// Open and resting (`"open"`).
  Open,
  /// Active on the book (`"active"`).
  Active,
  /// Partially filled with remaining resting quantity (`"partiallyFilled"`).
  PartiallyFilled,
  /// Completely filled (`"filled"`).
  Filled,
  /// Cancelled by trader or self-trade prevention (`"cancelled"`).
  Cancelled,
  /// Expired before full execution (`"expired"`).
  Expired,
  /// Rejected during validation or matching (`"rejected"`).
  Rejected,
  /// Conditional order triggered into execution (`"triggered"`).
  Triggered,
  /// Unrecognized wire value (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl OrderStatus {
  /// Returns the wire-format string representation.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Open => "open",
      Self::Active => "active",
      Self::PartiallyFilled => "partiallyFilled",
      Self::Filled => "filled",
      Self::Cancelled => "cancelled",
      Self::Expired => "expired",
      Self::Rejected => "rejected",
      Self::Triggered => "triggered",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "open" => Some(Self::Open),
      "active" => Some(Self::Active),
      "partiallyFilled" => Some(Self::PartiallyFilled),
      "filled" => Some(Self::Filled),
      "cancelled" => Some(Self::Cancelled),
      "expired" => Some(Self::Expired),
      "rejected" => Some(Self::Rejected),
      "triggered" => Some(Self::Triggered),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(OrderStatus, "an order status string");

/// Collateral ledger event category reported by `/v1/trader/{authority}/collateral-history-v2`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum CollateralEventKind {
  /// Collateral deposit (`"deposit"`).
  Deposit,
  /// Collateral withdrawal (`"withdraw"`).
  Withdraw,
  /// Collateral withdrawal (`"withdrawal"`, emitted by `/collateral-history-v2`).
  Withdrawal,
  /// Internal subaccount transfer (`"transfer"`).
  Transfer,
  /// Spot collateral swap (`"swap"`).
  Swap,
  /// Perpetual funding payment (`"funding"`).
  Funding,
  /// Protocol or Flight builder fee (`"fee"`).
  Fee,
  /// Forced liquidation settlement (`"liquidation"`).
  Liquidation,
  /// Realized trading PnL settlement (`"realizedPnl"`).
  RealizedPnl,
  /// Unrecognized wire value (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl CollateralEventKind {
  /// Returns the wire-format string representation.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Deposit => "deposit",
      Self::Withdraw => "withdraw",
      Self::Withdrawal => "withdrawal",
      Self::Transfer => "transfer",
      Self::Swap => "swap",
      Self::Funding => "funding",
      Self::Fee => "fee",
      Self::Liquidation => "liquidation",
      Self::RealizedPnl => "realizedPnl",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "deposit" => Some(Self::Deposit),
      "withdraw" => Some(Self::Withdraw),
      "withdrawal" => Some(Self::Withdrawal),
      "transfer" => Some(Self::Transfer),
      "swap" => Some(Self::Swap),
      "funding" => Some(Self::Funding),
      "fee" => Some(Self::Fee),
      "liquidation" => Some(Self::Liquidation),
      "realizedPnl" => Some(Self::RealizedPnl),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(CollateralEventKind, "a collateral event kind string");

/// RWA equity/commodity calendar session phase returned by market-calendar routes.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum CalendarSessionKind {
  /// Market open session (`"open"`).
  Open,
  /// Regular market hours (`"regular"`).
  Regular,
  /// Pre-market extended hours (`"preMarket"`).
  PreMarket,
  /// After-hours session with `afterHoursRadius` bounds (`"afterHours"`).
  AfterHours,
  /// Market closed (`"closed"`).
  Closed,
  /// Scheduled exchange holiday (`"holiday"`).
  Holiday,
  /// Continuous 24/7 crypto session (`"continuous"`).
  Continuous,
  /// Unrecognized wire value (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl CalendarSessionKind {
  /// Returns the wire-format string representation.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Open => "open",
      Self::Regular => "regular",
      Self::PreMarket => "preMarket",
      Self::AfterHours => "afterHours",
      Self::Closed => "closed",
      Self::Holiday => "holiday",
      Self::Continuous => "continuous",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(src: &str) -> Option<Self> {
    match src {
      "open" => Some(Self::Open),
      "regular" => Some(Self::Regular),
      "preMarket" => Some(Self::PreMarket),
      "afterHours" => Some(Self::AfterHours),
      "closed" => Some(Self::Closed),
      "holiday" => Some(Self::Holiday),
      "continuous" => Some(Self::Continuous),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(CalendarSessionKind, "a calendar session kind string");

/// Corporate earnings reporting session (`"amc"` or `"bmo"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum EarningsTime {
  /// After market close (`"amc"`).
  #[view(str = "amc")]
  #[cfg_attr(feature = "serde", serde(rename = "amc"))]
  Amc,
  /// Before market open (`"bmo"`).
  #[view(str = "bmo")]
  #[cfg_attr(feature = "serde", serde(rename = "bmo"))]
  Bmo,
}

impl EarningsTime {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "amc" => Ok(Self::Amc),
      "bmo" => Ok(Self::Bmo),
      _ => Err(ParseEnumError::new("EarningsTime")),
    }
  }
}

closed_str_enum_impls!(EarningsTime, ParseEnumError);

/// Bucket resolution accepted by PnL and portfolio-value time-series endpoints.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PnlResolution {
  /// 1-minute bucket (`"1m"`).
  #[view(str = "1m")]
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  M1,
  /// 5-minute bucket (`"5m"`).
  #[view(str = "5m")]
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  M5,
  /// 15-minute bucket (`"15m"`).
  #[view(str = "15m")]
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  M15,
  /// 1-hour bucket (`"1h"`).
  #[view(str = "1h")]
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  H1,
  /// 4-hour bucket (`"4h"`).
  #[view(str = "4h")]
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  H4,
  /// 1-day bucket (`"1d"`).
  #[view(str = "1d")]
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  D1,
  /// 1-week bucket (`"1w"`).
  #[view(str = "1w")]
  #[cfg_attr(feature = "serde", serde(rename = "1w"))]
  W1,
  /// 1-month bucket (`"1M"`).
  #[view(str = "1M")]
  #[cfg_attr(feature = "serde", serde(rename = "1M"))]
  Month1,
}

impl PnlResolution {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "1m" => Ok(Self::M1),
      "5m" => Ok(Self::M5),
      "15m" => Ok(Self::M15),
      "1h" => Ok(Self::H1),
      "4h" => Ok(Self::H4),
      "1d" => Ok(Self::D1),
      "1w" => Ok(Self::W1),
      "1M" => Ok(Self::Month1),
      _ => Err(ParseEnumError::new("PnlResolution")),
    }
  }
}

closed_str_enum_impls!(PnlResolution, ParseEnumError);

/// Price-validity rule inside exchange mark-price parameters (`"ignore"`, `"require"`, or
/// `"forbid"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ValidationRule {
  /// Ignore this price check (`"ignore"`).
  #[default]
  #[view(str = "ignore")]
  #[cfg_attr(feature = "serde", serde(rename = "ignore"))]
  Ignore,
  /// Require this price check to pass (`"require"`).
  #[view(str = "require")]
  #[cfg_attr(feature = "serde", serde(rename = "require"))]
  Require,
  /// Forbid the risk action when this condition triggers (`"forbid"`).
  #[view(str = "forbid")]
  #[cfg_attr(feature = "serde", serde(rename = "forbid"))]
  Forbid,
}

impl ValidationRule {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "ignore" => Ok(Self::Ignore),
      "require" => Ok(Self::Require),
      "forbid" => Ok(Self::Forbid),
      _ => Err(ParseEnumError::new("ValidationRule")),
    }
  }
}

closed_str_enum_impls!(ValidationRule, ParseEnumError);

/// Commodity / RWA market trading state (`"active"`, `"reopen"`, or `"afterHours"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CommodityMarketState {
  /// Regular external session active (`"active"`).
  #[view(str = "active")]
  #[cfg_attr(feature = "serde", serde(rename = "active"))]
  Active,
  /// Market reopening transition (`"reopen"`).
  #[view(str = "reopen")]
  #[cfg_attr(feature = "serde", serde(rename = "reopen"))]
  Reopen,
  /// After-hours internal pricing band active (`"afterHours"`).
  #[view(str = "afterHours")]
  #[cfg_attr(feature = "serde", serde(rename = "afterHours"))]
  AfterHours,
}

impl CommodityMarketState {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "active" => Ok(Self::Active),
      "reopen" => Ok(Self::Reopen),
      "afterHours" => Ok(Self::AfterHours),
      _ => Err(ParseEnumError::new("CommodityMarketState")),
    }
  }
}

closed_str_enum_impls!(CommodityMarketState, ParseEnumError);

/// Trader subaccount margin health classification.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum RiskState {
  /// Margin above initial requirement (`"healthy"`).
  #[view(str = "healthy")]
  #[cfg_attr(feature = "serde", serde(rename = "healthy"))]
  Healthy,
  /// Margin below initial requirement (`"unhealthy"`).
  #[view(str = "unhealthy")]
  #[cfg_attr(feature = "serde", serde(rename = "unhealthy"))]
  Unhealthy,
  /// Negative account equity (`"underwater"`).
  #[view(str = "underwater")]
  #[cfg_attr(feature = "serde", serde(rename = "underwater"))]
  Underwater,
  /// Zero collateral and zero open positions (`"zeroCollateralNoPositions"`).
  #[view(str = "zeroCollateralNoPositions")]
  #[cfg_attr(feature = "serde", serde(rename = "zeroCollateralNoPositions"))]
  ZeroCollateralNoPositions,
}

impl RiskState {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "healthy" => Ok(Self::Healthy),
      "unhealthy" => Ok(Self::Unhealthy),
      "underwater" => Ok(Self::Underwater),
      "zeroCollateralNoPositions" => Ok(Self::ZeroCollateralNoPositions),
      _ => Err(ParseEnumError::new("RiskState")),
    }
  }
}

closed_str_enum_impls!(RiskState, ParseEnumError);

/// Trader subaccount liquidation risk tier.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum RiskTier {
  /// Safe margin headroom (`"safe"`).
  #[view(str = "safe")]
  #[cfg_attr(feature = "serde", serde(rename = "safe"))]
  Safe,
  /// Approaching risk thresholds (`"atRisk"`).
  #[view(str = "atRisk")]
  #[cfg_attr(feature = "serde", serde(rename = "atRisk"))]
  AtRisk,
  /// Open limit orders eligible for risk cancellation (`"cancellable"`).
  #[view(str = "cancellable")]
  #[cfg_attr(feature = "serde", serde(rename = "cancellable"))]
  Cancellable,
  /// Eligible for market liquidation (`"liquidatable"`).
  #[view(str = "liquidatable")]
  #[cfg_attr(feature = "serde", serde(rename = "liquidatable"))]
  Liquidatable,
  /// Eligible for backstop liquidation (`"backstopLiquidatable"`).
  #[view(str = "backstopLiquidatable")]
  #[cfg_attr(feature = "serde", serde(rename = "backstopLiquidatable"))]
  BackstopLiquidatable,
  /// High-risk liquidation tier (`"highRisk"`).
  #[view(str = "highRisk")]
  #[cfg_attr(feature = "serde", serde(rename = "highRisk"))]
  HighRisk,
}

impl RiskTier {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "safe" => Ok(Self::Safe),
      "atRisk" => Ok(Self::AtRisk),
      "cancellable" => Ok(Self::Cancellable),
      "liquidatable" => Ok(Self::Liquidatable),
      "backstopLiquidatable" => Ok(Self::BackstopLiquidatable),
      "highRisk" => Ok(Self::HighRisk),
      _ => Err(ParseEnumError::new("RiskTier")),
    }
  }
}

closed_str_enum_impls!(RiskTier, ParseEnumError);

/// High-level trader activity state derived from on-chain capability flags.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TraderActivityState {
  /// Account not yet initialized (`"uninitialized"`).
  #[view(str = "uninitialized")]
  #[cfg_attr(feature = "serde", serde(rename = "uninitialized"))]
  Uninitialized,
  /// Inactive / cold account requiring activation for resting orders (`"cold"`).
  #[view(str = "cold")]
  #[cfg_attr(feature = "serde", serde(rename = "cold"))]
  Cold,
  /// Active trader in the active-trader buffer (`"active"`).
  #[view(str = "active")]
  #[cfg_attr(feature = "serde", serde(rename = "active"))]
  Active,
  /// Restricted to risk-reducing actions (`"reduceOnly"`).
  #[view(str = "reduceOnly")]
  #[cfg_attr(feature = "serde", serde(rename = "reduceOnly"))]
  ReduceOnly,
  /// Trading frozen (`"frozen"`).
  #[view(str = "frozen")]
  #[cfg_attr(feature = "serde", serde(rename = "frozen"))]
  Frozen,
}

impl TraderActivityState {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "uninitialized" => Ok(Self::Uninitialized),
      "cold" => Ok(Self::Cold),
      "active" => Ok(Self::Active),
      "reduceOnly" => Ok(Self::ReduceOnly),
      "frozen" => Ok(Self::Frozen),
      _ => Err(ParseEnumError::new("TraderActivityState")),
    }
  }
}

closed_str_enum_impls!(TraderActivityState, ParseEnumError);

/// Position lifecycle status (`"open"` or `"closed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PositionStatus {
  /// Position is currently open (`"open"`).
  #[view(str = "open")]
  #[cfg_attr(feature = "serde", serde(rename = "open"))]
  Open,
  /// Position is closed (`"closed"`).
  #[view(str = "closed")]
  #[cfg_attr(feature = "serde", serde(rename = "closed"))]
  Closed,
}

impl PositionStatus {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "open" => Ok(Self::Open),
      "closed" => Ok(Self::Closed),
      _ => Err(ParseEnumError::new("PositionStatus")),
    }
  }
}

closed_str_enum_impls!(PositionStatus, ParseEnumError);

/// Reason why a historical position closed.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PositionCloseReason {
  /// Traded down to flat (`"closed"`).
  #[view(str = "closed")]
  #[cfg_attr(feature = "serde", serde(rename = "closed"))]
  Closed,
  /// Flipped directly into the opposite side (`"reversed"`).
  #[view(str = "reversed")]
  #[cfg_attr(feature = "serde", serde(rename = "reversed"))]
  Reversed,
  /// Closed by liquidation (`"liquidated"`).
  #[view(str = "liquidated")]
  #[cfg_attr(feature = "serde", serde(rename = "liquidated"))]
  Liquidated,
  /// Closed by auto-deleveraging (`"adl"`).
  #[view(str = "adl")]
  #[cfg_attr(feature = "serde", serde(rename = "adl"))]
  Adl,
  /// Settled when the market closed (`"marketSettled"`).
  #[view(str = "marketSettled")]
  #[cfg_attr(feature = "serde", serde(rename = "marketSettled"))]
  MarketSettled,
  /// Closed by a take-profit trigger (`"takeProfit"`).
  #[view(str = "takeProfit")]
  #[cfg_attr(feature = "serde", serde(rename = "takeProfit"))]
  TakeProfit,
  /// Closed by a stop-loss trigger (`"stopLoss"`).
  #[view(str = "stopLoss")]
  #[cfg_attr(feature = "serde", serde(rename = "stopLoss"))]
  StopLoss,
}

impl PositionCloseReason {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "closed" => Ok(Self::Closed),
      "reversed" => Ok(Self::Reversed),
      "liquidated" => Ok(Self::Liquidated),
      "adl" => Ok(Self::Adl),
      "marketSettled" => Ok(Self::MarketSettled),
      "takeProfit" => Ok(Self::TakeProfit),
      "stopLoss" => Ok(Self::StopLoss),
      _ => Err(ParseEnumError::new("PositionCloseReason")),
    }
  }
}

closed_str_enum_impls!(PositionCloseReason, ParseEnumError);

/// Position lifecycle event discriminator (`"open"`, `"increase"`, `"reduce"`, `"close"`,
/// `"funding"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PositionEventKind {
  /// Opened the position (`"open"`).
  #[view(str = "open")]
  #[cfg_attr(feature = "serde", serde(rename = "open"))]
  Open,
  /// Increased position size (`"increase"`).
  #[view(str = "increase")]
  #[cfg_attr(feature = "serde", serde(rename = "increase"))]
  Increase,
  /// Reduced position size (`"reduce"`).
  #[view(str = "reduce")]
  #[cfg_attr(feature = "serde", serde(rename = "reduce"))]
  Reduce,
  /// Closed the position (`"close"`).
  #[view(str = "close")]
  #[cfg_attr(feature = "serde", serde(rename = "close"))]
  Close,
  /// Funding settlement event (`"funding"`).
  #[view(str = "funding")]
  #[cfg_attr(feature = "serde", serde(rename = "funding"))]
  Funding,
}

impl PositionEventKind {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "open" => Ok(Self::Open),
      "increase" => Ok(Self::Increase),
      "reduce" => Ok(Self::Reduce),
      "close" => Ok(Self::Close),
      "funding" => Ok(Self::Funding),
      _ => Err(ParseEnumError::new("PositionEventKind")),
    }
  }
}

closed_str_enum_impls!(PositionEventKind, ParseEnumError);

/// Trade action within a position's lifecycle (`"open"`, `"increase"`, `"reduce"`, `"close"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PositionTradeAction {
  /// Opened the position (`"open"`).
  #[view(str = "open")]
  #[cfg_attr(feature = "serde", serde(rename = "open"))]
  Open,
  /// Increased position size (`"increase"`).
  #[view(str = "increase")]
  #[cfg_attr(feature = "serde", serde(rename = "increase"))]
  Increase,
  /// Reduced position size (`"reduce"`).
  #[view(str = "reduce")]
  #[cfg_attr(feature = "serde", serde(rename = "reduce"))]
  Reduce,
  /// Closed the position (`"close"`).
  #[view(str = "close")]
  #[cfg_attr(feature = "serde", serde(rename = "close"))]
  Close,
}

impl PositionTradeAction {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "open" => Ok(Self::Open),
      "increase" => Ok(Self::Increase),
      "reduce" => Ok(Self::Reduce),
      "close" => Ok(Self::Close),
      _ => Err(ParseEnumError::new("PositionTradeAction")),
    }
  }
}

closed_str_enum_impls!(PositionTradeAction, ParseEnumError);

/// Execution mechanism of a trade record (`"limit"`, `"market"`, `"liquidation"`, `"adl"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TradeType {
  /// Limit order fill (`"limit"`).
  #[view(str = "limit")]
  #[cfg_attr(feature = "serde", serde(rename = "limit"))]
  Limit,
  /// Market order fill (`"market"`).
  #[view(str = "market")]
  #[cfg_attr(feature = "serde", serde(rename = "market"))]
  Market,
  /// Liquidation fill (`"liquidation"`).
  #[view(str = "liquidation")]
  #[cfg_attr(feature = "serde", serde(rename = "liquidation"))]
  Liquidation,
  /// Auto-deleveraging fill (`"adl"`).
  #[view(str = "adl")]
  #[cfg_attr(feature = "serde", serde(rename = "adl"))]
  Adl,
}

impl TradeType {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "limit" => Ok(Self::Limit),
      "market" => Ok(Self::Market),
      "liquidation" => Ok(Self::Liquidation),
      "adl" => Ok(Self::Adl),
      _ => Err(ParseEnumError::new("TradeType")),
    }
  }
}

closed_str_enum_impls!(TradeType, ParseEnumError);

/// Liquidity role in a trade (`"maker"` or `"taker"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LiquidityRole {
  /// Passive maker fill (`"maker"`).
  #[view(str = "maker")]
  #[cfg_attr(feature = "serde", serde(rename = "maker"))]
  Maker,
  /// Aggressive taker fill (`"taker"`).
  #[view(str = "taker")]
  #[cfg_attr(feature = "serde", serde(rename = "taker"))]
  Taker,
}

impl LiquidityRole {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "maker" => Ok(Self::Maker),
      "taker" => Ok(Self::Taker),
      _ => Err(ParseEnumError::new("LiquidityRole")),
    }
  }
}

closed_str_enum_impls!(LiquidityRole, ParseEnumError);

/// Sampling resolution for position history time-series endpoints.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PositionSeriesResolution {
  /// 1-minute sampling (`"1m"`).
  #[view(str = "1m")]
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  M1,
  /// 5-minute sampling (`"5m"`).
  #[view(str = "5m")]
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  M5,
  /// 15-minute sampling (`"15m"`).
  #[view(str = "15m")]
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  M15,
  /// 1-hour sampling (`"1h"`).
  #[view(str = "1h")]
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  H1,
  /// 4-hour sampling (`"4h"`).
  #[view(str = "4h")]
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  H4,
  /// 1-day sampling (`"1d"`).
  #[view(str = "1d")]
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  D1,
}

impl PositionSeriesResolution {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "1m" => Ok(Self::M1),
      "5m" => Ok(Self::M5),
      "15m" => Ok(Self::M15),
      "1h" => Ok(Self::H1),
      "4h" => Ok(Self::H4),
      "1d" => Ok(Self::D1),
      _ => Err(ParseEnumError::new("PositionSeriesResolution")),
    }
  }
}

closed_str_enum_impls!(PositionSeriesResolution, ParseEnumError);

/// Detailed liquidation event kind (`"market_order"`, `"adl"`, or `"backstop"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LiquidationKind {
  /// Market-order liquidation (`"market_order"`).
  #[view(str = "market_order")]
  #[cfg_attr(feature = "serde", serde(rename = "market_order"))]
  MarketOrder,
  /// Auto-deleveraging (`"adl"`).
  #[view(str = "adl")]
  #[cfg_attr(feature = "serde", serde(rename = "adl"))]
  Adl,
  /// Backstop liquidation (`"backstop"`).
  #[view(str = "backstop")]
  #[cfg_attr(feature = "serde", serde(rename = "backstop"))]
  Backstop,
}

impl LiquidationKind {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "market_order" => Ok(Self::MarketOrder),
      "adl" => Ok(Self::Adl),
      "backstop" => Ok(Self::Backstop),
      _ => Err(ParseEnumError::new("LiquidationKind")),
    }
  }
}

closed_str_enum_impls!(LiquidationKind, ParseEnumError);

/// High-level liquidation event category (`"market"`, `"adl"`, or `"backstop"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LiquidationType {
  /// Market liquidation (`"market"`).
  #[view(str = "market")]
  #[cfg_attr(feature = "serde", serde(rename = "market"))]
  Market,
  /// Auto-deleveraging (`"adl"`).
  #[view(str = "adl")]
  #[cfg_attr(feature = "serde", serde(rename = "adl"))]
  Adl,
  /// Backstop liquidation (`"backstop"`).
  #[view(str = "backstop")]
  #[cfg_attr(feature = "serde", serde(rename = "backstop"))]
  Backstop,
}

impl LiquidationType {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "market" => Ok(Self::Market),
      "adl" => Ok(Self::Adl),
      "backstop" => Ok(Self::Backstop),
      _ => Err(ParseEnumError::new("LiquidationType")),
    }
  }
}

closed_str_enum_impls!(LiquidationType, ParseEnumError);

/// Role played by the queried user in a liquidation, backstop, or ADL event.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LiquidationRole {
  /// Liquidated trader (`"liquidatee"`).
  #[view(str = "liquidatee")]
  #[cfg_attr(feature = "serde", serde(rename = "liquidatee"))]
  Liquidatee,
  /// Backstop-liquidated trader (`"backstop_liquidatee"`).
  #[view(str = "backstop_liquidatee")]
  #[cfg_attr(feature = "serde", serde(rename = "backstop_liquidatee"))]
  BackstopLiquidatee,
  /// Closed short side in ADL (`"adl_closed_short"`).
  #[view(str = "adl_closed_short")]
  #[cfg_attr(feature = "serde", serde(rename = "adl_closed_short"))]
  AdlClosedShort,
  /// Closed long side in ADL (`"adl_closed_long"`).
  #[view(str = "adl_closed_long")]
  #[cfg_attr(feature = "serde", serde(rename = "adl_closed_long"))]
  AdlClosedLong,
  /// Counterparty in-profit account in ADL (`"adl_in_profit"`).
  #[view(str = "adl_in_profit")]
  #[cfg_attr(feature = "serde", serde(rename = "adl_in_profit"))]
  AdlInProfit,
  /// ADL caller (`"adl_caller"`).
  #[view(str = "adl_caller")]
  #[cfg_attr(feature = "serde", serde(rename = "adl_caller"))]
  AdlCaller,
}

impl LiquidationRole {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "liquidatee" => Ok(Self::Liquidatee),
      "backstop_liquidatee" => Ok(Self::BackstopLiquidatee),
      "adl_closed_short" => Ok(Self::AdlClosedShort),
      "adl_closed_long" => Ok(Self::AdlClosedLong),
      "adl_in_profit" => Ok(Self::AdlInProfit),
      "adl_caller" => Ok(Self::AdlCaller),
      _ => Err(ParseEnumError::new("LiquidationRole")),
    }
  }
}

closed_str_enum_impls!(LiquidationRole, ParseEnumError);

/// Reason tag emitted on WebSocket `exchange` snapshot frames (`"snapshot"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ExchangeSnapshotReason {
  /// Standard full snapshot (`"snapshot"`).
  #[view(str = "snapshot")]
  #[cfg_attr(feature = "serde", serde(rename = "snapshot"))]
  Snapshot,
}

impl ExchangeSnapshotReason {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "snapshot" => Ok(Self::Snapshot),
      _ => Err(ParseEnumError::new("ExchangeSnapshotReason")),
    }
  }
}

closed_str_enum_impls!(ExchangeSnapshotReason, ParseEnumError);

/// Row-level delta change discriminator on WebSocket `traderState` deltas (`"updated"` or
/// `"closed"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TraderStateRowChangeKind {
  /// Row created or updated (`"updated"`).
  #[view(str = "updated")]
  #[cfg_attr(feature = "serde", serde(rename = "updated"))]
  Updated,
  /// Row closed or removed (`"closed"`).
  #[view(str = "closed")]
  #[cfg_attr(feature = "serde", serde(rename = "closed"))]
  Closed,
}

impl TraderStateRowChangeKind {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "updated" => Ok(Self::Updated),
      "closed" => Ok(Self::Closed),
      _ => Err(ParseEnumError::new("TraderStateRowChangeKind")),
    }
  }
}

closed_str_enum_impls!(TraderStateRowChangeKind, ParseEnumError);

/// Message discriminator inside WebSocket `traderState` frames (`"snapshot"` or `"delta"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TraderStateMessageType {
  /// Full trader-state snapshot (`"snapshot"`).
  #[view(str = "snapshot")]
  #[cfg_attr(feature = "serde", serde(rename = "snapshot"))]
  Snapshot,
  /// Incremental subaccount delta (`"delta"`).
  #[view(str = "delta")]
  #[cfg_attr(feature = "serde", serde(rename = "delta"))]
  Delta,
}

impl TraderStateMessageType {
  fn from_str_inner(s: &str) -> Result<Self, ParseEnumError> {
    match s {
      "snapshot" => Ok(Self::Snapshot),
      "delta" => Ok(Self::Delta),
      _ => Err(ParseEnumError::new("TraderStateMessageType")),
    }
  }
}

closed_str_enum_impls!(TraderStateMessageType, ParseEnumError);
