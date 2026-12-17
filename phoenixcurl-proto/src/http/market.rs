//! L2 orderbooks, market statistics, mark/historical prices, candles, fills, and funding REST
//! operations.

use phoenixcurl_types::{
  CandleTimeframe, MarketSymbol, ThinVec, TimestampMs, TimestampSec,
  rest::market::{
    Candle, FundingOverview, FundingRatePoint, MarkPriceSnapshot, MarketStatsLatest,
    OrderbookSnapshot, PriceHistoryPoint, TradeFill,
  },
};
use vitrina::View;

use crate::http::operation::HttpOperation;
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::{
      EncodedBody, QueryBuilder, encode_path_with_middle_segment, encode_path_with_segment,
      validate_non_empty_segment,
    },
    codec::{JsonCodec, decode_phoenix_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};

/// `GET /v1/view/orderbook/{symbol}` — fetches an L2 order book snapshot for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetOrderbook {
  /// Target market ticker symbol (for example, `"SOL"`).
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Optional depth limit per side.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  depth: Option<u64>,
}

impl HttpOperation for GetOrderbook {
  type Response = OrderbookSnapshot;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/view/orderbook/", symbol);
    let mut qb = QueryBuilder::new();
    if let Some(depth) = self.depth {
      qb.push_u64("depth", depth);
    }
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish(&path),
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/markets/stats/latest` — lists latest market statistics across all markets.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct ListMarketsStatsLatest;

impl HttpOperation for ListMarketsStatsLatest {
  type Response = ThinVec<MarketStatsLatest>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      "/v1/markets/stats/latest",
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/market/{symbol}/stats` — fetches market statistics for one symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetMarketStats {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
}

impl HttpOperation for GetMarketStats {
  type Response = MarketStatsLatest;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/market/", symbol, "/stats");
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      path,
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/market/{symbol}/stats/latest` — fetches latest market statistics for one symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetMarketStatsLatest {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
}

impl HttpOperation for GetMarketStatsLatest {
  type Response = MarketStatsLatest;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/market/", symbol, "/stats/latest");
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      path,
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/market/{symbol}/mark-price` — fetches current mark and index price for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetMarkPrice {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
}

impl HttpOperation for GetMarkPrice {
  type Response = MarkPriceSnapshot;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/market/", symbol, "/mark-price");
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      path,
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/prices/{symbol}/history` — fetches authenticated historical mark/index price series.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetPriceHistory {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Optional inclusive start timestamp in Unix milliseconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start_ms: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end_ms: Option<TimestampMs>,
  /// Optional maximum result count.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetPriceHistory {
  type Response = ThinVec<PriceHistoryPoint>;
  const REQUIRES_AUTH: bool = true;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/prices/", symbol, "/history");
    let mut qb = QueryBuilder::new();
    if let Some(start) = self.start_ms {
      qb.push_i64("start", start.as_millis());
    }
    if let Some(end) = self.end_ms {
      qb.push_i64("end", end.as_millis());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish(&path),
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/trades/{symbol}/fills` — fetches recent public fills for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetTradeFills {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Optional maximum number of fills to return.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetTradeFills {
  type Response = ThinVec<TradeFill>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/trades/", symbol, "/fills");
    let mut qb = QueryBuilder::new();
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish(&path),
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/candles/{symbol}` — fetches legacy OHLCV candles for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetCandles {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Candlestick timeframe bucket (for example, `1m`, `1h`).
  #[view(get(const))]
  timeframe: CandleTimeframe,
  /// Optional inclusive start timestamp in Unix seconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  from: Option<TimestampSec>,
  /// Optional inclusive end timestamp in Unix seconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  to: Option<TimestampSec>,
  /// Optional maximum candle count.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetCandles {
  type Response = ThinVec<Candle>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/candles/", symbol);
    let mut qb = QueryBuilder::new();
    qb.push_str("timeframe", self.timeframe.as_str());
    if let Some(from) = self.from {
      qb.push_i64("from", from.as_secs());
    }
    if let Some(to) = self.to {
      qb.push_i64("to", to.as_secs());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish(&path),
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/candles_v2/{symbol}` — fetches v2 OHLCV candles for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetCandlesV2 {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Candlestick timeframe bucket.
  #[view(get(const))]
  timeframe: CandleTimeframe,
  /// Optional inclusive start timestamp in Unix seconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  from: Option<TimestampSec>,
  /// Optional inclusive end timestamp in Unix seconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  to: Option<TimestampSec>,
  /// Optional maximum candle count.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetCandlesV2 {
  type Response = ThinVec<Candle>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/candles_v2/", symbol);
    let mut qb = QueryBuilder::new();
    qb.push_str("timeframe", self.timeframe.as_str());
    if let Some(from) = self.from {
      qb.push_i64("from", from.as_secs());
    }
    if let Some(to) = self.to {
      qb.push_i64("to", to.as_secs());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish(&path),
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/funding/overview` — lists current and predicted funding rates across all markets.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct ListFundingOverview;

impl HttpOperation for ListFundingOverview {
  type Response = ThinVec<FundingOverview>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      "/v1/funding/overview",
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/funding/overview/{symbol}` — fetches current and predicted funding overview for one
/// market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetFundingOverview {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
}

impl HttpOperation for GetFundingOverview {
  type Response = FundingOverview;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/funding/overview/", symbol);
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      path,
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}

/// `GET /v1/funding/{symbol}/rates` — fetches historical funding rate observations for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetFundingRates {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Optional inclusive start timestamp in Unix seconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start: Option<TimestampSec>,
  /// Optional inclusive end timestamp in Unix seconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end: Option<TimestampSec>,
  /// Optional maximum number of funding observations.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetFundingRates {
  type Response = ThinVec<FundingRatePoint>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/funding/", symbol, "/rates");
    let mut qb = QueryBuilder::new();
    if let Some(start) = self.start {
      qb.push_i64("start", start.as_secs());
    }
    if let Some(end) = self.end {
      qb.push_i64("end", end.as_secs());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish(&path),
      EncodedBody::Empty,
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_phoenix_response(codec, status, body)
  }
}
