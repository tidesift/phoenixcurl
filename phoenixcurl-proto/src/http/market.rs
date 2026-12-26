//! L2 orderbooks, market statistics, mark/historical prices, candles, fills, and funding REST
//! operations.

use phoenixcurl_types::{
  CandleTimeframe, MarketSymbol, ThinVec, TimestampMs, Utf8Bytes,
  rest::market::{
    Candle, CandlesV2Response, FundingOverview, FundingOverviewResponse, FundingRatesResponse,
    MarkPriceSnapshot, MarketStatsHistoryResponse, MarketStatsLatest, MarketsStatsLatestResponse,
    OrderbookSnapshot, PriceHistoryResponse, TradeFillsResponse,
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
  /// Optional flag to include Spline AMM liquidity regions in the response.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  include_splines: Option<bool>,
  /// Optional flag to include levels outside the commodity after-hours execution price band.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  bypass_execution_band: Option<bool>,
}

impl HttpOperation for GetOrderbook {
  type Response = OrderbookSnapshot;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/view/orderbook/", symbol);
    let mut qb = QueryBuilder::new();
    if let Some(include_splines) = self.include_splines {
      qb.push_str(
        "include_splines",
        if include_splines { "true" } else { "false" },
      );
    }
    if let Some(bypass) = self.bypass_execution_band {
      qb.push_str(
        "bypass_execution_band",
        if bypass { "true" } else { "false" },
      );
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
  type Response = MarketsStatsLatestResponse;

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

/// `GET /v1/market/{symbol}/stats` — fetches historical market statistics series for one symbol.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetMarketStats {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Optional RFC 3339 inclusive start timestamp.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  start_time: Option<Utf8Bytes>,
  /// Optional RFC 3339 inclusive end timestamp.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  end_time: Option<Utf8Bytes>,
  /// Optional maximum number of data points (`max 10000`, default `1000`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u32>,
  /// Optional aggregation timeframe (`1s`, `5s`, `1m`, ..., `1d`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  timeframe: Option<CandleTimeframe>,
}

impl HttpOperation for GetMarketStats {
  type Response = MarketStatsHistoryResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/market/", symbol, "/stats");
    let mut qb = QueryBuilder::new();
    if let Some(start_time) = &self.start_time {
      qb.push_str("start_time", start_time.as_str());
    }
    if let Some(end_time) = &self.end_time {
      qb.push_str("end_time", end_time.as_str());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", u64::from(limit));
    }
    if let Some(timeframe) = self.timeframe {
      qb.push_str("timeframe", timeframe.as_str());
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

/// `GET /v1/market/{symbol}/mark-price` — fetches current mark price for one market.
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
  /// Optional RFC 3339 inclusive start timestamp.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  start_time: Option<Utf8Bytes>,
  /// Optional RFC 3339 inclusive end timestamp.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  end_time: Option<Utf8Bytes>,
  /// Optional maximum result count (`max 10000`, default `1000`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u32>,
  /// Optional aggregation timeframe.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  timeframe: Option<CandleTimeframe>,
}

impl HttpOperation for GetPriceHistory {
  type Response = PriceHistoryResponse;
  const REQUIRES_AUTH: bool = true;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/prices/", symbol, "/history");
    let mut qb = QueryBuilder::new();
    if let Some(start_time) = &self.start_time {
      qb.push_str("start_time", start_time.as_str());
    }
    if let Some(end_time) = &self.end_time {
      qb.push_str("end_time", end_time.as_str());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", u64::from(limit));
    }
    if let Some(timeframe) = self.timeframe {
      qb.push_str("timeframe", timeframe.as_str());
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
  /// Optional maximum number of fills to return (default `100`, max `1000`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional opaque pagination cursor.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
  /// Optional inclusive start timestamp in Unix milliseconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start_time: Option<TimestampMs>,
  /// Optional exclusive end timestamp in Unix milliseconds.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end_time: Option<TimestampMs>,
}

impl HttpOperation for GetTradeFills {
  type Response = TradeFillsResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/trades/", symbol, "/fills");
    let mut qb = QueryBuilder::new();
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
    }
    if let Some(start_time) = self.start_time {
      qb.push_i64("startTime", start_time.as_millis());
    }
    if let Some(end_time) = self.end_time {
      qb.push_i64("endTime", end_time.as_millis());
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
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end_time: Option<TimestampMs>,
  /// Optional maximum candle count.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional flag enabling external historical candle backfill (`enableExternalSource`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  enable_external_source: Option<bool>,
}

impl HttpOperation for GetCandles {
  type Response = ThinVec<Candle>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/candles/", symbol);
    let mut qb = QueryBuilder::new();
    qb.push_str("timeframe", self.timeframe.as_str());
    if let Some(start_time) = self.start_time {
      qb.push_i64("startTime", start_time.as_millis());
    }
    if let Some(end_time) = self.end_time {
      qb.push_i64("endTime", end_time.as_millis());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(ext) = self.enable_external_source {
      qb.push_str("enableExternalSource", if ext { "true" } else { "false" });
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

/// `GET /v1/candles_v2/{symbol}` — fetches cursor-paginated v2 OHLCV candles for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetCandlesV2 {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Candlestick timeframe bucket (omitted automatically when `cursor` is provided).
  #[view(get(const))]
  timeframe: CandleTimeframe,
  /// Optional inclusive lower bound timestamp in Unix milliseconds (`from`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  from: Option<TimestampMs>,
  /// Optional exclusive upper bound timestamp in Unix milliseconds (`to`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  to: Option<TimestampMs>,
  /// Optional maximum candle count per page (`max 10000`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional opaque pagination cursor returned by a previous page.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
  /// Optional flag to include the current open candle (`includePartial`, default `true`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  include_partial: Option<bool>,
  /// Optional flag to use the server cache (`enableCache`, default `true`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  enable_cache: Option<bool>,
}

impl HttpOperation for GetCandlesV2 {
  type Response = CandlesV2Response;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/candles_v2/", symbol);
    let mut qb = QueryBuilder::new();
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
    } else {
      qb.push_str("timeframe", self.timeframe.as_str());
      if let Some(from) = self.from {
        qb.push_i64("from", from.as_millis());
      }
      if let Some(to) = self.to {
        qb.push_i64("to", to.as_millis());
      }
      if let Some(limit) = self.limit {
        qb.push_u64("limit", limit);
      }
      if let Some(include_partial) = self.include_partial {
        qb.push_str(
          "includePartial",
          if include_partial { "true" } else { "false" },
        );
      }
    }
    if let Some(enable_cache) = self.enable_cache {
      qb.push_str("enableCache", if enable_cache { "true" } else { "false" });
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

/// `GET /v1/funding/overview` — lists funding rate overview series across all markets.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct ListFundingOverview {
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), default(value = None))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), default(value = None))]
  end_time: Option<TimestampMs>,
  /// Optional maximum points returned per market (`perMarketLimit`, default `500`, max `5000`).
  #[view(option, skip(ref, ref_mut), default(value = None))]
  per_market_limit: Option<u64>,
}

impl HttpOperation for ListFundingOverview {
  type Response = FundingOverviewResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new();
    if let Some(start_time) = self.start_time {
      qb.push_i64("startTime", start_time.as_millis());
    }
    if let Some(end_time) = self.end_time {
      qb.push_i64("endTime", end_time.as_millis());
    }
    if let Some(per_market_limit) = self.per_market_limit {
      qb.push_u64("perMarketLimit", per_market_limit);
    }
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish("/v1/funding/overview"),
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

/// `GET /v1/funding/overview/{symbol}` — fetches funding overview series for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetFundingOverview {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end_time: Option<TimestampMs>,
  /// Optional maximum points returned (`perMarketLimit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  per_market_limit: Option<u64>,
}

impl HttpOperation for GetFundingOverview {
  type Response = FundingOverview;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/funding/overview/", symbol);
    let mut qb = QueryBuilder::new();
    if let Some(start_time) = self.start_time {
      qb.push_i64("startTime", start_time.as_millis());
    }
    if let Some(end_time) = self.end_time {
      qb.push_i64("endTime", end_time.as_millis());
    }
    if let Some(per_market_limit) = self.per_market_limit {
      qb.push_u64("perMarketLimit", per_market_limit);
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

/// `GET /v1/funding/{symbol}/rates` — fetches historical funding rate observations for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetFundingRates {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end_time: Option<TimestampMs>,
  /// Optional maximum number of funding observations (`max 10000`, default `1000`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetFundingRates {
  type Response = FundingRatesResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/funding/", symbol, "/rates");
    let mut qb = QueryBuilder::new();
    if let Some(start_time) = self.start_time {
      qb.push_i64("startTime", start_time.as_millis());
    }
    if let Some(end_time) = self.end_time {
      qb.push_i64("endTime", end_time.as_millis());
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
