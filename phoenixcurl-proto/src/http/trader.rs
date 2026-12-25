//! Trader state, capabilities, positions, PnL, order/trade/collateral/funding history, TWAP, and
//! authenticated notification REST operations.

#[cfg(feature = "serde")]
use std::string::ToString as _;

use phoenixcurl_types::{
  AssetId, Empty, MarketSymbol, PnlResolution, PositionId, PositionSeriesResolution,
  PositionStatus, Pubkey, SubaccountIndex, ThinVec, TimestampMs, TraderPdaIndex, Utf8Bytes,
  rest::trader::{
    CollateralHistoryV2Response, CollateralTotals, FundingHistoryResponse,
    FundingHourlyHistoryResponse, LiquidationHistoryResponse, MarketPnl, Notification,
    NotificationsAckRequest, OrderHistoryV2, PnlSummary, PortfolioValuePoint, Position,
    PositionEventsResponse, PositionListResponse, PositionSeries, PositionTradesResponse,
    TradeHistoryResponse, TraderCapabilities, TraderStateSnapshotResponse, TraderView,
    TwapSnapshot,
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
      encode_path_with_two_segments, validate_non_empty_segment,
    },
    codec::{JsonCodec, decode_phoenix_empty, decode_phoenix_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};

/// `GET /v1/view/trader/{pubkey}` — fetches a trader's current margin view by trader PDA pubkey.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetTraderView {
  /// On-chain `Trader` PDA account public key.
  pubkey: Pubkey,
}

impl HttpOperation for GetTraderView {
  type Response = TraderView;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.pubkey.to_string();
    let path = encode_path_with_segment("/v1/view/trader/", &key);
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

/// `GET /v1/view/trader-capabilities` — fetches the static catalog of trader capability
/// descriptors.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetTraderCapabilities;

impl HttpOperation for GetTraderCapabilities {
  type Response = TraderCapabilities;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      "/v1/view/trader-capabilities",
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

/// `GET /v1/trader/state/{authority_pubkey}` — fetches trader state snapshot by wallet authority
/// pubkey.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct GetTraderState {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Optional trader PDA derivation index (`0` default).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  trader_pda_index: Option<TraderPdaIndex>,
}

impl HttpOperation for GetTraderState {
  type Response = TraderStateSnapshotResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.authority.to_string();
    let path = encode_path_with_segment("/v1/trader/state/", &key);
    let mut qb = QueryBuilder::new();
    if let Some(idx) = self.trader_pda_index {
      qb.push_u16("traderPdaIndex", u16::from(idx.get()));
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

/// `GET /v1/trader/{authority}/twap` — fetches Flicker on-chain TWAP account snapshot for an
/// authority wallet.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct GetTraderTwap {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Optional trader PDA derivation index (`traderPdaIndex`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional trader subaccount index filter (`traderSubaccountIndex`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  trader_subaccount_index: Option<SubaccountIndex>,
  /// Optional perpetual market asset ID filter (`assetId`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  asset_id: Option<AssetId>,
}

impl HttpOperation for GetTraderTwap {
  type Response = TwapSnapshot;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.authority.to_string();
    let path = encode_path_with_middle_segment("/v1/trader/", &key, "/twap");
    let mut qb = QueryBuilder::new();
    if let Some(idx) = self.trader_pda_index {
      qb.push_u16("traderPdaIndex", u16::from(idx.get()));
    }
    if let Some(sub) = self.trader_subaccount_index {
      qb.push_u16("traderSubaccountIndex", u16::from(sub.get()));
    }
    if let Some(asset_id) = self.asset_id {
      qb.push_u64("assetId", u64::from(asset_id.get()));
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

/// `GET /v1/users/{user_pubkey}/positions` — lists open/historical positions for a user wallet.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct ListUserPositions {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Required trader PDA derivation index (`traderPdaIndex`).
  #[view(get(const))]
  trader_pda_index: TraderPdaIndex,
  /// Optional market ticker symbol filter (`marketSymbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  market_symbol: Option<MarketSymbol>,
  /// Optional lifecycle status filter (`status`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  status: Option<PositionStatus>,
  /// Optional page size limit (max `50`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u32>,
  /// Optional pagination cursor (`nextCursor` of a previous page).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for ListUserPositions {
  type Response = PositionListResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.user_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/users/", &key, "/positions");
    let mut qb = QueryBuilder::new();
    qb.push_u16("traderPdaIndex", u16::from(self.trader_pda_index.get()));
    if let Some(symbol) = &self.market_symbol {
      qb.push_str("marketSymbol", symbol.as_str());
    }
    if let Some(status) = self.status {
      qb.push_str("status", status.as_str());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", u64::from(limit));
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/traders/{trader_pubkey}/pnl` — fetches cumulative PnL time-series points.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct GetTraderPnl {
  /// Trader PDA public key.
  trader_pubkey: Pubkey,
  /// Optional sampling resolution (`1m`, `5m`, `15m`, `1h`, `4h`, `1d`, `1w`, `1M`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  resolution: Option<PnlResolution>,
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  end_time: Option<TimestampMs>,
  /// Optional maximum number of data points (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  limit: Option<u64>,
}

impl HttpOperation for GetTraderPnl {
  type Response = ThinVec<PnlSummary>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/pnl");
    let mut qb = QueryBuilder::new();
    if let Some(res) = self.resolution {
      qb.push_str("resolution", res.as_str());
    }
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

/// `GET /v1/traders/{trader_pubkey}/pnl/markets` — fetches per-market PnL series breakdown.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetTraderMarketPnl {
  /// Trader PDA public key.
  #[view(get(const))]
  trader_pubkey: Pubkey,
  /// Required sampling resolution (`1m`, `5m`, `15m`, `1h`, `4h`, `1d`).
  #[view(get(const))]
  resolution: PnlResolution,
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end_time: Option<TimestampMs>,
  /// Optional maximum points per market (`limit`, max `1000`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional comma-separated list of market symbols (`symbols`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  symbols: Option<Utf8Bytes>,
}

impl HttpOperation for GetTraderMarketPnl {
  type Response = ThinVec<MarketPnl>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/pnl/markets");
    let mut qb = QueryBuilder::new();
    qb.push_str("resolution", self.resolution.as_str());
    if let Some(start_time) = self.start_time {
      qb.push_i64("startTime", start_time.as_millis());
    }
    if let Some(end_time) = self.end_time {
      qb.push_i64("endTime", end_time.as_millis());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(symbols) = &self.symbols {
      qb.push_str("symbols", symbols.as_str());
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

/// `GET /v1/traders/{trader_pubkey}/portfolio-values` — fetches historical portfolio equity
/// samples.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct GetTraderPortfolioValues {
  /// Trader PDA public key.
  trader_pubkey: Pubkey,
  /// Required sampling resolution (`1m`, `5m`, `15m`, `1h`, `4h`, `1d`, `1w`, `1M`).
  resolution: PnlResolution,
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  end_time: Option<TimestampMs>,
  /// Optional maximum data points (`limit`, max `2000`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  limit: Option<u64>,
}

impl HttpOperation for GetTraderPortfolioValues {
  type Response = ThinVec<PortfolioValuePoint>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/portfolio-values");
    let mut qb = QueryBuilder::new();
    qb.push_str("resolution", self.resolution.as_str());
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

/// `GET /v1/users/{user_pubkey}/collateral-totals` — fetches cumulative deposit/withdrawal totals.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetUserCollateralTotals {
  /// User wallet authority public key.
  pubkey: Pubkey,
}

impl HttpOperation for GetUserCollateralTotals {
  type Response = CollateralTotals;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/users/", &key, "/collateral-totals");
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

/// `GET /v1/users/{user_pubkey}/liquidation-history` — fetches forced liquidation history.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetUserLiquidationHistory {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Optional trader PDA index (`pdaIndex`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  pda_index: Option<TraderPdaIndex>,
  /// Optional subaccount index (`subaccountIndex`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  subaccount_index: Option<SubaccountIndex>,
  /// Optional market symbol filter (`symbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  symbol: Option<MarketSymbol>,
  /// Optional page size limit (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetUserLiquidationHistory {
  type Response = LiquidationHistoryResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.user_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/users/", &key, "/liquidation-history");
    let mut qb = QueryBuilder::new();
    if let Some(pda) = self.pda_index {
      qb.push_u16("pdaIndex", u16::from(pda.get()));
    }
    if let Some(sub) = self.subaccount_index {
      qb.push_u16("subaccountIndex", u16::from(sub.get()));
    }
    if let Some(symbol) = &self.symbol {
      qb.push_str("symbol", symbol.as_str());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/trader/{authority}/funding-history` — fetches trader funding payment history.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetTraderFundingHistory {
  /// Trader wallet authority public key.
  #[view(get(const))]
  authority: Pubkey,
  /// Optional trader PDA index (`traderPdaIndex`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional market symbol filter (`symbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  symbol: Option<MarketSymbol>,
  /// Optional inclusive start timestamp in Unix milliseconds (`startTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  start_time: Option<TimestampMs>,
  /// Optional inclusive end timestamp in Unix milliseconds (`endTime`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  end_time: Option<TimestampMs>,
  /// Optional page size limit (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetTraderFundingHistory {
  type Response = FundingHistoryResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.authority.to_string();
    let path = encode_path_with_middle_segment("/v1/trader/", &key, "/funding-history");
    let mut qb = QueryBuilder::new();
    if let Some(pda) = self.trader_pda_index {
      qb.push_u16("traderPdaIndex", u16::from(pda.get()));
    }
    if let Some(symbol) = &self.symbol {
      qb.push_str("symbol", symbol.as_str());
    }
    if let Some(start_time) = self.start_time {
      qb.push_i64("startTime", start_time.as_millis());
    }
    if let Some(end_time) = self.end_time {
      qb.push_i64("endTime", end_time.as_millis());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/users/{user_pubkey}/funding-hourly` — fetches hourly funding ledger for a user.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetUserFundingHourly {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Optional trader PDA index (`traderPdaIndex`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional market symbol filter (`symbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  symbol: Option<MarketSymbol>,
  /// Optional page size limit (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetUserFundingHourly {
  type Response = FundingHourlyHistoryResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.user_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/users/", &key, "/funding-hourly");
    let mut qb = QueryBuilder::new();
    if let Some(pda) = self.trader_pda_index {
      qb.push_u16("traderPdaIndex", u16::from(pda.get()));
    }
    if let Some(symbol) = &self.symbol {
      qb.push_str("symbol", symbol.as_str());
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/trader/{authority}/collateral-history-v2` — fetches paginated collateral ledger v2
/// entries.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetTraderCollateralHistoryV2 {
  /// Trader wallet authority public key.
  #[view(get(const))]
  authority: Pubkey,
  /// Required page size limit (`limit`).
  #[view(get(const))]
  limit: u64,
  /// Optional trader PDA index (`pdaIndex`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  pda_index: Option<TraderPdaIndex>,
  /// Optional bidirectional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
  /// Optional forward cursor (`nextCursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  next_cursor: Option<Utf8Bytes>,
  /// Optional backward cursor (`prevCursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  prev_cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetTraderCollateralHistoryV2 {
  type Response = CollateralHistoryV2Response;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.authority.to_string();
    let path = encode_path_with_middle_segment("/v1/trader/", &key, "/collateral-history-v2");
    let mut qb = QueryBuilder::new();
    qb.push_u64("limit", self.limit);
    if let Some(pda) = self.pda_index {
      qb.push_u16("pdaIndex", u16::from(pda.get()));
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
    }
    if let Some(next_cursor) = &self.next_cursor {
      qb.push_str("nextCursor", next_cursor.as_str());
    }
    if let Some(prev_cursor) = &self.prev_cursor {
      qb.push_str("prevCursor", prev_cursor.as_str());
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

/// `GET /v1/users/{user_pubkey}/trades_v2` — fetches v2 trade fill history by user wallet.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetUserTradesV2 {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Required trader PDA index (`trader_pda_index`).
  #[view(get(const))]
  trader_pda_index: TraderPdaIndex,
  /// Optional market symbol filter (`market_symbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  market_symbol: Option<MarketSymbol>,
  /// Optional subaccount index filter (`subaccount_index`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  subaccount_index: Option<SubaccountIndex>,
  /// Optional page size limit (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetUserTradesV2 {
  type Response = TradeHistoryResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.user_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/users/", &key, "/trades_v2");
    let mut qb = QueryBuilder::new();
    qb.push_u16("trader_pda_index", u16::from(self.trader_pda_index.get()));
    if let Some(symbol) = &self.market_symbol {
      qb.push_str("market_symbol", symbol.as_str());
    }
    if let Some(sub) = self.subaccount_index {
      qb.push_u16("subaccount_index", u16::from(sub.get()));
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/traders/{trader_pubkey}/trades_v2` — fetches v2 trade fill history by trader PDA.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetTraderTradesV2 {
  /// Trader PDA public key.
  #[view(get(const))]
  trader_pubkey: Pubkey,
  /// Optional market symbol filter (`market_symbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  market_symbol: Option<MarketSymbol>,
  /// Optional trader PDA index filter (`trader_pda_index`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional subaccount index filter (`subaccount_index`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  subaccount_index: Option<SubaccountIndex>,
  /// Optional page size limit (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetTraderTradesV2 {
  type Response = TradeHistoryResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/trades_v2");
    let mut qb = QueryBuilder::new();
    if let Some(symbol) = &self.market_symbol {
      qb.push_str("market_symbol", symbol.as_str());
    }
    if let Some(pda) = self.trader_pda_index {
      qb.push_u16("trader_pda_index", u16::from(pda.get()));
    }
    if let Some(sub) = self.subaccount_index {
      qb.push_u16("subaccount_index", u16::from(sub.get()));
    }
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/users/{user_pubkey}/orders_v2` — fetches cursor-paginated order history by user wallet.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetUserOrdersV2 {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Required top-level page size limit (`limit`, max `1000`).
  #[view(get(const))]
  limit: u64,
  /// Optional market symbol filter (`market_symbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  market_symbol: Option<MarketSymbol>,
  /// Optional pagination cursor returned by a previous page (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
  /// Optional flag to group TWAP child fills under their parent (`organize_twap_orders`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  organize_twap_orders: Option<bool>,
}

impl HttpOperation for GetUserOrdersV2 {
  type Response = OrderHistoryV2;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.user_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/users/", &key, "/orders_v2");
    let mut qb = QueryBuilder::new();
    qb.push_u64("limit", self.limit);
    if let Some(symbol) = &self.market_symbol {
      qb.push_str("market_symbol", symbol.as_str());
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
    }
    if let Some(organize) = self.organize_twap_orders {
      qb.push_str(
        "organize_twap_orders",
        if organize { "true" } else { "false" },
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

/// `GET /v1/traders/{trader_pubkey}/orders_v2` — fetches cursor-paginated order history by trader
/// PDA pubkey.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetTraderOrdersV2 {
  /// Trader PDA public key.
  #[view(get(const))]
  trader_pubkey: Pubkey,
  /// Required top-level page size limit (`limit`, max `1000`).
  #[view(get(const))]
  limit: u64,
  /// Optional market symbol filter (`market_symbol`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  market_symbol: Option<MarketSymbol>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
  /// Optional flag to group TWAP child fills under their parent (`organize_twap_orders`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  organize_twap_orders: Option<bool>,
}

impl HttpOperation for GetTraderOrdersV2 {
  type Response = OrderHistoryV2;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/orders_v2");
    let mut qb = QueryBuilder::new();
    qb.push_u64("limit", self.limit);
    if let Some(symbol) = &self.market_symbol {
      qb.push_str("market_symbol", symbol.as_str());
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
    }
    if let Some(organize) = self.organize_twap_orders {
      qb.push_str(
        "organize_twap_orders",
        if organize { "true" } else { "false" },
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

/// `GET /v1/positions/{position_id}` — fetches one position by position identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetPosition {
  /// Target position identifier.
  #[view(new(into))]
  position_id: PositionId,
}

impl HttpOperation for GetPosition {
  type Response = Position;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let id = validate_non_empty_segment("position_id", self.position_id.as_str())?;
    let path = encode_path_with_segment("/v1/positions/", id);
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

/// `GET /v1/users/{user_pubkey}/positions/{position_id}/events` — fetches lifecycle events for a
/// position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetPositionEvents {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Target position identifier.
  #[view(new(into))]
  position_id: PositionId,
  /// Required trader PDA derivation index (`traderPdaIndex`).
  #[view(get(const))]
  trader_pda_index: TraderPdaIndex,
  /// Optional page size limit (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetPositionEvents {
  type Response = PositionEventsResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let user = self.user_pubkey.to_string();
    let id = validate_non_empty_segment("position_id", self.position_id.as_str())?;
    let path = encode_path_with_two_segments("/v1/users/", &user, "/positions/", id, "/events");
    let mut qb = QueryBuilder::new();
    qb.push_u16("traderPdaIndex", u16::from(self.trader_pda_index.get()));
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/users/{user_pubkey}/positions/{position_id}/trades` — fetches trade fills associated
/// with a position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetPositionTrades {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Target position identifier.
  #[view(new(into))]
  position_id: PositionId,
  /// Required trader PDA derivation index (`traderPdaIndex`).
  #[view(get(const))]
  trader_pda_index: TraderPdaIndex,
  /// Optional page size limit (`limit`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
  /// Optional pagination cursor (`cursor`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
}

impl HttpOperation for GetPositionTrades {
  type Response = PositionTradesResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let user = self.user_pubkey.to_string();
    let id = validate_non_empty_segment("position_id", self.position_id.as_str())?;
    let path = encode_path_with_two_segments("/v1/users/", &user, "/positions/", id, "/trades");
    let mut qb = QueryBuilder::new();
    qb.push_u16("traderPdaIndex", u16::from(self.trader_pda_index.get()));
    if let Some(limit) = self.limit {
      qb.push_u64("limit", limit);
    }
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/users/{user_pubkey}/positions/{position_id}/series` — fetches equity/PnL time-series
/// samples for a position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetPositionSeries {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Target position identifier.
  #[view(new(into))]
  position_id: PositionId,
  /// Required trader PDA derivation index (`traderPdaIndex`).
  #[view(get(const))]
  trader_pda_index: TraderPdaIndex,
  /// Optional point spacing resolution (`1m`, `5m`, `15m`, `1h`, `4h`, `1d`).
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  resolution: Option<PositionSeriesResolution>,
}

impl HttpOperation for GetPositionSeries {
  type Response = PositionSeries;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let user = self.user_pubkey.to_string();
    let id = validate_non_empty_segment("position_id", self.position_id.as_str())?;
    let path = encode_path_with_two_segments("/v1/users/", &user, "/positions/", id, "/series");
    let mut qb = QueryBuilder::new();
    qb.push_u16("traderPdaIndex", u16::from(self.trader_pda_index.get()));
    if let Some(resolution) = self.resolution {
      qb.push_str("resolution", resolution.as_str());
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

/// `GET /v1/traders/{trader_pubkey}/notifications` — lists authenticated trader notifications
/// (requires Bearer JWT).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct ListNotifications {
  /// Trader PDA public key.
  trader_pubkey: Pubkey,
}

impl HttpOperation for ListNotifications {
  type Response = ThinVec<Notification>;
  const REQUIRES_AUTH: bool = true;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/notifications");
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

/// `POST /v1/traders/{trader_pubkey}/notifications/ack/notifications` — acknowledges specific
/// notification IDs (requires Bearer JWT).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct AckNotifications {
  /// Trader PDA public key.
  #[view(get(const))]
  trader_pubkey: Pubkey,
  /// Acknowledgement payload naming specific notification IDs.
  request: NotificationsAckRequest,
}

impl HttpOperation for AckNotifications {
  type Response = Empty;
  const REQUIRES_AUTH: bool = true;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path =
      encode_path_with_middle_segment("/v1/traders/", &key, "/notifications/ack/notifications");
    let bytes = codec.encode_vec(&self.request)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      path,
      EncodedBody::Json(bytes),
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
    decode_phoenix_empty(codec, status, body)
  }
}

/// `POST /v1/traders/{trader_pubkey}/notifications/ack/up-to` — acknowledges all notifications at
/// or before `up_to_timestamp` (requires Bearer JWT).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct AckNotificationsUpTo {
  /// Trader PDA public key.
  #[view(get(const))]
  trader_pubkey: Pubkey,
  /// Acknowledgement payload specifying `up_to_timestamp`.
  request: NotificationsAckRequest,
}

impl HttpOperation for AckNotificationsUpTo {
  type Response = Empty;
  const REQUIRES_AUTH: bool = true;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/notifications/ack/up-to");
    let bytes = codec.encode_vec(&self.request)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      path,
      EncodedBody::Json(bytes),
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
    decode_phoenix_empty(codec, status, body)
  }
}
