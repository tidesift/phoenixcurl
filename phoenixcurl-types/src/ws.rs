//! Phoenix Eternal WebSocket (`/v1/ws`) subscription, request, control, and push stream models.
//!
//! **Live-verified wire contract:**
//! - Client requests are tagged on `"type"` (`"subscribe"` / `"unsubscribe"`) wrapping a
//!   `"subscription"` object tagged on `"channel"`.
//! - Server control and push frames are tagged on `"channel"` (including `"subscriptionStatus"`,
//!   `"error"`, and `"candle"` for live candle updates).
//! - Custom `MapAccess` visitors handle arbitrary JSON key ordering (including payload keys
//!   arriving before `"channel"`, `"type"`, `"messageType"`, `"kind"`, or `"field"`) without using
//!   `serde(flatten)`.

// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::{boxed::Box, collections::BTreeMap};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Decimal, SlotU64, TimestampSec},
  enums::{
    CandleTimeframe, ExchangeMessageType, ExchangeSnapshotReason, MarketStatus, RunningState, Side,
    TraderStateMessageType, WsChannel, WsClientAction, WsEncoding, WsSubscriptionStatusKind,
  },
  error::ApiErrorCode,
  ids::{
    AssetId, AssetSymbol, ClientId, CollateralAssetIndex, MarketSymbol, StringSequenceNumber,
    TraderPdaIndex,
  },
  rest::{
    exchange::{
      CollateralAsset, CommodityMetadata, ExchangeFeeConfig, ExchangeFundingConfig,
      ExchangeMarkPriceParameters, ExchangeMarketSnapshot, ExchangeStateSnapshot, LeverageTier,
      MarketMetadata, SpotOraclePriceView,
    },
    market::{Candle, OrderbookLevel, TradeFill},
    trader::{
      TraderState, TraderStateDelta, TwapAccountSnapshot, TwapCompletionEvent, TwapTerminalEvent,
    },
  },
  solana::Pubkey,
};

#[cfg(feature = "serde")]
#[inline]
const fn default_ws_exchange_version() -> u16 {
  1
}

#[cfg(feature = "serde")]
#[inline]
const fn default_true() -> bool {
  true
}

#[cfg(feature = "serde")]
#[inline]
#[allow(
  clippy::trivially_copy_pass_by_ref,
  reason = "serde skip_serializing_if requires &T"
)]
const fn is_false(value: &bool) -> bool {
  !*value
}

// ============================================================================
// Client Subscriptions
// ============================================================================

/// Subscription parameters for the sequenced `exchange` WebSocket channel.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsExchangeSubscription {
  /// Optional snapshot encoding (`"json"` or `"base64+zstd"`; server defaults to `"base64+zstd"`).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  encoding: Option<WsEncoding>,
}

/// Subscription parameters for the `l2Book` WebSocket channel (`{"channel":"l2Book","coin":"SOL"}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsL2BookSubscription {
  /// Market ticker symbol (wire key `"coin"`).
  coin: MarketSymbol,
  /// Optional flag to include levels outside the execution band.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  bypass_execution_band: Option<bool>,
}

/// Subscription parameters for the `orderbook` WebSocket channel.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderbookSubscription {
  /// Market ticker symbol (accepts `"symbol"` or `"coin"`).
  #[cfg_attr(feature = "serde", serde(alias = "coin"))]
  symbol: MarketSymbol,
  /// Optional flag to include levels outside the execution band.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  bypass_execution_band: Option<bool>,
}

/// Subscription parameters for the `marketStatsV2` WebSocket channel.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStatsV2Subscription {
  /// Optional list of market symbols to filter (`None` subscribes to all active markets).
  #[view(option, default(value = None), get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  symbols: Option<ThinVec<MarketSymbol>>,
}

/// Optional market-symbol selector shared by `markPrice`, `fundingRate`, `trades`, and `market`
/// WebSocket channels.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOptionalSymbolSubscription {
  /// Optional market ticker symbol (`None` subscribes across all markets).
  ///
  /// Live `trades` subscription acknowledgements echo `"marketSymbol"`.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      alias = "marketSymbol",
      skip_serializing_if = "Option::is_none"
    )
  )]
  symbol: Option<MarketSymbol>,
}

/// Subscription parameters for the `fills` WebSocket channel (`marketSymbol?`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsFillsSubscription {
  /// Optional market symbol filter (`marketSymbol`).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, alias = "symbol", skip_serializing_if = "Option::is_none")
  )]
  market_symbol: Option<MarketSymbol>,
}

/// Subscription parameters for the `candles` WebSocket channel (`symbol`, `timeframe`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsCandlesSubscription {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Candlestick interval timeframe (for example, `"1m"`).
  timeframe: CandleTimeframe,
}

/// Trader account subscription selector shared by `traderState` and `twap` channels.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTraderSubscription {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Trader PDA derivation index (`0` default).
  trader_pda_index: TraderPdaIndex,
}

/// Channel-tagged Phoenix Eternal WebSocket subscription descriptor (`"channel"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsSubscription {
  /// Sequenced global exchange snapshot and delta stream (`"exchange"`).
  Exchange(WsExchangeSubscription),
  /// Aggregated L2 order book stream (`"l2Book"`).
  L2Book(WsL2BookSubscription),
  /// Order book stream (`"orderbook"`).
  Orderbook(WsOrderbookSubscription),
  /// All-markets mid-price stream (`"allMids"`).
  AllMids,
  /// Market statistics v2 stream (`"marketStatsV2"`).
  MarketStatsV2(WsMarketStatsV2Subscription),
  /// Spot multi-collateral statistics stream (`"spotCollateralStats"`).
  SpotCollateralStats,
  /// Mark price stream (`"markPrice"`).
  MarkPrice(WsOptionalSymbolSubscription),
  /// Funding rate stream (`"fundingRate"`).
  FundingRate(WsOptionalSymbolSubscription),
  /// Fills stream (`"fills"`).
  Fills(WsFillsSubscription),
  /// Public trades stream (`"trades"`).
  Trades(WsOptionalSymbolSubscription),
  /// Real-time OHLCV candle stream (`"candles"`).
  Candles(WsCandlesSubscription),
  /// Per-market state stream (`"market"`).
  Market(WsOptionalSymbolSubscription),
  /// Public/authenticated trader state stream (`"traderState"`).
  TraderState(WsTraderSubscription),
  /// Flicker TWAP order stream (`"twap"`).
  Twap(WsTraderSubscription),
  /// Unrecognized channel echoed by the server (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

impl WsSubscription {
  /// Returns the wire `"channel"` tag for this subscription.
  #[inline]
  pub fn channel_name(&self) -> &str {
    match self {
      Self::Exchange(_) => "exchange",
      Self::L2Book(_) => "l2Book",
      Self::Orderbook(_) => "orderbook",
      Self::AllMids => "allMids",
      Self::MarketStatsV2(_) => "marketStatsV2",
      Self::SpotCollateralStats => "spotCollateralStats",
      Self::MarkPrice(_) => "markPrice",
      Self::FundingRate(_) => "fundingRate",
      Self::Fills(_) => "fills",
      Self::Trades(_) => "trades",
      Self::Candles(_) => "candles",
      Self::Market(_) => "market",
      Self::TraderState(_) => "traderState",
      Self::Twap(_) => "twap",
      Self::Other(ch) => ch.as_str(),
    }
  }

  /// Returns the typed [`WsChannel`] discriminator for this subscription.
  #[inline]
  pub fn channel(&self) -> WsChannel {
    WsChannel::from(self.channel_name())
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::{error::Empty, utils::serde::BufferedValue};

  #[cfg(feature = "strict-serde")]
  const SUBSCRIPTION_CHANNELS: &[&str] = &[
    "exchange",
    "l2Book",
    "orderbook",
    "allMids",
    "marketStatsV2",
    "spotCollateralStats",
    "markPrice",
    "fundingRate",
    "fills",
    "trades",
    "candles",
    "market",
    "traderState",
    "twap",
  ];

  fn decode_buffered_subscription<E: DeError>(
    channel: Utf8Bytes,
    rest: Vec<(BufferedValue, BufferedValue)>,
  ) -> Result<WsSubscription, E> {
    let map = BufferedValue::Map(rest);
    match channel.as_str() {
      "exchange" => Ok(WsSubscription::Exchange(map.deserialize_into()?)),
      "l2Book" => Ok(WsSubscription::L2Book(map.deserialize_into()?)),
      "orderbook" => Ok(WsSubscription::Orderbook(map.deserialize_into()?)),
      "allMids" => {
        let _: Empty = map.deserialize_into()?;
        Ok(WsSubscription::AllMids)
      }
      "marketStatsV2" => Ok(WsSubscription::MarketStatsV2(map.deserialize_into()?)),
      "spotCollateralStats" => {
        let _: Empty = map.deserialize_into()?;
        Ok(WsSubscription::SpotCollateralStats)
      }
      "markPrice" => Ok(WsSubscription::MarkPrice(map.deserialize_into()?)),
      "fundingRate" => Ok(WsSubscription::FundingRate(map.deserialize_into()?)),
      "fills" => Ok(WsSubscription::Fills(map.deserialize_into()?)),
      "trades" => Ok(WsSubscription::Trades(map.deserialize_into()?)),
      "candles" => Ok(WsSubscription::Candles(map.deserialize_into()?)),
      "market" => Ok(WsSubscription::Market(map.deserialize_into()?)),
      "traderState" => Ok(WsSubscription::TraderState(map.deserialize_into()?)),
      "twap" => Ok(WsSubscription::Twap(map.deserialize_into()?)),
      _ => {
        #[cfg(feature = "strict-serde")]
        {
          Err(E::unknown_variant(channel.as_str(), SUBSCRIPTION_CHANNELS))
        }
        #[cfg(not(feature = "strict-serde"))]
        {
          let _ = map;
          Ok(WsSubscription::Other(channel))
        }
      }
    }
  }

  impl Serialize for WsSubscription {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      map.serialize_entry("channel", self.channel_name())?;
      match self {
        Self::Exchange(sub) => {
          if let Some(encoding) = sub.encoding() {
            map.serialize_entry("encoding", &encoding)?;
          }
        }
        Self::L2Book(sub) => {
          map.serialize_entry("coin", sub.coin())?;
          if let Some(bypass) = sub.bypass_execution_band() {
            map.serialize_entry("bypassExecutionBand", &bypass)?;
          }
        }
        Self::Orderbook(sub) => {
          map.serialize_entry("symbol", sub.symbol())?;
          if let Some(bypass) = sub.bypass_execution_band() {
            map.serialize_entry("bypassExecutionBand", &bypass)?;
          }
        }
        Self::AllMids | Self::SpotCollateralStats | Self::Other(_) => {}
        Self::MarketStatsV2(sub) => {
          if let Some(symbols) = sub.symbols() {
            map.serialize_entry("symbols", symbols)?;
          }
        }
        Self::MarkPrice(sub) | Self::FundingRate(sub) | Self::Trades(sub) | Self::Market(sub) => {
          if let Some(symbol) = sub.symbol() {
            map.serialize_entry("symbol", symbol)?;
          }
        }
        Self::Fills(sub) => {
          if let Some(market_symbol) = sub.market_symbol() {
            map.serialize_entry("marketSymbol", market_symbol)?;
          }
        }
        Self::Candles(sub) => {
          map.serialize_entry("symbol", sub.symbol())?;
          map.serialize_entry("timeframe", &sub.timeframe())?;
        }
        Self::TraderState(sub) | Self::Twap(sub) => {
          map.serialize_entry("authority", &sub.authority())?;
          map.serialize_entry("traderPdaIndex", &sub.trader_pda_index())?;
        }
      }
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for WsSubscription {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct SubscriptionVisitor;

      impl<'de> Visitor<'de> for SubscriptionVisitor {
        type Value = WsSubscription;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Phoenix WebSocket subscription object tagged by `channel`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("channel"));
          };

          if first_key.as_str() == "channel" {
            let channel: Utf8Bytes = map.next_value()?;
            return match channel.as_str() {
              "exchange" => WsExchangeSubscription::deserialize(MapAccessDeserializer::new(map))
                .map(WsSubscription::Exchange),
              "l2Book" => WsL2BookSubscription::deserialize(MapAccessDeserializer::new(map))
                .map(WsSubscription::L2Book),
              "orderbook" => WsOrderbookSubscription::deserialize(MapAccessDeserializer::new(map))
                .map(WsSubscription::Orderbook),
              "allMids" => {
                let _: Empty = Empty::deserialize(MapAccessDeserializer::new(map))?;
                Ok(WsSubscription::AllMids)
              }
              "marketStatsV2" => {
                WsMarketStatsV2Subscription::deserialize(MapAccessDeserializer::new(map))
                  .map(WsSubscription::MarketStatsV2)
              }
              "spotCollateralStats" => {
                let _: Empty = Empty::deserialize(MapAccessDeserializer::new(map))?;
                Ok(WsSubscription::SpotCollateralStats)
              }
              "markPrice" => {
                WsOptionalSymbolSubscription::deserialize(MapAccessDeserializer::new(map))
                  .map(WsSubscription::MarkPrice)
              }
              "fundingRate" => {
                WsOptionalSymbolSubscription::deserialize(MapAccessDeserializer::new(map))
                  .map(WsSubscription::FundingRate)
              }
              "fills" => WsFillsSubscription::deserialize(MapAccessDeserializer::new(map))
                .map(WsSubscription::Fills),
              "trades" => {
                WsOptionalSymbolSubscription::deserialize(MapAccessDeserializer::new(map))
                  .map(WsSubscription::Trades)
              }
              "candles" => WsCandlesSubscription::deserialize(MapAccessDeserializer::new(map))
                .map(WsSubscription::Candles),
              "market" => {
                WsOptionalSymbolSubscription::deserialize(MapAccessDeserializer::new(map))
                  .map(WsSubscription::Market)
              }
              "traderState" => WsTraderSubscription::deserialize(MapAccessDeserializer::new(map))
                .map(WsSubscription::TraderState),
              "twap" => WsTraderSubscription::deserialize(MapAccessDeserializer::new(map))
                .map(WsSubscription::Twap),
              _ => {
                #[cfg(feature = "strict-serde")]
                {
                  let _ = map;
                  Err(A::Error::unknown_variant(
                    channel.as_str(),
                    SUBSCRIPTION_CHANNELS,
                  ))
                }
                #[cfg(not(feature = "strict-serde"))]
                {
                  while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                  Ok(WsSubscription::Other(channel))
                }
              }
            };
          }

          let mut channel: Option<Utf8Bytes> = None;
          let mut rest = Vec::with_capacity(4);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            if key.as_str() == "channel" {
              if channel.is_some() {
                return Err(A::Error::duplicate_field("channel"));
              }
              channel = Some(map.next_value()?);
            } else {
              let val: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(key.into_string()), val));
            }
          }

          let channel = channel.ok_or_else(|| A::Error::missing_field("channel"))?;
          decode_buffered_subscription(channel, rest)
        }
      }

      deserializer.deserialize_map(SubscriptionVisitor)
    }
  }
};

// ============================================================================
// Client Envelope & Server Control Messages
// ============================================================================

/// Client-to-server WebSocket request envelope (`{"type":"subscribe"|"unsubscribe","subscription":{...}}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsClientMessage {
  /// Subscribe to a Phoenix WebSocket channel (`type: "subscribe"`).
  Subscribe(WsSubscription),
  /// Unsubscribe from a Phoenix WebSocket channel (`type: "unsubscribe"`).
  Unsubscribe(WsSubscription),
}

impl WsClientMessage {
  /// Constructs a `"subscribe"` client message.
  #[inline]
  pub const fn subscribe(subscription: WsSubscription) -> Self {
    Self::Subscribe(subscription)
  }

  /// Constructs an `"unsubscribe"` client message.
  #[inline]
  pub const fn unsubscribe(subscription: WsSubscription) -> Self {
    Self::Unsubscribe(subscription)
  }

  /// Returns the client action tag (`Subscribe` or `Unsubscribe`).
  #[inline]
  pub const fn action(&self) -> WsClientAction {
    match self {
      Self::Subscribe(_) => WsClientAction::Subscribe,
      Self::Unsubscribe(_) => WsClientAction::Unsubscribe,
    }
  }

  /// Borrows the enclosed [`WsSubscription`].
  #[inline]
  pub const fn subscription(&self) -> &WsSubscription {
    match self {
      Self::Subscribe(sub) | Self::Unsubscribe(sub) => sub,
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor},
    ser::SerializeMap,
  };

  impl Serialize for WsClientMessage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(Some(2))?;
      map.serialize_entry("type", &self.action())?;
      map.serialize_entry("subscription", self.subscription())?;
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for WsClientMessage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct ClientMessageVisitor;

      impl<'de> Visitor<'de> for ClientMessageVisitor {
        type Value = WsClientMessage;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Phoenix WebSocket client request object")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let mut action: Option<WsClientAction> = None;
          let mut subscription: Option<WsSubscription> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "type" => {
                if action.is_some() {
                  return Err(A::Error::duplicate_field("type"));
                }
                action = Some(map.next_value()?);
              }
              "subscription" => {
                if subscription.is_some() {
                  return Err(A::Error::duplicate_field("subscription"));
                }
                subscription = Some(map.next_value()?);
              }
              unknown => {
                #[cfg(feature = "strict-serde")]
                return Err(A::Error::unknown_field(unknown, &["type", "subscription"]));
                #[cfg(not(feature = "strict-serde"))]
                {
                  let _ = unknown;
                  let _: IgnoredAny = map.next_value()?;
                }
              }
            }
          }

          let action = action.ok_or_else(|| A::Error::missing_field("type"))?;
          let subscription = subscription.ok_or_else(|| A::Error::missing_field("subscription"))?;
          Ok(match action {
            WsClientAction::Subscribe => WsClientMessage::Subscribe(subscription),
            WsClientAction::Unsubscribe => WsClientMessage::Unsubscribe(subscription),
          })
        }
      }

      deserializer.deserialize_map(ClientMessageVisitor)
    }
  }
};

/// Server subscription acknowledgement frame (`channel: "subscriptionStatus"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSubscriptionStatusMessage {
  /// Confirmation state (`"subscribed"` or `"unsubscribed"`).
  status: WsSubscriptionStatusKind,
  /// Echoed subscription descriptor.
  subscription: WsSubscription,
  /// Optional server-assigned WebSocket client identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_id: Option<ClientId>,
}

/// Server error control frame (`channel: "error"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsErrorMessage {
  /// Human-readable server error description.
  #[view(get(const = false))]
  error: Utf8Bytes,
  /// Optional numeric HTTP/WebSocket error code (for example, `400`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  code: Option<ApiErrorCode>,
  /// Optional subscription that triggered the error.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subscription: Option<WsSubscription>,
}

// ============================================================================
// Exchange Channel (`channel: "exchange"`)
// ============================================================================

/// Compressed/encoded initial snapshot delivered on the `exchange` channel
/// (`messageType: "encodedSnapshot"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsExchangeEncodedSnapshot {
  /// Wire schema version (defaults to `1`).
  #[cfg_attr(feature = "serde", serde(default = "default_ws_exchange_version"))]
  version: u16,
  /// Quoted monotonic exchange sequence number (`"115038"`).
  sequence_number: StringSequenceNumber,
  /// Solana slot of the snapshot.
  slot: SlotU64,
  /// Optional intra-slot sequence index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_index: Option<u64>,
  /// Snapshot emission reason (`"snapshot"`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reason: Option<ExchangeSnapshotReason>,
  /// Wire compression/encoding format (`"base64+zstd"` or `"json"`).
  encoding: WsEncoding,
  /// Encoded snapshot payload string.
  #[view(get(const = false))]
  payload: Utf8Bytes,
}

/// Decoded JSON snapshot delivered on the `exchange` channel (`messageType: "snapshot"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsExchangeSnapshot {
  /// Wire schema version (defaults to `1`).
  #[cfg_attr(feature = "serde", serde(default = "default_ws_exchange_version"))]
  version: u16,
  /// Quoted monotonic exchange sequence number.
  sequence_number: StringSequenceNumber,
  /// Solana slot of the snapshot.
  slot: SlotU64,
  /// Optional intra-slot sequence index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_index: Option<u64>,
  /// Snapshot emission reason (`"snapshot"`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reason: Option<ExchangeSnapshotReason>,
  /// Exchange-level keys and operational state.
  exchange: ExchangeStateSnapshot,
  /// Active perpetual market snapshots.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  markets: ThinVec<ExchangeMarketSnapshot>,
  /// Active multi-collateral spot asset metadata.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  spot_collaterals: ThinVec<CollateralAsset>,
}

/// Percentage/basis-point risk factor transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskFactorParamUpdate {
  /// Previous risk factor percentage.
  previous: Decimal,
  /// New risk factor percentage.
  new: Decimal,
  /// Optional previous value in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  previous_bps: Option<u16>,
  /// Optional new value in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  new_bps: Option<u16>,
}

/// Boolean market parameter transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BoolParamUpdate {
  /// Previous boolean value.
  previous: bool,
  /// New boolean value.
  new: bool,
}

/// Leverage tier schedule transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LeverageTiersParamUpdate {
  /// Previous leverage tiers.
  #[view(get(const = false))]
  previous: ThinVec<LeverageTier>,
  /// New leverage tiers.
  #[view(get(const = false))]
  new: ThinVec<LeverageTier>,
}

/// Mark-price parameter transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarkPriceParametersParamUpdate {
  /// Previous mark-price parameters.
  #[view(get(const = false))]
  previous: Box<ExchangeMarkPriceParameters>,
  /// New mark-price parameters.
  #[view(get(const = false))]
  new: Box<ExchangeMarkPriceParameters>,
}

/// Base-lot cap transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BaseLotsParamUpdate {
  /// Previous cap in base lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  previous_base_lots: u64,
  /// New cap in base lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  new_base_lots: u64,
}

/// Risk tier threshold `[maintenance, backstop, high_risk]` basis-point transition payload.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskFactorsBpsParamUpdate {
  /// Previous `[maintenance, backstop, high_risk]` thresholds in basis points.
  previous_bps: [u16; 3],
  /// New `[maintenance, backstop, high_risk]` thresholds in basis points.
  new_bps: [u16; 3],
}

/// Funding parameter transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingParametersParamUpdate {
  /// Previous funding configuration.
  previous: ExchangeFundingConfig,
  /// New funding configuration.
  new: ExchangeFundingConfig,
}

/// Market fee schedule transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketFeesParamUpdate {
  /// Previous fee configuration.
  previous: ExchangeFeeConfig,
  /// New fee configuration.
  new: ExchangeFeeConfig,
}

/// Commodity metadata transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CommodityMetadataParamUpdate {
  /// Previous commodity metadata.
  #[view(get(const = false))]
  previous: Box<CommodityMetadata>,
  /// New commodity metadata.
  #[view(get(const = false))]
  new: Box<CommodityMetadata>,
}

/// Display name transition payload for [`ExchangeMarketParameterUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DisplayNameParamUpdate {
  /// Previous display name, if any.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  previous: Option<Utf8Bytes>,
  /// New display name, if any.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  new: Option<Utf8Bytes>,
}

/// Market parameter mutation nested inside [`ExchangeDeltaOp::MarketParameterUpdated`],
/// discriminated by `"kind"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum ExchangeMarketParameterUpdate {
  /// Cancel-order risk factor updated (`kind: "cancelRiskFactorUpdated"`).
  CancelRiskFactorUpdated(RiskFactorParamUpdate),
  /// Isolated-only margin mode toggled (`kind: "isolatedOnlyUpdated"`).
  IsolatedOnlyUpdated(BoolParamUpdate),
  /// Leverage tiers updated (`kind: "leverageTiersUpdated"`).
  LeverageTiersUpdated(LeverageTiersParamUpdate),
  /// Mark-price computation parameters updated (`kind: "markPriceParametersUpdated"`).
  MarkPriceParametersUpdated(MarkPriceParametersParamUpdate),
  /// Open interest cap updated (`kind: "openInterestCapUpdated"`).
  OpenInterestCapUpdated(BaseLotsParamUpdate),
  /// Maximum liquidation size updated (`kind: "maxLiquidationSizeUpdated"`).
  MaxLiquidationSizeUpdated(BaseLotsParamUpdate),
  /// Maintenance/backstop/high-risk basis points updated (`kind: "riskFactorsUpdated"`).
  RiskFactorsUpdated(RiskFactorsBpsParamUpdate),
  /// Unrealized PnL risk factor updated (`kind: "upnlRiskFactorUpdated"`).
  UpnlRiskFactorUpdated(RiskFactorParamUpdate),
  /// Withdrawal uPnL risk factor updated (`kind: "upnlRiskFactorForWithdrawalsUpdated"`).
  UpnlRiskFactorForWithdrawalsUpdated(RiskFactorParamUpdate),
  /// Funding configuration updated (`kind: "fundingParametersUpdated"`).
  FundingParametersUpdated(FundingParametersParamUpdate),
  /// Taker/maker fees updated (`kind: "marketFeesUpdated"`).
  MarketFeesUpdated(MarketFeesParamUpdate),
  /// Commodity session metadata updated (`kind: "commodityMetadataUpdated"`).
  CommodityMetadataUpdated(CommodityMetadataParamUpdate),
  /// Market display name updated (`kind: "displayNameUpdated"`).
  DisplayNameUpdated(DisplayNameParamUpdate),
  /// Unrecognized parameter update kind (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::utils::serde::{BufferedValue, serialize_display_str};

  #[cfg(feature = "strict-serde")]
  const PARAM_UPDATE_KINDS: &[&str] = &[
    "cancelRiskFactorUpdated",
    "isolatedOnlyUpdated",
    "leverageTiersUpdated",
    "markPriceParametersUpdated",
    "openInterestCapUpdated",
    "maxLiquidationSizeUpdated",
    "riskFactorsUpdated",
    "upnlRiskFactorUpdated",
    "upnlRiskFactorForWithdrawalsUpdated",
    "fundingParametersUpdated",
    "marketFeesUpdated",
    "commodityMetadataUpdated",
    "displayNameUpdated",
  ];

  struct U64Str(u64);

  impl Serialize for U64Str {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      serialize_display_str::<24, _, _>(&self.0, serializer)
    }
  }

  fn serialize_risk_factor<M: SerializeMap>(
    map: &mut M,
    v: &RiskFactorParamUpdate,
  ) -> Result<(), M::Error> {
    map.serialize_entry("previous", &v.previous())?;
    map.serialize_entry("new", &v.new())?;
    if let Some(prev) = v.previous_bps() {
      map.serialize_entry("previousBps", &prev)?;
    }
    if let Some(new) = v.new_bps() {
      map.serialize_entry("newBps", &new)?;
    }
    Ok(())
  }

  impl Serialize for ExchangeMarketParameterUpdate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      match self {
        Self::CancelRiskFactorUpdated(v) => {
          map.serialize_entry("kind", "cancelRiskFactorUpdated")?;
          serialize_risk_factor(&mut map, v)?;
        }
        Self::IsolatedOnlyUpdated(v) => {
          map.serialize_entry("kind", "isolatedOnlyUpdated")?;
          map.serialize_entry("previous", &v.previous())?;
          map.serialize_entry("new", &v.new())?;
        }
        Self::LeverageTiersUpdated(v) => {
          map.serialize_entry("kind", "leverageTiersUpdated")?;
          map.serialize_entry("previous", v.previous())?;
          map.serialize_entry("new", v.new())?;
        }
        Self::MarkPriceParametersUpdated(v) => {
          map.serialize_entry("kind", "markPriceParametersUpdated")?;
          map.serialize_entry("previous", v.previous())?;
          map.serialize_entry("new", v.new())?;
        }
        Self::OpenInterestCapUpdated(v) => {
          map.serialize_entry("kind", "openInterestCapUpdated")?;
          map.serialize_entry("previousBaseLots", &U64Str(v.previous_base_lots()))?;
          map.serialize_entry("newBaseLots", &U64Str(v.new_base_lots()))?;
        }
        Self::MaxLiquidationSizeUpdated(v) => {
          map.serialize_entry("kind", "maxLiquidationSizeUpdated")?;
          map.serialize_entry("previousBaseLots", &U64Str(v.previous_base_lots()))?;
          map.serialize_entry("newBaseLots", &U64Str(v.new_base_lots()))?;
        }
        Self::RiskFactorsUpdated(v) => {
          map.serialize_entry("kind", "riskFactorsUpdated")?;
          map.serialize_entry("previousBps", &v.previous_bps())?;
          map.serialize_entry("newBps", &v.new_bps())?;
        }
        Self::UpnlRiskFactorUpdated(v) => {
          map.serialize_entry("kind", "upnlRiskFactorUpdated")?;
          serialize_risk_factor(&mut map, v)?;
        }
        Self::UpnlRiskFactorForWithdrawalsUpdated(v) => {
          map.serialize_entry("kind", "upnlRiskFactorForWithdrawalsUpdated")?;
          serialize_risk_factor(&mut map, v)?;
        }
        Self::FundingParametersUpdated(v) => {
          map.serialize_entry("kind", "fundingParametersUpdated")?;
          map.serialize_entry("previous", &v.previous())?;
          map.serialize_entry("new", &v.new())?;
        }
        Self::MarketFeesUpdated(v) => {
          map.serialize_entry("kind", "marketFeesUpdated")?;
          map.serialize_entry("previous", &v.previous())?;
          map.serialize_entry("new", &v.new())?;
        }
        Self::CommodityMetadataUpdated(v) => {
          map.serialize_entry("kind", "commodityMetadataUpdated")?;
          map.serialize_entry("previous", v.previous())?;
          map.serialize_entry("new", v.new())?;
        }
        Self::DisplayNameUpdated(v) => {
          map.serialize_entry("kind", "displayNameUpdated")?;
          map.serialize_entry("previous", &v.previous())?;
          map.serialize_entry("new", &v.new())?;
        }
        Self::Other(k) => {
          map.serialize_entry("kind", k)?;
        }
      }
      map.end()
    }
  }

  fn decode_param_update<'de, D: Deserializer<'de>>(
    kind: Utf8Bytes,
    de: D,
  ) -> Result<ExchangeMarketParameterUpdate, D::Error> {
    match kind.as_str() {
      "cancelRiskFactorUpdated" => RiskFactorParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::CancelRiskFactorUpdated),
      "isolatedOnlyUpdated" => {
        BoolParamUpdate::deserialize(de).map(ExchangeMarketParameterUpdate::IsolatedOnlyUpdated)
      }
      "leverageTiersUpdated" => LeverageTiersParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::LeverageTiersUpdated),
      "markPriceParametersUpdated" => MarkPriceParametersParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::MarkPriceParametersUpdated),
      "openInterestCapUpdated" => BaseLotsParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::OpenInterestCapUpdated),
      "maxLiquidationSizeUpdated" => BaseLotsParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::MaxLiquidationSizeUpdated),
      "riskFactorsUpdated" => RiskFactorsBpsParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::RiskFactorsUpdated),
      "upnlRiskFactorUpdated" => RiskFactorParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::UpnlRiskFactorUpdated),
      "upnlRiskFactorForWithdrawalsUpdated" => RiskFactorParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::UpnlRiskFactorForWithdrawalsUpdated),
      "fundingParametersUpdated" => FundingParametersParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::FundingParametersUpdated),
      "marketFeesUpdated" => {
        MarketFeesParamUpdate::deserialize(de).map(ExchangeMarketParameterUpdate::MarketFeesUpdated)
      }
      "commodityMetadataUpdated" => CommodityMetadataParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::CommodityMetadataUpdated),
      "displayNameUpdated" => DisplayNameParamUpdate::deserialize(de)
        .map(ExchangeMarketParameterUpdate::DisplayNameUpdated),
      _ => {
        #[cfg(feature = "strict-serde")]
        {
          let _ = de;
          Err(D::Error::unknown_variant(kind.as_str(), PARAM_UPDATE_KINDS))
        }
        #[cfg(not(feature = "strict-serde"))]
        {
          let _ = IgnoredAny::deserialize(de)?;
          Ok(ExchangeMarketParameterUpdate::Other(kind))
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for ExchangeMarketParameterUpdate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct ParamUpdateVisitor;

      impl<'de> Visitor<'de> for ParamUpdateVisitor {
        type Value = ExchangeMarketParameterUpdate;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("an exchange market parameter update object tagged by `kind`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("kind"));
          };
          if first_key.as_str() == "kind" {
            let kind: Utf8Bytes = map.next_value()?;
            return decode_param_update(kind, MapAccessDeserializer::new(map));
          }
          let mut kind: Option<Utf8Bytes> = None;
          let mut rest = Vec::with_capacity(4);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));
          while let Some(k) = map.next_key::<Utf8Bytes>()? {
            if k.as_str() == "kind" {
              if kind.is_some() {
                return Err(A::Error::duplicate_field("kind"));
              }
              kind = Some(map.next_value()?);
            } else {
              let v: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(k.into_string()), v));
            }
          }
          let kind = kind.ok_or_else(|| A::Error::missing_field("kind"))?;
          decode_param_update(
            kind,
            serde::de::IntoDeserializer::<A::Error>::into_deserializer(BufferedValue::Map(rest)),
          )
        }
      }

      deserializer.deserialize_map(ParamUpdateVisitor)
    }
  }
};

/// Payload for [`ExchangeDeltaOp::ExchangeKeysUpdated`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeKeysUpdatedOp {
  /// Updated exchange keys and state snapshot.
  #[view(get(const = false))]
  exchange: Box<ExchangeStateSnapshot>,
}

/// Payload for [`ExchangeDeltaOp::ExchangeStatusChanged`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeStatusChangedOp {
  /// Previous raw status bitmask.
  previous_bits: u8,
  /// New raw status bitmask.
  new_bits: u8,
  /// Feature flags enabled before this change.
  #[view(get(const = false))]
  previous_features: ThinVec<Utf8Bytes>,
  /// Feature flags enabled after this change.
  #[view(get(const = false))]
  new_features: ThinVec<Utf8Bytes>,
  /// Feature flags newly enabled.
  #[view(get(const = false))]
  enabled_features: ThinVec<Utf8Bytes>,
  /// Feature flags newly disabled.
  #[view(get(const = false))]
  disabled_features: ThinVec<Utf8Bytes>,
  /// Previous operational running state.
  #[cfg_attr(feature = "serde", serde(default))]
  previous_running_state: RunningState,
  /// New operational running state.
  #[cfg_attr(feature = "serde", serde(default))]
  running_state: RunningState,
  /// Whether the exchange is active after this change.
  active: bool,
  /// Whether onboarding is invite-gated after this change.
  gated: bool,
  /// Whether withdrawals are enabled after this change.
  #[cfg_attr(feature = "serde", serde(default = "default_true"))]
  withdrawals_available: bool,
}

/// Payload for [`ExchangeDeltaOp::SpotCollateralsUpdated`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotCollateralsUpdatedOp {
  /// Complete updated spot collateral asset catalog.
  #[view(get(const = false))]
  assets: ThinVec<CollateralAsset>,
}

/// Payload for [`ExchangeDeltaOp::MarketAdded`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketAddedOp {
  /// Newly added perpetual market snapshot.
  #[view(get(const = false))]
  market: Box<ExchangeMarketSnapshot>,
}

/// Payload for [`ExchangeDeltaOp::MarketStatusChanged`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStatusChangedOp {
  /// Target market ticker symbol.
  symbol: MarketSymbol,
  /// Previous market lifecycle status.
  previous_market_status: MarketStatus,
  /// New market lifecycle status.
  new_market_status: MarketStatus,
}

/// Payload for [`ExchangeDeltaOp::MarketClosed`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketClosedOp {
  /// Target market ticker symbol.
  symbol: MarketSymbol,
  /// Previous market lifecycle status.
  previous_market_status: MarketStatus,
  /// Final settlement mark price in ticks.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  finalized_mark_price: u64,
}

/// Payload for [`ExchangeDeltaOp::MarketTombstoned`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketTombstonedOp {
  /// Target market ticker symbol.
  symbol: MarketSymbol,
  /// Previous market lifecycle status.
  previous_market_status: MarketStatus,
  /// Final market sequence number.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  final_sequence_number: u64,
  /// Final trade sequence number.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  final_trade_sequence_number: u64,
  /// Final order sequence number.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  final_order_sequence_number: u64,
}

/// Payload for [`ExchangeDeltaOp::MarketDeleted`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketDeletedOp {
  /// Deleted market ticker symbol.
  symbol: MarketSymbol,
  /// Deleted numeric asset ID.
  asset_id: AssetId,
}

/// Payload for [`ExchangeDeltaOp::MarketParameterUpdated`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketParameterUpdatedOp {
  /// Target market ticker symbol.
  symbol: MarketSymbol,
  /// Specific market parameter mutation.
  update: ExchangeMarketParameterUpdate,
}

/// Payload for [`ExchangeDeltaOp::MarketMetadataUpdated`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketMetadataUpdatedOp {
  /// Target market ticker symbol.
  symbol: MarketSymbol,
  /// Updated public market metadata (`None` when cleared).
  #[cfg_attr(feature = "serde", serde(default))]
  metadata: Option<MarketMetadata>,
}

/// Single exchange mutation operation delivered inside [`WsExchangeDelta::ops`], discriminated by
/// `"kind"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum ExchangeDeltaOp {
  /// Global exchange keys or authorities updated (`kind: "exchangeKeysUpdated"`).
  ExchangeKeysUpdated(ExchangeKeysUpdatedOp),
  /// Global exchange status bitmask or running state changed (`kind: "exchangeStatusChanged"`).
  ExchangeStatusChanged(Box<ExchangeStatusChangedOp>),
  /// Multi-collateral spot asset catalog updated (`kind: "spotCollateralsUpdated"`).
  SpotCollateralsUpdated(SpotCollateralsUpdatedOp),
  /// New perpetual market added (`kind: "marketAdded"`).
  MarketAdded(MarketAddedOp),
  /// Market lifecycle status changed (`kind: "marketStatusChanged"`).
  MarketStatusChanged(MarketStatusChangedOp),
  /// Market closed with finalized settlement price (`kind: "marketClosed"`).
  MarketClosed(MarketClosedOp),
  /// Market tombstoned with final sequence counters (`kind: "marketTombstoned"`).
  MarketTombstoned(MarketTombstonedOp),
  /// Market removed from active listing (`kind: "marketDeleted"`).
  MarketDeleted(MarketDeletedOp),
  /// Market risk, fee, funding, or metadata parameter mutated (`kind: "marketParameterUpdated"`).
  MarketParameterUpdated(Box<MarketParameterUpdatedOp>),
  /// Off-chain public market metadata updated (`kind: "marketMetadataUpdated"`).
  MarketMetadataUpdated(Box<MarketMetadataUpdatedOp>),
  /// Unrecognized exchange delta operation kind (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::utils::serde::{BufferedValue, serialize_display_str};

  #[cfg(feature = "strict-serde")]
  const DELTA_OP_KINDS: &[&str] = &[
    "exchangeKeysUpdated",
    "exchangeStatusChanged",
    "spotCollateralsUpdated",
    "marketAdded",
    "marketStatusChanged",
    "marketClosed",
    "marketTombstoned",
    "marketDeleted",
    "marketParameterUpdated",
    "marketMetadataUpdated",
  ];

  struct U64Str(u64);

  impl Serialize for U64Str {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      serialize_display_str::<24, _, _>(&self.0, serializer)
    }
  }

  impl Serialize for ExchangeDeltaOp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      match self {
        Self::ExchangeKeysUpdated(op) => {
          map.serialize_entry("kind", "exchangeKeysUpdated")?;
          map.serialize_entry("exchange", op.exchange())?;
        }
        Self::ExchangeStatusChanged(op) => {
          map.serialize_entry("kind", "exchangeStatusChanged")?;
          map.serialize_entry("previousBits", &op.previous_bits())?;
          map.serialize_entry("newBits", &op.new_bits())?;
          map.serialize_entry("previousFeatures", op.previous_features())?;
          map.serialize_entry("newFeatures", op.new_features())?;
          map.serialize_entry("enabledFeatures", op.enabled_features())?;
          map.serialize_entry("disabledFeatures", op.disabled_features())?;
          map.serialize_entry("previousRunningState", op.previous_running_state())?;
          map.serialize_entry("runningState", op.running_state())?;
          map.serialize_entry("active", &op.active())?;
          map.serialize_entry("gated", &op.gated())?;
          map.serialize_entry("withdrawalsAvailable", &op.withdrawals_available())?;
        }
        Self::SpotCollateralsUpdated(op) => {
          map.serialize_entry("kind", "spotCollateralsUpdated")?;
          map.serialize_entry("assets", op.assets())?;
        }
        Self::MarketAdded(op) => {
          map.serialize_entry("kind", "marketAdded")?;
          map.serialize_entry("market", op.market())?;
        }
        Self::MarketStatusChanged(op) => {
          map.serialize_entry("kind", "marketStatusChanged")?;
          map.serialize_entry("symbol", op.symbol())?;
          map.serialize_entry("previousMarketStatus", op.previous_market_status())?;
          map.serialize_entry("newMarketStatus", op.new_market_status())?;
        }
        Self::MarketClosed(op) => {
          map.serialize_entry("kind", "marketClosed")?;
          map.serialize_entry("symbol", op.symbol())?;
          map.serialize_entry("previousMarketStatus", op.previous_market_status())?;
          map.serialize_entry("finalizedMarkPrice", &U64Str(op.finalized_mark_price()))?;
        }
        Self::MarketTombstoned(op) => {
          map.serialize_entry("kind", "marketTombstoned")?;
          map.serialize_entry("symbol", op.symbol())?;
          map.serialize_entry("previousMarketStatus", op.previous_market_status())?;
          map.serialize_entry("finalSequenceNumber", &U64Str(op.final_sequence_number()))?;
          map.serialize_entry(
            "finalTradeSequenceNumber",
            &U64Str(op.final_trade_sequence_number()),
          )?;
          map.serialize_entry(
            "finalOrderSequenceNumber",
            &U64Str(op.final_order_sequence_number()),
          )?;
        }
        Self::MarketDeleted(op) => {
          map.serialize_entry("kind", "marketDeleted")?;
          map.serialize_entry("symbol", op.symbol())?;
          map.serialize_entry("assetId", &op.asset_id())?;
        }
        Self::MarketParameterUpdated(op) => {
          map.serialize_entry("kind", "marketParameterUpdated")?;
          map.serialize_entry("symbol", op.symbol())?;
          map.serialize_entry("update", op.update())?;
        }
        Self::MarketMetadataUpdated(op) => {
          map.serialize_entry("kind", "marketMetadataUpdated")?;
          map.serialize_entry("symbol", op.symbol())?;
          map.serialize_entry("metadata", &op.metadata())?;
        }
        Self::Other(k) => {
          map.serialize_entry("kind", k)?;
        }
      }
      map.end()
    }
  }

  fn decode_delta_op<'de, D: Deserializer<'de>>(
    kind: Utf8Bytes,
    de: D,
  ) -> Result<ExchangeDeltaOp, D::Error> {
    match kind.as_str() {
      "exchangeKeysUpdated" => {
        ExchangeKeysUpdatedOp::deserialize(de).map(ExchangeDeltaOp::ExchangeKeysUpdated)
      }
      "exchangeStatusChanged" => ExchangeStatusChangedOp::deserialize(de)
        .map(Box::new)
        .map(ExchangeDeltaOp::ExchangeStatusChanged),
      "spotCollateralsUpdated" => {
        SpotCollateralsUpdatedOp::deserialize(de).map(ExchangeDeltaOp::SpotCollateralsUpdated)
      }
      "marketAdded" => MarketAddedOp::deserialize(de).map(ExchangeDeltaOp::MarketAdded),
      "marketStatusChanged" => {
        MarketStatusChangedOp::deserialize(de).map(ExchangeDeltaOp::MarketStatusChanged)
      }
      "marketClosed" => MarketClosedOp::deserialize(de).map(ExchangeDeltaOp::MarketClosed),
      "marketTombstoned" => {
        MarketTombstonedOp::deserialize(de).map(ExchangeDeltaOp::MarketTombstoned)
      }
      "marketDeleted" => MarketDeletedOp::deserialize(de).map(ExchangeDeltaOp::MarketDeleted),
      "marketParameterUpdated" => MarketParameterUpdatedOp::deserialize(de)
        .map(Box::new)
        .map(ExchangeDeltaOp::MarketParameterUpdated),
      "marketMetadataUpdated" => MarketMetadataUpdatedOp::deserialize(de)
        .map(Box::new)
        .map(ExchangeDeltaOp::MarketMetadataUpdated),
      _ => {
        #[cfg(feature = "strict-serde")]
        {
          let _ = de;
          Err(D::Error::unknown_variant(kind.as_str(), DELTA_OP_KINDS))
        }
        #[cfg(not(feature = "strict-serde"))]
        {
          let _ = IgnoredAny::deserialize(de)?;
          Ok(ExchangeDeltaOp::Other(kind))
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for ExchangeDeltaOp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct DeltaOpVisitor;

      impl<'de> Visitor<'de> for DeltaOpVisitor {
        type Value = ExchangeDeltaOp;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("an exchange delta operation tagged by `kind`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("kind"));
          };
          if first_key.as_str() == "kind" {
            let kind: Utf8Bytes = map.next_value()?;
            return decode_delta_op(kind, MapAccessDeserializer::new(map));
          }
          let mut kind: Option<Utf8Bytes> = None;
          let mut rest = Vec::with_capacity(6);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));
          while let Some(k) = map.next_key::<Utf8Bytes>()? {
            if k.as_str() == "kind" {
              if kind.is_some() {
                return Err(A::Error::duplicate_field("kind"));
              }
              kind = Some(map.next_value()?);
            } else {
              let v: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(k.into_string()), v));
            }
          }
          let kind = kind.ok_or_else(|| A::Error::missing_field("kind"))?;
          decode_delta_op(
            kind,
            serde::de::IntoDeserializer::<A::Error>::into_deserializer(BufferedValue::Map(rest)),
          )
        }
      }

      deserializer.deserialize_map(DeltaOpVisitor)
    }
  }
};

/// Sequenced incremental delta delivered on the `exchange` channel (`messageType: "delta"`).
///
/// Clients must track contiguous `sequence_number` values and resubscribe on any gap.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsExchangeDelta {
  /// Wire schema version (defaults to `1`).
  #[cfg_attr(feature = "serde", serde(default = "default_ws_exchange_version"))]
  version: u16,
  /// Quoted monotonic exchange sequence number.
  sequence_number: StringSequenceNumber,
  /// Solana slot of this delta.
  slot: SlotU64,
  /// Intra-slot event ordering index.
  #[cfg_attr(feature = "serde", serde(default))]
  slot_index: u64,
  /// Ordered exchange configuration/state mutation operations.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  ops: ThinVec<ExchangeDeltaOp>,
}

/// Payload variants delivered on the `exchange` WebSocket channel, discriminated by
/// `"messageType"` (`"encodedSnapshot"`, `"snapshot"`, or `"delta"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsExchangeMessage {
  /// Compressed/encoded initial exchange snapshot (`messageType: "encodedSnapshot"`).
  EncodedSnapshot(WsExchangeEncodedSnapshot),
  /// Decoded JSON exchange snapshot (`messageType: "snapshot"`).
  Snapshot(Box<WsExchangeSnapshot>),
  /// Monotonically sequenced incremental exchange delta (`messageType: "delta"`).
  Delta(Box<WsExchangeDelta>),
}

impl WsExchangeMessage {
  /// Returns the [`ExchangeMessageType`] tag for this frame.
  #[inline]
  pub const fn message_type(&self) -> ExchangeMessageType {
    match self {
      Self::EncodedSnapshot(_) => ExchangeMessageType::EncodedSnapshot,
      Self::Snapshot(_) => ExchangeMessageType::Snapshot,
      Self::Delta(_) => ExchangeMessageType::Delta,
    }
  }

  /// Returns the quoted monotonic sequence number of this exchange frame.
  #[inline]
  pub fn sequence_number(&self) -> StringSequenceNumber {
    match self {
      Self::EncodedSnapshot(v) => v.sequence_number(),
      Self::Snapshot(v) => v.sequence_number(),
      Self::Delta(v) => v.sequence_number(),
    }
  }

  /// Returns the Solana slot of this exchange frame.
  #[inline]
  pub fn slot(&self) -> SlotU64 {
    match self {
      Self::EncodedSnapshot(v) => v.slot(),
      Self::Snapshot(v) => v.slot(),
      Self::Delta(v) => v.slot(),
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::utils::serde::BufferedValue;

  impl WsExchangeMessage {
    pub(super) fn serialize_fields<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
      map.serialize_entry("messageType", &self.message_type())?;
      match self {
        Self::EncodedSnapshot(v) => {
          map.serialize_entry("version", &v.version())?;
          map.serialize_entry("sequenceNumber", &v.sequence_number())?;
          map.serialize_entry("slot", &v.slot())?;
          if let Some(slot_index) = v.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
          if let Some(reason) = v.reason() {
            map.serialize_entry("reason", &reason)?;
          }
          map.serialize_entry("encoding", &v.encoding())?;
          map.serialize_entry("payload", v.payload())?;
        }
        Self::Snapshot(v) => {
          map.serialize_entry("version", &v.version())?;
          map.serialize_entry("sequenceNumber", &v.sequence_number())?;
          map.serialize_entry("slot", &v.slot())?;
          if let Some(slot_index) = v.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
          if let Some(reason) = v.reason() {
            map.serialize_entry("reason", &reason)?;
          }
          map.serialize_entry("exchange", v.exchange())?;
          map.serialize_entry("markets", v.markets())?;
          map.serialize_entry("spotCollaterals", v.spot_collaterals())?;
        }
        Self::Delta(v) => {
          map.serialize_entry("version", &v.version())?;
          map.serialize_entry("sequenceNumber", &v.sequence_number())?;
          map.serialize_entry("slot", &v.slot())?;
          map.serialize_entry("slotIndex", &v.slot_index())?;
          map.serialize_entry("ops", v.ops())?;
        }
      }
      Ok(())
    }
  }

  impl Serialize for WsExchangeMessage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      self.serialize_fields(&mut map)?;
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for WsExchangeMessage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct ExchangeMessageVisitor;

      impl<'de> Visitor<'de> for ExchangeMessageVisitor {
        type Value = WsExchangeMessage;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("an `exchange` WebSocket message tagged by `messageType`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("messageType"));
          };

          if first_key.as_str() == "messageType" {
            let msg_type: ExchangeMessageType = map.next_value()?;
            let de = MapAccessDeserializer::new(map);
            return match msg_type {
              ExchangeMessageType::EncodedSnapshot => {
                WsExchangeEncodedSnapshot::deserialize(de).map(WsExchangeMessage::EncodedSnapshot)
              }
              ExchangeMessageType::Snapshot => WsExchangeSnapshot::deserialize(de)
                .map(Box::new)
                .map(WsExchangeMessage::Snapshot),
              ExchangeMessageType::Delta => WsExchangeDelta::deserialize(de)
                .map(Box::new)
                .map(WsExchangeMessage::Delta),
            };
          }

          let mut msg_type: Option<ExchangeMessageType> = None;
          let mut rest = Vec::with_capacity(8);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            if key.as_str() == "messageType" {
              if msg_type.is_some() {
                return Err(A::Error::duplicate_field("messageType"));
              }
              msg_type = Some(map.next_value()?);
            } else {
              let val: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(key.into_string()), val));
            }
          }

          let msg_type = msg_type.ok_or_else(|| A::Error::missing_field("messageType"))?;
          let buffered = BufferedValue::Map(rest);
          match msg_type {
            ExchangeMessageType::EncodedSnapshot => Ok(WsExchangeMessage::EncodedSnapshot(
              buffered.deserialize_into()?,
            )),
            ExchangeMessageType::Snapshot => Ok(WsExchangeMessage::Snapshot(Box::new(
              buffered.deserialize_into()?,
            ))),
            ExchangeMessageType::Delta => Ok(WsExchangeMessage::Delta(Box::new(
              buffered.deserialize_into()?,
            ))),
          }
        }
      }

      deserializer.deserialize_map(ExchangeMessageVisitor)
    }
  }
};

// ============================================================================
// Orderbook & Market Data Channels
// ============================================================================

/// L2 order book update pushed on `channel: "l2Book"`.
///
/// Live frames encode `timestamp` in Unix **seconds**, integer `slot`, integer `slotIndex`, and
/// `[price, size]` numeric pairs.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsL2BookMessage {
  /// Market ticker symbol (wire key `"coin"`, also accepts `"symbol"`).
  #[cfg_attr(feature = "serde", serde(rename = "coin", alias = "symbol"))]
  symbol: MarketSymbol,
  /// Publish timestamp in Unix **seconds**.
  timestamp: TimestampSec,
  /// Solana slot encoded as an integer.
  slot: SlotU64,
  /// Optional intra-slot update sequence index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_index: Option<u64>,
  /// Bid price levels (`[price, size]` pairs).
  #[view(get(const = false))]
  bids: ThinVec<OrderbookLevel>,
  /// Ask price levels (`[price, size]` pairs).
  #[view(get(const = false))]
  asks: ThinVec<OrderbookLevel>,
  /// Whether this snapshot bypasses the commodity after-hours execution price band.
  #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
  bypass_execution_band: bool,
}

/// Nested bid/ask ladder inside [`WsOrderbookMessage`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderbookData {
  /// Bid price levels (`[price, size]` pairs).
  #[view(get(const = false))]
  bids: ThinVec<OrderbookLevel>,
  /// Ask price levels (`[price, size]` pairs).
  #[view(get(const = false))]
  asks: ThinVec<OrderbookLevel>,
  /// Optional midpoint price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid: Option<Decimal>,
}

/// Order book snapshot/update pushed on `channel: "orderbook"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrderbookMessage {
  /// Market ticker symbol (accepts `"symbol"` or `"coin"`).
  #[cfg_attr(feature = "serde", serde(alias = "coin"))]
  symbol: MarketSymbol,
  /// Nested orderbook levels and midpoint.
  orderbook: WsOrderbookData,
  /// Optional Solana slot encoded as an integer.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Optional intra-slot sequence index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_index: Option<u64>,
  /// Whether this snapshot bypasses the commodity after-hours execution price band.
  #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
  bypass_execution_band: bool,
}

impl WsOrderbookMessage {
  /// Returns the bid levels from the nested [`WsOrderbookData`].
  #[inline]
  pub fn bids(&self) -> &[OrderbookLevel] {
    self.orderbook.bids()
  }

  /// Returns the ask levels from the nested [`WsOrderbookData`].
  #[inline]
  pub fn asks(&self) -> &[OrderbookLevel] {
    self.orderbook.asks()
  }

  /// Returns the optional midpoint price from the nested [`WsOrderbookData`].
  #[inline]
  pub const fn mid(&self) -> Option<Decimal> {
    self.orderbook.mid()
  }
}

/// All-markets mid-price push (`channel: "allMids"`).
///
/// Uses an ordered `BTreeMap<MarketSymbol, Decimal>` for deterministic `no_std + alloc` parsing
/// of numeric float mid prices.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAllMidsMessage {
  /// Map from market symbol to current midpoint price.
  mids: BTreeMap<MarketSymbol, Decimal>,
  /// Optional Solana slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Optional intra-slot update index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_index: Option<u64>,
  /// Optional publish timestamp in Unix seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timestamp: Option<TimestampSec>,
}

/// Single market statistics row inside [`WsMarketStatsV2Message`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStatsV2Data {
  /// Optional cumulative funding in signed quote lots per base lot.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cumulative_funding_quote_lots_per_base_lot: Option<Utf8Bytes>,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Optional market display label.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name: Option<Utf8Bytes>,
  /// Snapshot timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Current open interest in base units.
  open_interest: Decimal,
  /// Current mark price.
  mark_price: Decimal,
  /// Optional current orderbook midpoint price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid_price: Option<Decimal>,
  /// Current oracle index price.
  oracle_price: Decimal,
  /// Optional oldest slot in the newest oracle quorum.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  oracle_price_slot: Option<SlotU64>,
  /// Optional latest slot in which `mark_price` was updated on-chain.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price_slot: Option<SlotU64>,
  /// Mark price 24 hours earlier.
  prev_day_mark_price: Decimal,
  /// Rolling 24-hour notional volume in USD.
  day_volume_usd: Decimal,
  /// Rolling 24-hour base volume.
  day_volume_base: Decimal,
  /// Current hourly funding rate.
  current_funding_rate: Decimal,
  /// 8-hour funding rate.
  eight_hour_funding_rate: Decimal,
  /// Annualized funding rate.
  annualized_funding_rate: Decimal,
}

/// Market statistics batch pushed on `channel: "marketStatsV2"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStatsV2Message {
  /// Optional canonical symbol filter echoed by the server.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  symbols: Option<ThinVec<MarketSymbol>>,
  /// Latest chain slot processed for this batch.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Optional intra-slot sequence index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_index: Option<u32>,
  /// Market statistics rows in this refresh cycle.
  #[view(get(const = false))]
  stats: ThinVec<WsMarketStatsV2Data>,
}

/// Live dynamic state for one active spot collateral asset inside [`WsSpotCollateralStatsMessage`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotCollateralStatsData {
  /// On-chain collateral asset index.
  asset_index: CollateralAssetIndex,
  /// Collateral asset ticker symbol.
  symbol: AssetSymbol,
  /// Native token decimals.
  decimals: u32,
  /// Optional linked perpetual market asset index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  perp_asset_index: Option<AssetId>,
  /// Maximum global collateral cap in native asset units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  max_global_balance: u64,
  /// Current aggregate collateral deposited in native asset units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  curr_global_balance: u64,
  /// Remaining global deposit capacity in native asset units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  remaining_global_balance: u64,
  /// Optional standalone oracle price snapshot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  oracle_price: Option<SpotOraclePriceView>,
}

/// Boolean `before`/`after` transition inside [`SpotCollateralParamChange`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BoolTransition {
  /// Value before the transition.
  before: bool,
  /// Value after the transition.
  after: bool,
}

/// Optional `u32` `before`/`after` transition inside [`SpotCollateralParamChange`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OptU32Transition {
  /// Value before the transition.
  #[cfg_attr(feature = "serde", serde(default))]
  before: Option<u32>,
  /// Value after the transition.
  #[cfg_attr(feature = "serde", serde(default))]
  after: Option<u32>,
}

/// `u32` `before`/`after` transition inside [`SpotCollateralParamChange`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct U32Transition {
  /// Value before the transition.
  before: u32,
  /// Value after the transition.
  after: u32,
}

/// `u64` `before`/`after` transition (`JsSafeU64` wire contract) inside
/// [`SpotCollateralParamChange`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct U64Transition {
  /// Value before the transition.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  before: u64,
  /// Value after the transition.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  after: u64,
}

/// Optional `u64` `before`/`after` transition (`JsSafeU64` wire contract) inside
/// [`SpotCollateralParamChange`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OptU64Transition {
  /// Value before the transition.
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde::opt_u64_str_or_num")
  )]
  before: Option<u64>,
  /// Value after the transition.
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde::opt_u64_str_or_num")
  )]
  after: Option<u64>,
}

/// Optional `u8` `before`/`after` transition inside [`SpotCollateralParamChange`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OptU8Transition {
  /// Value before the transition.
  #[cfg_attr(feature = "serde", serde(default))]
  before: Option<u8>,
  /// Value after the transition.
  #[cfg_attr(feature = "serde", serde(default))]
  after: Option<u8>,
}

/// Optional `i8` `before`/`after` transition inside [`SpotCollateralParamChange`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OptI8Transition {
  /// Value before the transition.
  #[cfg_attr(feature = "serde", serde(default))]
  before: Option<i8>,
  /// Value after the transition.
  #[cfg_attr(feature = "serde", serde(default))]
  after: Option<i8>,
}

/// Spot collateral parameter transition entry inside [`SpotCollateralParamsChangedEvent`],
/// discriminated by `"field"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum SpotCollateralParamChange {
  /// Active flag changed (`field: "isActive"`).
  IsActive(BoolTransition),
  /// Linked perp asset index changed (`field: "perpAssetIndex"`).
  PerpAssetIndex(OptU32Transition),
  /// Per-trader balance cap changed (`field: "maxPerTraderBalance"`).
  MaxPerTraderBalance(U64Transition),
  /// Global balance cap changed (`field: "maxGlobalBalance"`).
  MaxGlobalBalance(U64Transition),
  /// Minimum margin discount changed (`field: "minMarginDiscountBps"`).
  MinMarginDiscountBps(U32Transition),
  /// Maximum margin discount changed (`field: "maxMarginDiscountBps"`).
  MaxMarginDiscountBps(U32Transition),
  /// Maximum liquidation discount changed (`field: "maxLiquidationDiscountBps"`).
  MaxLiquidationDiscountBps(U32Transition),
  /// Minimum liquidation slippage changed (`field: "minLiquidationSlippageBps"`).
  MinLiquidationSlippageBps(U32Transition),
  /// Maximum liquidation size changed (`field: "maxLiquidationSize"`).
  MaxLiquidationSize(U64Transition),
  /// Oracle staleness threshold changed (`field: "staleThresholdSlots"`).
  StaleThresholdSlots(OptU64Transition),
  /// Oracle hard-stale multiplier changed (`field: "hardStaleMultiplier"`).
  HardStaleMultiplier(OptU8Transition),
  /// Synthetic oracle tick size changed (`field: "tickSize"`).
  TickSize(OptU64Transition),
  /// Synthetic oracle base-lot decimals changed (`field: "baseLotDecimals"`).
  BaseLotDecimals(OptI8Transition),
  /// Unrecognized parameter field (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::utils::serde::{BufferedValue, serialize_display_str};

  #[cfg(feature = "strict-serde")]
  const PARAM_FIELDS: &[&str] = &[
    "isActive",
    "perpAssetIndex",
    "maxPerTraderBalance",
    "maxGlobalBalance",
    "minMarginDiscountBps",
    "maxMarginDiscountBps",
    "maxLiquidationDiscountBps",
    "minLiquidationSlippageBps",
    "maxLiquidationSize",
    "staleThresholdSlots",
    "hardStaleMultiplier",
    "tickSize",
    "baseLotDecimals",
  ];

  struct U64Str(u64);

  impl Serialize for U64Str {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      serialize_display_str::<24, _, _>(&self.0, serializer)
    }
  }

  struct OptU64Str(Option<u64>);

  impl Serialize for OptU64Str {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      match self.0 {
        Some(v) => serialize_display_str::<24, _, _>(&v, serializer),
        None => serializer.serialize_none(),
      }
    }
  }

  impl Serialize for SpotCollateralParamChange {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      match self {
        Self::IsActive(v) => {
          map.serialize_entry("field", "isActive")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::PerpAssetIndex(v) => {
          map.serialize_entry("field", "perpAssetIndex")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::MaxPerTraderBalance(v) => {
          map.serialize_entry("field", "maxPerTraderBalance")?;
          map.serialize_entry("before", &U64Str(v.before()))?;
          map.serialize_entry("after", &U64Str(v.after()))?;
        }
        Self::MaxGlobalBalance(v) => {
          map.serialize_entry("field", "maxGlobalBalance")?;
          map.serialize_entry("before", &U64Str(v.before()))?;
          map.serialize_entry("after", &U64Str(v.after()))?;
        }
        Self::MinMarginDiscountBps(v) => {
          map.serialize_entry("field", "minMarginDiscountBps")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::MaxMarginDiscountBps(v) => {
          map.serialize_entry("field", "maxMarginDiscountBps")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::MaxLiquidationDiscountBps(v) => {
          map.serialize_entry("field", "maxLiquidationDiscountBps")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::MinLiquidationSlippageBps(v) => {
          map.serialize_entry("field", "minLiquidationSlippageBps")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::MaxLiquidationSize(v) => {
          map.serialize_entry("field", "maxLiquidationSize")?;
          map.serialize_entry("before", &U64Str(v.before()))?;
          map.serialize_entry("after", &U64Str(v.after()))?;
        }
        Self::StaleThresholdSlots(v) => {
          map.serialize_entry("field", "staleThresholdSlots")?;
          map.serialize_entry("before", &OptU64Str(v.before()))?;
          map.serialize_entry("after", &OptU64Str(v.after()))?;
        }
        Self::HardStaleMultiplier(v) => {
          map.serialize_entry("field", "hardStaleMultiplier")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::TickSize(v) => {
          map.serialize_entry("field", "tickSize")?;
          map.serialize_entry("before", &OptU64Str(v.before()))?;
          map.serialize_entry("after", &OptU64Str(v.after()))?;
        }
        Self::BaseLotDecimals(v) => {
          map.serialize_entry("field", "baseLotDecimals")?;
          map.serialize_entry("before", &v.before())?;
          map.serialize_entry("after", &v.after())?;
        }
        Self::Other(f) => {
          map.serialize_entry("field", f)?;
        }
      }
      map.end()
    }
  }

  fn decode_param_change<'de, D: Deserializer<'de>>(
    field: Utf8Bytes,
    de: D,
  ) -> Result<SpotCollateralParamChange, D::Error> {
    match field.as_str() {
      "isActive" => BoolTransition::deserialize(de).map(SpotCollateralParamChange::IsActive),
      "perpAssetIndex" => {
        OptU32Transition::deserialize(de).map(SpotCollateralParamChange::PerpAssetIndex)
      }
      "maxPerTraderBalance" => {
        U64Transition::deserialize(de).map(SpotCollateralParamChange::MaxPerTraderBalance)
      }
      "maxGlobalBalance" => {
        U64Transition::deserialize(de).map(SpotCollateralParamChange::MaxGlobalBalance)
      }
      "minMarginDiscountBps" => {
        U32Transition::deserialize(de).map(SpotCollateralParamChange::MinMarginDiscountBps)
      }
      "maxMarginDiscountBps" => {
        U32Transition::deserialize(de).map(SpotCollateralParamChange::MaxMarginDiscountBps)
      }
      "maxLiquidationDiscountBps" => {
        U32Transition::deserialize(de).map(SpotCollateralParamChange::MaxLiquidationDiscountBps)
      }
      "minLiquidationSlippageBps" => {
        U32Transition::deserialize(de).map(SpotCollateralParamChange::MinLiquidationSlippageBps)
      }
      "maxLiquidationSize" => {
        U64Transition::deserialize(de).map(SpotCollateralParamChange::MaxLiquidationSize)
      }
      "staleThresholdSlots" => {
        OptU64Transition::deserialize(de).map(SpotCollateralParamChange::StaleThresholdSlots)
      }
      "hardStaleMultiplier" => {
        OptU8Transition::deserialize(de).map(SpotCollateralParamChange::HardStaleMultiplier)
      }
      "tickSize" => OptU64Transition::deserialize(de).map(SpotCollateralParamChange::TickSize),
      "baseLotDecimals" => {
        OptI8Transition::deserialize(de).map(SpotCollateralParamChange::BaseLotDecimals)
      }
      _ => {
        #[cfg(feature = "strict-serde")]
        {
          let _ = de;
          Err(D::Error::unknown_variant(field.as_str(), PARAM_FIELDS))
        }
        #[cfg(not(feature = "strict-serde"))]
        {
          let _ = IgnoredAny::deserialize(de)?;
          Ok(SpotCollateralParamChange::Other(field))
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for SpotCollateralParamChange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct ParamChangeVisitor;

      impl<'de> Visitor<'de> for ParamChangeVisitor {
        type Value = SpotCollateralParamChange;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a spot collateral parameter change tagged by `field`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("field"));
          };
          if first_key.as_str() == "field" {
            let field: Utf8Bytes = map.next_value()?;
            return decode_param_change(field, MapAccessDeserializer::new(map));
          }
          let mut field: Option<Utf8Bytes> = None;
          let mut rest = Vec::with_capacity(3);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));
          while let Some(k) = map.next_key::<Utf8Bytes>()? {
            if k.as_str() == "field" {
              if field.is_some() {
                return Err(A::Error::duplicate_field("field"));
              }
              field = Some(map.next_value()?);
            } else {
              let v: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(k.into_string()), v));
            }
          }
          let field = field.ok_or_else(|| A::Error::missing_field("field"))?;
          decode_param_change(
            field,
            serde::de::IntoDeserializer::<A::Error>::into_deserializer(BufferedValue::Map(rest)),
          )
        }
      }

      deserializer.deserialize_map(ParamChangeVisitor)
    }
  }
};

/// Payload for [`SpotCollateralStatsEvent::AssetAdded`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotCollateralAssetAddedEvent {
  /// On-chain collateral asset index.
  asset_index: CollateralAssetIndex,
  /// Collateral asset ticker symbol.
  symbol: AssetSymbol,
  /// Solana slot of the event.
  slot: SlotU64,
  /// Intra-slot sequence index.
  slot_index: u32,
}

/// Payload for [`SpotCollateralStatsEvent::ParamsChanged`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotCollateralParamsChangedEvent {
  /// On-chain collateral asset index.
  asset_index: CollateralAssetIndex,
  /// Collateral asset ticker symbol.
  symbol: AssetSymbol,
  /// Solana slot of the event.
  slot: SlotU64,
  /// Intra-slot sequence index.
  slot_index: u32,
  /// Individual parameter transitions observed in this slot.
  #[view(get(const = false))]
  changes: ThinVec<SpotCollateralParamChange>,
}

/// Lifecycle or parameter-change event attached to [`WsSpotCollateralStatsMessage::events`],
/// discriminated by `"kind"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum SpotCollateralStatsEvent {
  /// New collateral asset added (`kind: "assetAdded"`).
  AssetAdded(SpotCollateralAssetAddedEvent),
  /// Collateral asset parameters changed (`kind: "paramsChanged"`).
  ParamsChanged(SpotCollateralParamsChangedEvent),
  /// Unrecognized event kind (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::utils::serde::BufferedValue;

  #[cfg(feature = "strict-serde")]
  const EVENT_KINDS: &[&str] = &["assetAdded", "paramsChanged"];

  impl Serialize for SpotCollateralStatsEvent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      match self {
        Self::AssetAdded(e) => {
          map.serialize_entry("kind", "assetAdded")?;
          map.serialize_entry("assetIndex", &e.asset_index())?;
          map.serialize_entry("symbol", e.symbol())?;
          map.serialize_entry("slot", &e.slot())?;
          map.serialize_entry("slotIndex", &e.slot_index())?;
        }
        Self::ParamsChanged(e) => {
          map.serialize_entry("kind", "paramsChanged")?;
          map.serialize_entry("assetIndex", &e.asset_index())?;
          map.serialize_entry("symbol", e.symbol())?;
          map.serialize_entry("slot", &e.slot())?;
          map.serialize_entry("slotIndex", &e.slot_index())?;
          map.serialize_entry("changes", e.changes())?;
        }
        Self::Other(k) => {
          map.serialize_entry("kind", k)?;
        }
      }
      map.end()
    }
  }

  fn decode_event<'de, D: Deserializer<'de>>(
    kind: Utf8Bytes,
    de: D,
  ) -> Result<SpotCollateralStatsEvent, D::Error> {
    match kind.as_str() {
      "assetAdded" => {
        SpotCollateralAssetAddedEvent::deserialize(de).map(SpotCollateralStatsEvent::AssetAdded)
      }
      "paramsChanged" => SpotCollateralParamsChangedEvent::deserialize(de)
        .map(SpotCollateralStatsEvent::ParamsChanged),
      _ => {
        #[cfg(feature = "strict-serde")]
        {
          let _ = de;
          Err(D::Error::unknown_variant(kind.as_str(), EVENT_KINDS))
        }
        #[cfg(not(feature = "strict-serde"))]
        {
          let _ = IgnoredAny::deserialize(de)?;
          Ok(SpotCollateralStatsEvent::Other(kind))
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for SpotCollateralStatsEvent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct EventVisitor;

      impl<'de> Visitor<'de> for EventVisitor {
        type Value = SpotCollateralStatsEvent;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a spot collateral stats event tagged by `kind`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("kind"));
          };
          if first_key.as_str() == "kind" {
            let kind: Utf8Bytes = map.next_value()?;
            return decode_event(kind, MapAccessDeserializer::new(map));
          }
          let mut kind: Option<Utf8Bytes> = None;
          let mut rest = Vec::with_capacity(5);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));
          while let Some(k) = map.next_key::<Utf8Bytes>()? {
            if k.as_str() == "kind" {
              if kind.is_some() {
                return Err(A::Error::duplicate_field("kind"));
              }
              kind = Some(map.next_value()?);
            } else {
              let v: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(k.into_string()), v));
            }
          }
          let kind = kind.ok_or_else(|| A::Error::missing_field("kind"))?;
          decode_event(
            kind,
            serde::de::IntoDeserializer::<A::Error>::into_deserializer(BufferedValue::Map(rest)),
          )
        }
      }

      deserializer.deserialize_map(EventVisitor)
    }
  }
};

/// Multi-collateral spot stats push (`channel: "spotCollateralStats"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotCollateralStatsMessage {
  /// Solana slot encoded as an integer.
  slot: SlotU64,
  /// Intra-slot sequence index.
  #[cfg_attr(feature = "serde", serde(default))]
  slot_index: u32,
  /// Multi-collateral asset snapshots.
  #[view(get(const = false))]
  assets: ThinVec<WsSpotCollateralStatsData>,
  /// Optional lifecycle or parameter-change events observed in this tick.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  events: Option<ThinVec<SpotCollateralStatsEvent>>,
}

/// Mark price push (`channel: "markPrice"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarkPriceMessage {
  /// Solana slot encoded as an integer.
  slot: SlotU64,
  /// Intra-slot sequence index.
  #[cfg_attr(feature = "serde", serde(default))]
  slot_index: u32,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current mark price.
  mark_price: Decimal,
}

/// Funding rate push (`channel: "fundingRate"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsFundingRateMessage {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current hourly funding rate (wire key `"funding"`, also accepts `"fundingRate"`).
  #[cfg_attr(feature = "serde", serde(alias = "fundingRate"))]
  funding: Decimal,
}

impl WsFundingRateMessage {
  /// Alias for [`Self::funding`].
  #[inline]
  pub const fn funding_rate(&self) -> Decimal {
    self.funding
  }
}

/// Market fills push (`channel: "fills"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsFillsMessage {
  /// Optional market ticker symbol (wire key `"symbol"`, also accepts `"marketSymbol"`).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      alias = "marketSymbol",
      skip_serializing_if = "Option::is_none"
    )
  )]
  symbol: Option<MarketSymbol>,
  /// Executed fill records.
  #[view(get(const = false))]
  fills: ThinVec<TradeFill>,
}

/// Individual trade event pushed on `channel: "trades"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTradeEvent {
  /// Solana slot of the trade (`JsSafeU64`).
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  slot: u64,
  /// Intra-slot sequence index.
  slot_index: u32,
  /// Execution timestamp in Unix seconds (quoted integer string on live wire).
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::i64_str_or_num"))]
  timestamp: i64,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Taker wallet authority public key.
  taker: Pubkey,
  /// Monotonic trade sequence number (`JsSafeU64`).
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  trade_sequence_number: u64,
  /// Taker order side (`"bid"` or `"ask"`).
  side: Side,
  /// Filled base lots (`JsSafeU64`).
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  base_lots_filled: u64,
  /// Filled quote lots (`JsSafeU64`).
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  quote_lots_filled: u64,
  /// Taker fee in quote lots (`JsSafeU64`).
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  fee_in_quote_lots: u64,
  /// Human-readable filled base quantity.
  base_amount: Decimal,
  /// Human-readable filled quote notional.
  quote_amount: Decimal,
  /// Number of individual fills aggregated into this trade event.
  num_fills: u32,
}

/// Public trades push (`channel: "trades"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTradesMessage {
  /// Optional market ticker symbol.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  symbol: Option<MarketSymbol>,
  /// Public trade events.
  #[view(get(const = false))]
  trades: ThinVec<WsTradeEvent>,
}

/// Real-time OHLCV candlestick push (`channel: "candle"` / `"candles"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsCandleMessage {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Candle timeframe bucket.
  timeframe: CandleTimeframe,
  /// Updated OHLCV bar.
  candle: Candle,
}

/// Per-market real-time pricing and statistics push (`channel: "market"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketMessage {
  /// Optional cumulative funding in signed quote lots per base lot.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      rename = "cumulativeFundingQuoteLotsPerBaseLot",
      skip_serializing_if = "Option::is_none"
    )
  )]
  cumulative_funding_quote_lots_per_base_lot: Option<Utf8Bytes>,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current open interest in base units.
  #[cfg_attr(feature = "serde", serde(rename = "openInterest"))]
  open_interest: Decimal,
  /// Current mark price (`markPx`).
  #[cfg_attr(feature = "serde", serde(rename = "markPx"))]
  mark_price: Decimal,
  /// Optional current orderbook midpoint price (`midPx`).
  #[cfg_attr(
    feature = "serde",
    serde(rename = "midPx", default, skip_serializing_if = "Option::is_none")
  )]
  mid_price: Option<Decimal>,
  /// Current oracle index price (`oraclePx`).
  #[cfg_attr(feature = "serde", serde(rename = "oraclePx"))]
  oracle_price: Decimal,
  /// Mark price 24 hours earlier (`prevDayPx`).
  #[cfg_attr(feature = "serde", serde(rename = "prevDayPx"))]
  prev_day_mark_price: Decimal,
  /// Rolling 24-hour notional trading volume in USD (`dayNtlVlm`).
  #[cfg_attr(feature = "serde", serde(rename = "dayNtlVlm"))]
  day_volume_usd: Decimal,
  /// Current hourly funding rate (`funding`).
  #[cfg_attr(feature = "serde", serde(rename = "funding"))]
  funding_rate: Decimal,
}

// ============================================================================
// Trader State & TWAP Channels
// ============================================================================

/// Payload variant inside [`WsTraderStateMessage`], discriminated by `"messageType"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsTraderStatePayload {
  /// Full trader PDA snapshot (`messageType: "snapshot"`).
  Snapshot(Box<TraderState>),
  /// Row-level subaccount deltas (`messageType: "delta"`).
  Delta(TraderStateDelta),
}

/// Trader subaccount state push (`channel: "traderState"`).
///
/// The wire envelope carries flat `authority`, `traderPdaIndex`, `slot`, optional `slotIndex`,
/// and `messageType` alongside either the snapshot fields ([`TraderState`]) or delta fields
/// ([`TraderStateDelta`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct WsTraderStateMessage {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Trader PDA index.
  trader_pda_index: TraderPdaIndex,
  /// Solana slot of the snapshot or delta.
  slot: SlotU64,
  /// Optional intra-slot sequence index.
  slot_index: Option<u32>,
  /// Snapshot or delta payload.
  payload: WsTraderStatePayload,
}

impl WsTraderStateMessage {
  /// Returns the [`TraderStateMessageType`] discriminator (`Snapshot` or `Delta`).
  #[inline]
  pub const fn message_type(&self) -> TraderStateMessageType {
    match &self.payload {
      WsTraderStatePayload::Snapshot(_) => TraderStateMessageType::Snapshot,
      WsTraderStatePayload::Delta(_) => TraderStateMessageType::Delta,
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor},
    ser::SerializeMap,
  };

  use crate::utils::serde::BufferedValue;

  impl WsTraderStateMessage {
    pub(super) fn serialize_fields<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
      map.serialize_entry("authority", &self.authority)?;
      map.serialize_entry("traderPdaIndex", &self.trader_pda_index)?;
      map.serialize_entry("slot", &self.slot)?;
      if let Some(slot_index) = self.slot_index {
        map.serialize_entry("slotIndex", &slot_index)?;
      }
      map.serialize_entry("messageType", &self.message_type())?;
      match &self.payload {
        WsTraderStatePayload::Snapshot(snap) => {
          map.serialize_entry("version", &snap.version())?;
          map.serialize_entry("capabilities", snap.capabilities())?;
          map.serialize_entry(
            "makerFeeOverrideMultiplier",
            &snap.maker_fee_override_multiplier(),
          )?;
          map.serialize_entry(
            "takerFeeOverrideMultiplier",
            &snap.taker_fee_override_multiplier(),
          )?;
          map.serialize_entry("subaccounts", snap.subaccounts())?;
        }
        WsTraderStatePayload::Delta(delta) => {
          map.serialize_entry("deltas", delta.deltas())?;
        }
      }
      Ok(())
    }
  }

  impl Serialize for WsTraderStateMessage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      self.serialize_fields(&mut map)?;
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for WsTraderStateMessage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct TraderStateVisitor;

      impl<'de> Visitor<'de> for TraderStateVisitor {
        type Value = WsTraderStateMessage;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a `traderState` WebSocket message tagged by `messageType`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let mut authority: Option<Pubkey> = None;
          let mut trader_pda_index: Option<TraderPdaIndex> = None;
          let mut slot: Option<SlotU64> = None;
          let mut slot_index: Option<Option<u32>> = None;
          let mut message_type: Option<TraderStateMessageType> = None;
          let mut rest = Vec::with_capacity(8);

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "authority" => {
                if authority.is_some() {
                  return Err(A::Error::duplicate_field("authority"));
                }
                authority = Some(map.next_value()?);
              }
              "traderPdaIndex" => {
                if trader_pda_index.is_some() {
                  return Err(A::Error::duplicate_field("traderPdaIndex"));
                }
                trader_pda_index = Some(map.next_value()?);
              }
              "slot" => {
                if slot.is_some() {
                  return Err(A::Error::duplicate_field("slot"));
                }
                slot = Some(map.next_value()?);
              }
              "slotIndex" => {
                if slot_index.is_some() {
                  return Err(A::Error::duplicate_field("slotIndex"));
                }
                slot_index = Some(map.next_value()?);
              }
              "messageType" => {
                if message_type.is_some() {
                  return Err(A::Error::duplicate_field("messageType"));
                }
                message_type = Some(map.next_value()?);
              }
              _ => {
                let val: BufferedValue = map.next_value()?;
                rest.push((BufferedValue::Str(key.into_string()), val));
              }
            }
          }

          let authority = authority.ok_or_else(|| A::Error::missing_field("authority"))?;
          let trader_pda_index =
            trader_pda_index.ok_or_else(|| A::Error::missing_field("traderPdaIndex"))?;
          let slot = slot.ok_or_else(|| A::Error::missing_field("slot"))?;
          let message_type = message_type.ok_or_else(|| A::Error::missing_field("messageType"))?;
          let buffered = BufferedValue::Map(rest);
          let payload = match message_type {
            TraderStateMessageType::Snapshot => {
              WsTraderStatePayload::Snapshot(Box::new(buffered.deserialize_into()?))
            }
            TraderStateMessageType::Delta => {
              WsTraderStatePayload::Delta(buffered.deserialize_into()?)
            }
          };

          Ok(WsTraderStateMessage {
            authority,
            trader_pda_index,
            slot,
            slot_index: slot_index.flatten(),
            payload,
          })
        }
      }

      deserializer.deserialize_map(TraderStateVisitor)
    }
  }
};

/// Flicker TWAP order state push (`channel: "twap"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTwapMessage {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Trader PDA index.
  trader_pda_index: TraderPdaIndex,
  /// Solana slot of the snapshot.
  slot: SlotU64,
  /// Active TWAP account snapshots for this trader PDA.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  accounts: ThinVec<TwapAccountSnapshot>,
  /// Optional terminal error events observed for TWAP orders.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "ThinVec::is_empty")
  )]
  terminal_events: ThinVec<TwapTerminalEvent>,
  /// Optional live completion events emitted after the final child executes.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "ThinVec::is_empty")
  )]
  completed_events: ThinVec<TwapCompletionEvent>,
}

// ============================================================================
// Top-Level Server Frame Envelope
// ============================================================================

/// Top-level server-to-client WebSocket frame on `wss://perp-api.phoenix.trade/v1/ws`,
/// discriminated on `"channel"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsServerMessage {
  /// Subscription lifecycle confirmation (`channel: "subscriptionStatus"`).
  SubscriptionStatus(Box<WsSubscriptionStatusMessage>),
  /// Sequenced exchange snapshot, encoded snapshot, or delta (`channel: "exchange"`).
  Exchange(Box<WsExchangeMessage>),
  /// Aggregated L2 order book update (`channel: "l2Book"`).
  L2Book(Box<WsL2BookMessage>),
  /// Order book snapshot/update (`channel: "orderbook"`).
  Orderbook(Box<WsOrderbookMessage>),
  /// All-markets mid-price map (`channel: "allMids"`).
  AllMids(WsAllMidsMessage),
  /// Market statistics v2 batch (`channel: "marketStatsV2"`).
  MarketStatsV2(WsMarketStatsV2Message),
  /// Multi-collateral spot stats (`channel: "spotCollateralStats"`).
  SpotCollateralStats(WsSpotCollateralStatsMessage),
  /// Mark price update (`channel: "markPrice"`).
  MarkPrice(Box<WsMarkPriceMessage>),
  /// Funding rate update (`channel: "fundingRate"`).
  FundingRate(Box<WsFundingRateMessage>),
  /// Market fills update (`channel: "fills"`).
  Fills(WsFillsMessage),
  /// Public trades update (`channel: "trades"`).
  Trades(WsTradesMessage),
  /// Real-time OHLCV candle update (`channel: "candle"` / `"candles"`).
  Candles(Box<WsCandleMessage>),
  /// Market real-time stats update (`channel: "market"`).
  Market(Box<WsMarketMessage>),
  /// Trader subaccount state update (`channel: "traderState"`).
  TraderState(Box<WsTraderStateMessage>),
  /// Flicker TWAP order update (`channel: "twap"`).
  Twap(WsTwapMessage),
  /// Server error control frame (`channel: "error"`).
  Error(Box<WsErrorMessage>),
  /// Unrecognized channel name (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

impl WsServerMessage {
  /// Returns the wire `"channel"` tag for this server frame.
  #[inline]
  pub fn channel_name(&self) -> &str {
    match self {
      Self::SubscriptionStatus(_) => "subscriptionStatus",
      Self::Exchange(_) => "exchange",
      Self::L2Book(_) => "l2Book",
      Self::Orderbook(_) => "orderbook",
      Self::AllMids(_) => "allMids",
      Self::MarketStatsV2(_) => "marketStatsV2",
      Self::SpotCollateralStats(_) => "spotCollateralStats",
      Self::MarkPrice(_) => "markPrice",
      Self::FundingRate(_) => "fundingRate",
      Self::Fills(_) => "fills",
      Self::Trades(_) => "trades",
      Self::Candles(_) => "candle",
      Self::Market(_) => "market",
      Self::TraderState(_) => "traderState",
      Self::Twap(_) => "twap",
      Self::Error(_) => "error",
      Self::Other(ch) => ch.as_str(),
    }
  }

  /// Returns the typed [`WsChannel`] discriminator for this frame.
  #[inline]
  pub fn channel(&self) -> WsChannel {
    WsChannel::from(self.channel_name())
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::utils::serde::BufferedValue;

  #[cfg(feature = "strict-serde")]
  const SERVER_CHANNELS: &[&str] = &[
    "subscriptionStatus",
    "exchange",
    "l2Book",
    "orderbook",
    "allMids",
    "marketStatsV2",
    "spotCollateralStats",
    "markPrice",
    "fundingRate",
    "fills",
    "trades",
    "candle",
    "candles",
    "market",
    "traderState",
    "twap",
    "error",
  ];

  fn decode_buffered_server_message<E: DeError>(
    channel: Utf8Bytes,
    rest: Vec<(BufferedValue, BufferedValue)>,
  ) -> Result<WsServerMessage, E> {
    let map = BufferedValue::Map(rest);
    match channel.as_str() {
      "subscriptionStatus" => Ok(WsServerMessage::SubscriptionStatus(Box::new(
        map.deserialize_into()?,
      ))),
      "exchange" => Ok(WsServerMessage::Exchange(Box::new(map.deserialize_into()?))),
      "l2Book" => Ok(WsServerMessage::L2Book(Box::new(map.deserialize_into()?))),
      "orderbook" => Ok(WsServerMessage::Orderbook(Box::new(
        map.deserialize_into()?,
      ))),
      "allMids" => Ok(WsServerMessage::AllMids(map.deserialize_into()?)),
      "marketStatsV2" => Ok(WsServerMessage::MarketStatsV2(map.deserialize_into()?)),
      "spotCollateralStats" => Ok(WsServerMessage::SpotCollateralStats(
        map.deserialize_into()?,
      )),
      "markPrice" => Ok(WsServerMessage::MarkPrice(Box::new(
        map.deserialize_into()?,
      ))),
      "fundingRate" => Ok(WsServerMessage::FundingRate(Box::new(
        map.deserialize_into()?,
      ))),
      "fills" => Ok(WsServerMessage::Fills(map.deserialize_into()?)),
      "trades" => Ok(WsServerMessage::Trades(map.deserialize_into()?)),
      "candle" | "candles" => Ok(WsServerMessage::Candles(Box::new(map.deserialize_into()?))),
      "market" => Ok(WsServerMessage::Market(Box::new(map.deserialize_into()?))),
      "traderState" => Ok(WsServerMessage::TraderState(Box::new(
        map.deserialize_into()?,
      ))),
      "twap" => Ok(WsServerMessage::Twap(map.deserialize_into()?)),
      "error" => Ok(WsServerMessage::Error(Box::new(map.deserialize_into()?))),
      _ => {
        #[cfg(feature = "strict-serde")]
        {
          Err(E::unknown_variant(channel.as_str(), SERVER_CHANNELS))
        }
        #[cfg(not(feature = "strict-serde"))]
        {
          let _ = map;
          Ok(WsServerMessage::Other(channel))
        }
      }
    }
  }

  impl Serialize for WsServerMessage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      map.serialize_entry("channel", self.channel_name())?;
      match self {
        Self::SubscriptionStatus(msg) => {
          map.serialize_entry("status", &msg.status())?;
          map.serialize_entry("subscription", msg.subscription())?;
          if let Some(client_id) = msg.client_id() {
            map.serialize_entry("clientId", client_id)?;
          }
        }
        Self::Exchange(msg) => {
          msg.serialize_fields(&mut map)?;
        }
        Self::L2Book(msg) => {
          map.serialize_entry("coin", msg.symbol())?;
          map.serialize_entry("timestamp", &msg.timestamp())?;
          map.serialize_entry("slot", &msg.slot())?;
          if let Some(slot_index) = msg.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
          map.serialize_entry("bids", msg.bids())?;
          map.serialize_entry("asks", msg.asks())?;
          if msg.bypass_execution_band() {
            map.serialize_entry("bypassExecutionBand", &true)?;
          }
        }
        Self::Orderbook(msg) => {
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("orderbook", msg.orderbook())?;
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
          }
          if let Some(slot_index) = msg.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
          if msg.bypass_execution_band() {
            map.serialize_entry("bypassExecutionBand", &true)?;
          }
        }
        Self::AllMids(msg) => {
          map.serialize_entry("mids", msg.mids())?;
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
          }
          if let Some(slot_index) = msg.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
          if let Some(timestamp) = msg.timestamp() {
            map.serialize_entry("timestamp", &timestamp)?;
          }
        }
        Self::MarketStatsV2(msg) => {
          if let Some(symbols) = msg.symbols() {
            map.serialize_entry("symbols", symbols)?;
          }
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
          }
          if let Some(slot_index) = msg.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
          map.serialize_entry("stats", msg.stats())?;
        }
        Self::SpotCollateralStats(msg) => {
          map.serialize_entry("slot", &msg.slot())?;
          map.serialize_entry("slotIndex", &msg.slot_index())?;
          map.serialize_entry("assets", msg.assets())?;
          if let Some(events) = msg.events() {
            map.serialize_entry("events", events)?;
          }
        }
        Self::MarkPrice(msg) => {
          map.serialize_entry("slot", &msg.slot())?;
          map.serialize_entry("slotIndex", &msg.slot_index())?;
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("markPrice", &msg.mark_price())?;
        }
        Self::FundingRate(msg) => {
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("funding", &msg.funding())?;
        }
        Self::Fills(msg) => {
          if let Some(symbol) = msg.symbol() {
            map.serialize_entry("symbol", symbol)?;
          }
          map.serialize_entry("fills", msg.fills())?;
        }
        Self::Trades(msg) => {
          if let Some(symbol) = msg.symbol() {
            map.serialize_entry("symbol", symbol)?;
          }
          map.serialize_entry("trades", msg.trades())?;
        }
        Self::Candles(msg) => {
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("timeframe", &msg.timeframe())?;
          map.serialize_entry("candle", msg.candle())?;
        }
        Self::Market(msg) => {
          if let Some(cum) = msg.cumulative_funding_quote_lots_per_base_lot() {
            map.serialize_entry("cumulativeFundingQuoteLotsPerBaseLot", cum)?;
          }
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("openInterest", &msg.open_interest())?;
          map.serialize_entry("markPx", &msg.mark_price())?;
          if let Some(mid) = msg.mid_price() {
            map.serialize_entry("midPx", &mid)?;
          }
          map.serialize_entry("oraclePx", &msg.oracle_price())?;
          map.serialize_entry("prevDayPx", &msg.prev_day_mark_price())?;
          map.serialize_entry("dayNtlVlm", &msg.day_volume_usd())?;
          map.serialize_entry("funding", &msg.funding_rate())?;
        }
        Self::TraderState(msg) => {
          msg.serialize_fields(&mut map)?;
        }
        Self::Twap(msg) => {
          map.serialize_entry("authority", &msg.authority())?;
          map.serialize_entry("traderPdaIndex", &msg.trader_pda_index())?;
          map.serialize_entry("slot", &msg.slot())?;
          map.serialize_entry("accounts", msg.accounts())?;
          if !msg.terminal_events().is_empty() {
            map.serialize_entry("terminalEvents", msg.terminal_events())?;
          }
          if !msg.completed_events().is_empty() {
            map.serialize_entry("completedEvents", msg.completed_events())?;
          }
        }
        Self::Error(msg) => {
          map.serialize_entry("error", msg.error())?;
          if let Some(code) = msg.code() {
            map.serialize_entry("code", &code)?;
          }
          if let Some(subscription) = msg.subscription() {
            map.serialize_entry("subscription", subscription)?;
          }
        }
        Self::Other(_) => {}
      }
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for WsServerMessage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct ServerMessageVisitor;

      impl<'de> Visitor<'de> for ServerMessageVisitor {
        type Value = WsServerMessage;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Phoenix WebSocket server message tagged by `channel`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("channel"));
          };

          if first_key.as_str() == "channel" {
            let channel: Utf8Bytes = map.next_value()?;
            return match channel.as_str() {
              "subscriptionStatus" => {
                WsSubscriptionStatusMessage::deserialize(MapAccessDeserializer::new(map))
                  .map(Box::new)
                  .map(WsServerMessage::SubscriptionStatus)
              }
              "exchange" => WsExchangeMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::Exchange),
              "l2Book" => WsL2BookMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::L2Book),
              "orderbook" => WsOrderbookMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::Orderbook),
              "allMids" => WsAllMidsMessage::deserialize(MapAccessDeserializer::new(map))
                .map(WsServerMessage::AllMids),
              "marketStatsV2" => {
                WsMarketStatsV2Message::deserialize(MapAccessDeserializer::new(map))
                  .map(WsServerMessage::MarketStatsV2)
              }
              "spotCollateralStats" => {
                WsSpotCollateralStatsMessage::deserialize(MapAccessDeserializer::new(map))
                  .map(WsServerMessage::SpotCollateralStats)
              }
              "markPrice" => WsMarkPriceMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::MarkPrice),
              "fundingRate" => WsFundingRateMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::FundingRate),
              "fills" => WsFillsMessage::deserialize(MapAccessDeserializer::new(map))
                .map(WsServerMessage::Fills),
              "trades" => WsTradesMessage::deserialize(MapAccessDeserializer::new(map))
                .map(WsServerMessage::Trades),
              "candle" | "candles" => WsCandleMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::Candles),
              "market" => WsMarketMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::Market),
              "traderState" => WsTraderStateMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::TraderState),
              "twap" => WsTwapMessage::deserialize(MapAccessDeserializer::new(map))
                .map(WsServerMessage::Twap),
              "error" => WsErrorMessage::deserialize(MapAccessDeserializer::new(map))
                .map(Box::new)
                .map(WsServerMessage::Error),
              _ => {
                #[cfg(feature = "strict-serde")]
                {
                  let _ = map;
                  Err(A::Error::unknown_variant(channel.as_str(), SERVER_CHANNELS))
                }
                #[cfg(not(feature = "strict-serde"))]
                {
                  while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                  Ok(WsServerMessage::Other(channel))
                }
              }
            };
          }

          let mut channel: Option<Utf8Bytes> = None;
          let mut rest = Vec::with_capacity(8);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            if key.as_str() == "channel" {
              if channel.is_some() {
                return Err(A::Error::duplicate_field("channel"));
              }
              channel = Some(map.next_value()?);
            } else {
              let val: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(key.into_string()), val));
            }
          }

          let channel = channel.ok_or_else(|| A::Error::missing_field("channel"))?;
          decode_buffered_server_message(channel, rest)
        }
      }

      deserializer.deserialize_map(ServerMessageVisitor)
    }
  }
};
