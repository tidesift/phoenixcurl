//! Phoenix Eternal WebSocket (`/v1/ws`) subscription, request, control, and push stream models.
//!
//! **Live-verified wire contract:**
//! - Client requests are tagged on `"type"` (`"subscribe"` / `"unsubscribe"`) wrapping a
//!   `"subscription"` object tagged on `"channel"`.
//! - Server control and push frames are tagged on `"channel"` (including `"subscriptionStatus"`
//!   and `"error"`, matching live `wss://perp-api.phoenix.trade/v1/ws` and `rise-public`).
//! - Custom `MapAccess` visitors handle arbitrary JSON key ordering (including payload keys
//!   arriving before `"channel"`, `"type"`, or `"messageType"`) without using `serde(flatten)`.

// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::{boxed::Box, collections::BTreeMap};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Decimal, SlotU64, StringSlotU64, TimestampSec},
  enums::{
    CandleTimeframe, ExchangeMessageType, WsChannel, WsClientAction, WsEncoding,
    WsSubscriptionStatusKind,
  },
  error::ApiErrorCode,
  ids::{ClientId, MarketSymbol, StringSequenceNumber, TraderPdaIndex},
  rest::{
    exchange::{CollateralAsset, ExchangeSnapshot, MarketInfo},
    market::{Candle, MarketStatsLatest, OrderbookLevel, TradeFill},
    trader::{TraderState, TwapOrderRecord},
  },
  solana::Pubkey,
};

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
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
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
    serde(default, skip_serializing_if = "Option::is_none")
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
  /// Authenticated/public trader state stream (`"traderState"`).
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

/// Compressed/encoded initial snapshot delivered on the `exchange` channel
/// (`messageType: "encodedSnapshot"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsExchangeEncodedSnapshot {
  /// Wire compression/encoding format (`"base64+zstd"` or `"json"`).
  encoding: WsEncoding,
  /// Encoded snapshot payload string.
  #[view(get(const = false))]
  payload: Utf8Bytes,
  /// Quoted monotonic exchange sequence number (`"1048576"`).
  sequence_number: StringSequenceNumber,
  /// Solana slot of the snapshot.
  slot: SlotU64,
  /// Optional intra-slot sequence index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_index: Option<u64>,
}

/// Decoded JSON snapshot delivered on the `exchange` channel (`messageType: "snapshot"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsExchangeSnapshot {
  /// Full decoded exchange snapshot payload.
  snapshot: ExchangeSnapshot,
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
}

/// Sequenced incremental delta delivered on the `exchange` channel (`messageType: "delta"`).
///
/// Clients must track contiguous `sequence_number` values and resubscribe on any gap.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsExchangeDelta {
  /// Quoted monotonic exchange sequence number.
  sequence_number: StringSequenceNumber,
  /// Solana slot of this delta.
  slot: SlotU64,
  /// Intra-slot event ordering index.
  slot_index: u64,
  /// Optional target market symbol affected by this delta.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  market: Option<MarketSymbol>,
  /// Updated bid price levels, if any.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  bids: ThinVec<OrderbookLevel>,
  /// Updated ask price levels, if any.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  asks: ThinVec<OrderbookLevel>,
  /// Optional updated mark price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  /// Optional updated funding rate.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding_rate: Option<Decimal>,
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
          map.serialize_entry("encoding", &v.encoding())?;
          map.serialize_entry("payload", v.payload())?;
          map.serialize_entry("sequenceNumber", &v.sequence_number())?;
          map.serialize_entry("slot", &v.slot())?;
          if let Some(slot_index) = v.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
        }
        Self::Snapshot(v) => {
          map.serialize_entry("snapshot", v.snapshot())?;
          map.serialize_entry("sequenceNumber", &v.sequence_number())?;
          map.serialize_entry("slot", &v.slot())?;
          if let Some(slot_index) = v.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
        }
        Self::Delta(v) => {
          map.serialize_entry("sequenceNumber", &v.sequence_number())?;
          map.serialize_entry("slot", &v.slot())?;
          map.serialize_entry("slotIndex", &v.slot_index())?;
          if let Some(market) = v.market() {
            map.serialize_entry("market", market)?;
          }
          if !v.bids().is_empty() {
            map.serialize_entry("bids", v.bids())?;
          }
          if !v.asks().is_empty() {
            map.serialize_entry("asks", v.asks())?;
          }
          if let Some(mark_price) = v.mark_price() {
            map.serialize_entry("markPrice", &mark_price)?;
          }
          if let Some(funding_rate) = v.funding_rate() {
            map.serialize_entry("fundingRate", &funding_rate)?;
          }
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
  /// Market ticker symbol (accepts `"symbol"` or `"coin"`).
  #[cfg_attr(feature = "serde", serde(alias = "coin"))]
  symbol: MarketSymbol,
  /// Publish timestamp in Unix **seconds**.
  timestamp: TimestampSec,
  /// Solana slot encoded as an integer.
  slot: SlotU64,
  /// Intra-slot update sequence index.
  slot_index: u64,
  /// Bid price levels (`[price, size]` pairs).
  #[view(get(const = false))]
  bids: ThinVec<OrderbookLevel>,
  /// Ask price levels (`[price, size]` pairs).
  #[view(get(const = false))]
  asks: ThinVec<OrderbookLevel>,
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
  /// Solana slot encoded as an integer.
  slot: SlotU64,
  /// Optional intra-slot sequence index.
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

/// All-markets mid-price push (`channel: "allMids"`).
///
/// Uses an ordered `BTreeMap<MarketSymbol, Decimal>` for deterministic `no_std + alloc` parsing
/// of numeric float mid prices (such as `82.00999999999999` and `179.67000000000002`).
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
  /// Optional publish timestamp in Unix seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timestamp: Option<TimestampSec>,
}

/// Market statistics batch pushed on `channel: "marketStatsV2"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketStatsV2Message {
  /// Latest market stats rows (`snake_case` inner fields with quoted `timestamp_ms`).
  #[view(get(const = false))]
  stats: ThinVec<MarketStatsLatest>,
}

/// Multi-collateral spot stats push (`channel: "spotCollateralStats"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotCollateralStatsMessage {
  /// Optional quoted Solana slot string.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<StringSlotU64>,
  /// Multi-collateral asset snapshots.
  #[view(get(const = false))]
  assets: ThinVec<CollateralAsset>,
}

/// Mark price push (`channel: "markPrice"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarkPriceMessage {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current mark price.
  mark_price: Decimal,
  /// Optional underlying index price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  index_price: Option<Decimal>,
  /// Publish timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Optional Solana slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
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
  /// Current funding rate.
  funding_rate: Decimal,
  /// Publish timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Optional next funding settlement timestamp in Unix seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_funding_time: Option<TimestampSec>,
}

/// Market fills push (`channel: "fills"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsFillsMessage {
  /// Optional market symbol filter echoed by the server.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  market_symbol: Option<MarketSymbol>,
  /// Executed fill records.
  #[view(get(const = false))]
  fills: ThinVec<TradeFill>,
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
  /// Public trade records.
  #[view(get(const = false))]
  trades: ThinVec<TradeFill>,
}

/// Real-time OHLCV candlestick push (`channel: "candles"`).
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

/// Per-market specification/status push (`channel: "market"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsMarketMessage {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Updated market specification.
  market: MarketInfo,
}

/// Trader subaccount state push (`channel: "traderState"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTraderStateMessage {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Trader PDA index.
  trader_pda_index: TraderPdaIndex,
  /// Updated trader state snapshot.
  state: TraderState,
  /// Optional Solana slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
}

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
  /// Active/updated TWAP order records.
  #[view(get(const = false))]
  orders: ThinVec<TwapOrderRecord>,
  /// Optional Solana slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
}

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
  /// Real-time OHLCV candle update (`channel: "candles"`).
  Candles(Box<WsCandleMessage>),
  /// Market metadata/state update (`channel: "market"`).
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
      Self::Candles(_) => "candles",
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
      "candles" => Ok(WsServerMessage::Candles(Box::new(map.deserialize_into()?))),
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
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("timestamp", &msg.timestamp())?;
          map.serialize_entry("slot", &msg.slot())?;
          map.serialize_entry("slotIndex", &msg.slot_index())?;
          map.serialize_entry("bids", msg.bids())?;
          map.serialize_entry("asks", msg.asks())?;
        }
        Self::Orderbook(msg) => {
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("slot", &msg.slot())?;
          if let Some(slot_index) = msg.slot_index() {
            map.serialize_entry("slotIndex", &slot_index)?;
          }
          if let Some(timestamp) = msg.timestamp() {
            map.serialize_entry("timestamp", &timestamp)?;
          }
          map.serialize_entry("bids", msg.bids())?;
          map.serialize_entry("asks", msg.asks())?;
          if let Some(mid) = msg.mid() {
            map.serialize_entry("mid", &mid)?;
          }
        }
        Self::AllMids(msg) => {
          map.serialize_entry("mids", msg.mids())?;
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
          }
          if let Some(timestamp) = msg.timestamp() {
            map.serialize_entry("timestamp", &timestamp)?;
          }
        }
        Self::MarketStatsV2(msg) => {
          map.serialize_entry("stats", msg.stats())?;
        }
        Self::SpotCollateralStats(msg) => {
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
          }
          map.serialize_entry("assets", msg.assets())?;
        }
        Self::MarkPrice(msg) => {
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("markPrice", &msg.mark_price())?;
          if let Some(index_price) = msg.index_price() {
            map.serialize_entry("indexPrice", &index_price)?;
          }
          map.serialize_entry("timestamp", &msg.timestamp())?;
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
          }
        }
        Self::FundingRate(msg) => {
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("fundingRate", &msg.funding_rate())?;
          map.serialize_entry("timestamp", &msg.timestamp())?;
          if let Some(next) = msg.next_funding_time() {
            map.serialize_entry("nextFundingTime", &next)?;
          }
        }
        Self::Fills(msg) => {
          if let Some(market_symbol) = msg.market_symbol() {
            map.serialize_entry("marketSymbol", market_symbol)?;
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
          map.serialize_entry("symbol", msg.symbol())?;
          map.serialize_entry("market", msg.market())?;
        }
        Self::TraderState(msg) => {
          map.serialize_entry("authority", &msg.authority())?;
          map.serialize_entry("traderPdaIndex", &msg.trader_pda_index())?;
          map.serialize_entry("state", msg.state())?;
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
          }
        }
        Self::Twap(msg) => {
          map.serialize_entry("authority", &msg.authority())?;
          map.serialize_entry("traderPdaIndex", &msg.trader_pda_index())?;
          map.serialize_entry("orders", msg.orders())?;
          if let Some(slot) = msg.slot() {
            map.serialize_entry("slot", &slot)?;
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
              "candles" => WsCandleMessage::deserialize(MapAccessDeserializer::new(map))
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
