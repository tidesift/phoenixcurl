//! L2 orderbooks, market statistics, mark prices, historical prices, candles, fills, and funding
//! rate REST models.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Decimal, SlotU64, StringTimestampMs, TimestampMs, TimestampSec},
  enums::CandleTimeframe,
  ids::MarketSymbol,
  solana::{Pubkey, Signature},
};

/// Single L2 order book price level serialized as a 2-element JSON array `` `[price, size]` ``.
///
/// Live Phoenix Eternal orderbook responses (`GET /v1/view/orderbook/{symbol}` and WS `l2Book`)
/// emit numeric `` `[price, size]` `` pairs such as `` `[179.67000000000002, 12.5]` ``. Both JSON
/// numbers and quoted decimal strings deserialize losslessly into exact [`Decimal`] values.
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

/// Single price-range liquidity region inside an [`OrderbookSpline`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderbookTickRegion {
  /// Start price bound of this spline region.
  start: Decimal,
  /// End price bound of this spline region.
  end: Decimal,
  /// Liquidity density across the price interval.
  density: Decimal,
  /// Total configured size in this region.
  total_size: Decimal,
  /// Cumulative filled size in this region.
  filled_size: Decimal,
}

/// Optional on-chain Spline liquidity descriptor returned when `include_splines=true` on
/// `GET /v1/view/orderbook/{symbol}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderbookSpline {
  /// Owning trader PDA public key.
  trader_key: Pubkey,
  /// Spline reference midpoint price.
  mid_price: Decimal,
  /// Cumulative filled base amount on the bid side.
  bid_filled_amount: Decimal,
  /// Cumulative filled base amount on the ask side.
  ask_filled_amount: Decimal,
  /// Bid-side liquidity tick regions.
  #[view(get(const = false))]
  bid_regions: ThinVec<OrderbookTickRegion>,
  /// Ask-side liquidity tick regions.
  #[view(get(const = false))]
  ask_regions: ThinVec<OrderbookTickRegion>,
}

/// L2 order book snapshot returned by `GET /v1/view/orderbook/{symbol}`.
///
/// Uses integer `slot` ([`SlotU64`]) and `` `[price, size]` `` level tuples.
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
  /// Optional Spline liquidity descriptors when `include_splines=true`.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  splines: Option<ThinVec<OrderbookSpline>>,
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

/// Latest market statistics row returned by `GET /v1/market/{symbol}/stats/latest` and inside
/// [`MarketsStatsLatestResponse`] (`GET /v1/markets/stats/latest`).
///
/// Uses `snake_case` keys and encodes `timestamp_ms` as a quoted base-10 string
/// (`"1797011106000"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStatsLatest {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Observation timestamp in Unix milliseconds encoded as a quoted string (`"1797011106000"`).
  timestamp_ms: StringTimestampMs,
  /// Current mark price.
  mark_price: Decimal,
  /// Current oracle / index price.
  oracle_price: Decimal,
  /// Mark price 24 hours ago.
  prev_day_mark_price: Decimal,
  /// Current open interest in base units.
  open_interest: Decimal,
  /// 24-hour trading volume in USD.
  day_volume_usd: Decimal,
  /// 24-hour trading volume in base units.
  day_volume_base: Decimal,
  /// Current interval funding rate.
  current_funding_rate: Decimal,
  /// Projected 8-hour funding rate.
  eight_hour_funding_rate: Decimal,
  /// Annualized funding rate.
  annualized_funding_rate: Decimal,
  /// Optional circulating supply of the underlying asset.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  circulating_supply: Option<Decimal>,
  /// Optional USD market capitalization.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  market_cap: Option<Decimal>,
}

/// Wrapper payload returned by `GET /v1/markets/stats/latest`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketsStatsLatestResponse {
  /// Latest market statistics across all active markets.
  #[view(get(const = false))]
  markets: ThinVec<MarketStatsLatest>,
}

/// Single historical statistics point returned inside [`MarketStatsHistoryResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStatsPoint {
  /// Open interest at `timestamp`.
  open_interest: Decimal,
  /// Optional cumulative maker fees.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total_maker_fees: Option<Decimal>,
  /// Optional cumulative taker fees.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total_taker_fees: Option<Decimal>,
  /// Mark price at `timestamp`.
  mark_price: Decimal,
  /// Spot / oracle price at `timestamp`.
  spot_price: Decimal,
  /// RFC 3339 observation timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Solana slot of the observation.
  slot: SlotU64,
}

/// Historical market statistics response returned by `GET /v1/market/{symbol}/stats`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStatsHistoryResponse {
  /// Internal numeric market identifier.
  market_id: i64,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Optional aggregation timeframe echoed by the server.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timeframe: Option<Utf8Bytes>,
  /// Historical market statistics series.
  #[view(get(const = false))]
  stats: ThinVec<MarketStatsPoint>,
}

/// Price observation paired with its Solana slot (`MarkPriceSnapshot::mark_price`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SlotPrice {
  /// Observed price value.
  price: Decimal,
  /// Solana slot at which `price` was recorded.
  slot: SlotU64,
}

/// Mark price snapshot returned by `GET /v1/market/{symbol}/mark-price`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarkPriceSnapshot {
  /// Solana slot of the response snapshot.
  slot: SlotU64,
  /// Intra-slot sequence index.
  slot_index: u32,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Current mark price and its source slot (`None` if unavailable).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<SlotPrice>,
}

/// Single historical price point returned inside [`PriceHistoryResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PriceHistoryPoint {
  /// Mark price at `timestamp`.
  mark_price: Decimal,
  /// RFC 3339 observation timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Monotonic price observation sequence number.
  sequence_number: i64,
  /// Optional external exchange spot price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  exchange_spot_price: Option<Decimal>,
  /// Optional external exchange perp price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  exchange_perp_price: Option<Decimal>,
  /// Optional local best bid price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  best_bid: Option<Decimal>,
  /// Optional local best ask price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  best_ask: Option<Decimal>,
  /// Optional last traded price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_trade: Option<Decimal>,
  /// Optional EMA mid-spot differential in ticks.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid_spot_diff_ema_ticks: Option<i64>,
  /// Optional cumulative funding rate.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cumulative_funding_rate: Option<i64>,
  /// Optional settled funding contribution.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  settled_contribution: Option<i64>,
  /// Optional interval funding accumulator.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  interval_accumulator: Option<i128>,
}

/// Authenticated historical price series returned by `GET /v1/prices/{symbol}/history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PriceHistoryResponse {
  /// Internal numeric market identifier.
  market_id: i64,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Optional aggregation timeframe.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timeframe: Option<Utf8Bytes>,
  /// Historical price points.
  #[view(get(const = false))]
  prices: ThinVec<PriceHistoryPoint>,
}

/// OHLCV candlestick bar returned by `GET /v1/candles/{symbol}`, `GET /v1/candles_v2/{symbol}`,
/// and the WebSocket `candle` channel.
///
/// REST candle endpoints encode `time` in Unix **milliseconds**, whereas WebSocket `candle`
/// frames encode `time` in Unix **seconds**.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candle {
  /// Bucket start Unix timestamp (milliseconds on REST; seconds on WebSocket).
  time: i64,
  /// Opening trade price.
  open: Decimal,
  /// Highest trade price in the bucket.
  high: Decimal,
  /// Lowest trade price in the bucket.
  low: Decimal,
  /// Closing trade price.
  close: Decimal,
  /// Optional opening mark price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_open: Option<Decimal>,
  /// Optional highest mark price in the bucket.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_high: Option<Decimal>,
  /// Optional lowest mark price in the bucket.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_low: Option<Decimal>,
  /// Optional closing mark price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_close: Option<Decimal>,
  /// Optional base asset volume traded in the bucket.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  volume: Option<Decimal>,
  /// Optional quote volume traded in the bucket.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  volume_quote: Option<Decimal>,
  /// Optional trade count in the bucket.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trade_count: Option<u64>,
  /// Optional external candle source label (when `enableExternalSource` is active).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  external_source: Option<Utf8Bytes>,
  /// Whether this candle bucket is finalized (`GET /v1/candles_v2/{symbol}`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_final: Option<bool>,
}

/// Cursor pagination metadata embedded inside [`CandlesV2Response`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CandlesV2Page {
  /// Whether additional bars exist beyond this page.
  has_more: bool,
  /// Opaque cursor for continuing pagination.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
}

/// Paginated candlestick response returned by `GET /v1/candles_v2/{symbol}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CandlesV2Response {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Candlestick timeframe bucket.
  timeframe: CandleTimeframe,
  /// Echoed inclusive lower window bound in Unix milliseconds.
  from: TimestampMs,
  /// Echoed exclusive upper window bound in Unix milliseconds.
  to: TimestampMs,
  /// Candlestick bars within the requested window.
  #[view(get(const = false))]
  bars: ThinVec<Candle>,
  /// Pagination metadata.
  page: CandlesV2Page,
}

/// Public market fill record returned inside [`TradeFillsResponse`]
/// (`GET /v1/trades/{symbol}/fills`) and WebSocket `fills` frames.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeFill {
  /// Market ticker symbol (`marketSymbol`).
  market_symbol: MarketSymbol,
  /// Signed filled base quantity (negative for sells).
  base_qty: Decimal,
  /// Filled quote notional quantity.
  quote_qty: Decimal,
  /// Execution price.
  price: Decimal,
  /// RFC 3339 fill timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Solana transaction signature containing the fill.
  transaction_signature: Signature,
  /// Program instruction that emitted the fill (for example, `"PlaceMarketOrder"`).
  #[view(get(const = false))]
  instruction_type: Utf8Bytes,
}

/// Paginated public fills response returned by `GET /v1/trades/{symbol}/fills`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeFillsResponse {
  /// Public fill records for this page.
  #[view(get(const = false))]
  data: ThinVec<TradeFill>,
  /// Optional cursor for polling newer fills.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for fetching older fills.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether more fills are available.
  has_more: bool,
}

/// Single funding settlement observation inside [`FundingOverview`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingOverviewPoint {
  /// Settlement timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Funding amount per base unit in quote units.
  funding_amount_per_unit: Decimal,
  /// Mark price at settlement.
  mark_price: Decimal,
  /// Applied funding rate for the interval.
  funding_rate: Decimal,
}

/// Per-market funding history series returned by `GET /v1/funding/overview/{symbol}` and inside
/// [`FundingOverviewResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingOverview {
  /// Internal numeric market identifier.
  market_id: i64,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Funding settlement observations for this market.
  #[view(get(const = false))]
  points: ThinVec<FundingOverviewPoint>,
}

/// Wrapper response returned by `GET /v1/funding/overview`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingOverviewResponse {
  /// Per-market funding overview series.
  #[view(get(const = false))]
  series: ThinVec<FundingOverview>,
}

/// Single historical funding rate observation returned inside [`FundingRatesResponse`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingRatePoint {
  /// Settlement timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Applied funding rate percentage in USD notional terms.
  funding_rate_percentage: Decimal,
}

/// Historical funding rate series returned by `GET /v1/funding/{symbol}/rates`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingRatesResponse {
  /// Internal numeric market identifier.
  market_id: i64,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Historical funding rate points.
  #[view(get(const = false))]
  rates: ThinVec<FundingRatePoint>,
}
