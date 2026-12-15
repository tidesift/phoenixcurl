//! L2 orderbooks, market statistics, mark prices, historical prices, candles, fills, and funding
//! rate REST models.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec,
  decimal::{Decimal, SlotU64, StringTimestampMs, TimestampMs, TimestampSec},
  enums::{CandleTimeframe, Side},
  ids::{MarketSymbol, OrderSequenceNumber},
  solana::{Pubkey, Signature},
};

/// Single L2 order book price level serialized as a 2-element JSON array `[price, size]`.
///
/// Live Phoenix Eternal orderbook responses (`GET /v1/view/orderbook/{symbol}` and WS `l2Book`)
/// emit numeric `[price, size]` pairs such as `[179.67000000000002, 12.5]`. Both JSON numbers and
/// quoted decimal strings deserialize losslessly into exact [`Decimal`] values.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct OrderbookLevel {
  /// Price of this order book level.
  price: Decimal,
  /// Aggregate resting size at this price level.
  size: Decimal,
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer, ser::SerializeTuple};

  impl Serialize for OrderbookLevel {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut seq = serializer.serialize_tuple(2)?;
      seq.serialize_element(&self.price)?;
      seq.serialize_element(&self.size)?;
      seq.end()
    }
  }

  impl<'de> Deserialize<'de> for OrderbookLevel {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      let (price, size) = <(Decimal, Decimal)>::deserialize(deserializer)?;
      Ok(Self { price, size })
    }
  }
};

/// L2 order book snapshot returned by `GET /v1/view/orderbook/{symbol}`.
///
/// Uses integer `slot` (`SlotU64`) and `[price, size]` level tuples.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderbookSnapshot {
  /// Solana slot encoded as an integer (`480290759`).
  slot: SlotU64,
  /// Market ticker symbol (for example, `"SOL"`).
  symbol: MarketSymbol,
  /// Bid levels ordered best (highest) first.
  #[view(get(const = false))]
  bids: ThinVec<OrderbookLevel>,
  /// Ask levels ordered best (lowest) first.
  #[view(get(const = false))]
  asks: ThinVec<OrderbookLevel>,
  /// Optional midpoint price between best bid and best ask.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid: Option<Decimal>,
}

impl OrderbookSnapshot {
  /// Returns the best (highest-priced) bid level, if any.
  #[inline]
  pub fn best_bid(&self) -> Option<&OrderbookLevel> {
    self.bids.first()
  }

  /// Returns the best (lowest-priced) ask level, if any.
  #[inline]
  pub fn best_ask(&self) -> Option<&OrderbookLevel> {
    self.asks.first()
  }
}

/// Latest market statistics row returned by `GET /v1/markets/stats/latest`,
/// `GET /v1/market/{symbol}/stats`, and `GET /v1/market/{symbol}/stats/latest`.
///
/// **Live-verified wire quirk:** uses **`snake_case`** keys and encodes `timestamp_ms` as a
/// **quoted base-10 string** (`"1797011106000"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStatsLatest {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current mark price.
  mark_price: Decimal,
  /// Current index / oracle price.
  index_price: Decimal,
  /// Optional most recent trade price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_price: Option<Decimal>,
  /// Optional midpoint price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid_price: Option<Decimal>,
  /// Optional best bid price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  best_bid: Option<Decimal>,
  /// Optional best ask price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  best_ask: Option<Decimal>,
  /// Current annualized or hourly funding rate.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding_rate: Option<Decimal>,
  /// Open interest in quote or base terms.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  open_interest: Option<Decimal>,
  /// 24-hour trading volume.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  volume_24h: Option<Decimal>,
  /// 24-hour absolute price change.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_change_24h: Option<Decimal>,
  /// 24-hour percentage price change.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_change_pct_24h: Option<Decimal>,
  /// 24-hour high price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  high_24h: Option<Decimal>,
  /// 24-hour low price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  low_24h: Option<Decimal>,
  /// Observation timestamp in Unix milliseconds encoded as a quoted string (`"1797011106000"`).
  timestamp_ms: StringTimestampMs,
}

/// Mark and index price snapshot returned by `GET /v1/market/{symbol}/mark-price`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarkPriceSnapshot {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current mark price.
  mark_price: Decimal,
  /// Optional underlying index / oracle price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  index_price: Option<Decimal>,
  /// Optional Solana slot of the price update.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Price timestamp in Unix seconds.
  timestamp: TimestampSec,
}

/// Single historical price point returned by `GET /v1/prices/{symbol}/history` (authenticated).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PriceHistoryPoint {
  /// Observation timestamp in Unix milliseconds.
  timestamp: TimestampMs,
  /// Mark price at `timestamp`.
  mark_price: Decimal,
  /// Optional index price at `timestamp`.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  index_price: Option<Decimal>,
}

/// OHLCV candlestick bar returned by `GET /v1/candles/{symbol}`, `GET /v1/candles_v2/{symbol}`,
/// and the WebSocket `candles` channel.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candle {
  /// Candle bucket start timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Opening price.
  open: Decimal,
  /// Highest price in the bucket.
  high: Decimal,
  /// Lowest price in the bucket.
  low: Decimal,
  /// Closing price.
  close: Decimal,
  /// Base asset volume traded in the bucket.
  volume: Decimal,
  /// Optional quote volume traded in the bucket.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quote_volume: Option<Decimal>,
  /// Optional trade count in the bucket.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trades: Option<u64>,
  /// Optional timeframe tag when echoed on WebSocket pushes.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timeframe: Option<CandleTimeframe>,
}

/// Public market fill record returned by `GET /v1/trades/{symbol}/fills` and WS `fills`/`trades`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeFill {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Taker/aggressor side (`"bid"` or `"ask"`).
  side: Side,
  /// Execution price.
  price: Decimal,
  /// Filled base quantity.
  size: Decimal,
  /// Solana slot in which the fill settled.
  slot: SlotU64,
  /// Optional fill timestamp in Unix seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timestamp: Option<TimestampSec>,
  /// Optional resting order sequence number.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  order_sequence_number: Option<OrderSequenceNumber>,
  /// Optional Solana transaction signature.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
  /// Optional maker trader pubkey.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  maker: Option<Pubkey>,
  /// Optional taker trader pubkey.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  taker: Option<Pubkey>,
  /// Whether this fill was sourced from Spline liquidity rather than the FIFO book.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_spline: Option<bool>,
}

/// Current and predicted funding overview returned by `GET /v1/funding/overview` and
/// `GET /v1/funding/overview/{symbol}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingOverview {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current hourly or interval funding rate.
  funding_rate: Decimal,
  /// Optional predicted next funding rate.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  predicted_funding_rate: Option<Decimal>,
  /// Optional annualized funding rate.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  annualized_rate: Option<Decimal>,
  /// Optional cumulative funding index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cumulative_funding: Option<Decimal>,
  /// Optional next funding settlement timestamp in Unix seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_funding_time: Option<TimestampSec>,
  /// Optional current mark price used to compute premium.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  /// Optional current index price used to compute premium.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  index_price: Option<Decimal>,
}

/// Historical funding rate observation returned by `GET /v1/funding/{symbol}/rates`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingRatePoint {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Applied funding rate.
  funding_rate: Decimal,
  /// Settlement timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Optional premium component.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  premium: Option<Decimal>,
}
