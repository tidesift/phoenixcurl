//! Trader state, capabilities, positions, PnL, order/trade/collateral/funding history, TWAP, and
//! authenticated notification REST operations.

#[cfg(feature = "serde")]
use std::string::ToString as _;

use phoenixcurl_types::{
  Empty, PositionId, Pubkey, ThinVec, TraderPdaIndex, Utf8Bytes,
  rest::trader::{
    CollateralHistoryEntry, CollateralTotals, FundingHistoryEntry, LiquidationRecord, MarketPnl,
    Notification, NotificationsAckRequest, OrderHistoryV2, PnlSummary, PortfolioValuePoint,
    Position, PositionEvent, PositionSeriesPoint, TradeRecord, TraderCapabilities, TraderState,
    TwapOrderRecord,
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
    codec::{JsonCodec, decode_phoenix_empty, decode_phoenix_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};

/// `GET /v1/view/trader/{pubkey}` — fetches a trader's current state by trader account pubkey.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetTraderView {
  /// On-chain `Trader` PDA account public key.
  pubkey: Pubkey,
}

impl HttpOperation for GetTraderView {
  type Response = TraderState;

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

/// `GET /v1/view/trader-capabilities` — fetches registration and trading capabilities for an
/// authority wallet.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetTraderCapabilities {
  /// Trader wallet authority public key.
  authority: Pubkey,
}

impl HttpOperation for GetTraderCapabilities {
  type Response = TraderCapabilities;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new();
    let key = self.authority.to_string();
    qb.push_str("authority", &key);
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish("/v1/view/trader-capabilities"),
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

/// `GET /v1/trader/state/{authority_pubkey}` — fetches trader state by wallet authority pubkey.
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
  type Response = TraderState;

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

/// `GET /v1/trader/{authority}/twap` — lists Flicker on-chain TWAP orders for an authority wallet.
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
  /// Optional trader PDA derivation index.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  trader_pda_index: Option<TraderPdaIndex>,
}

impl HttpOperation for GetTraderTwap {
  type Response = ThinVec<TwapOrderRecord>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.authority.to_string();
    let path = encode_path_with_middle_segment("/v1/trader/", &key, "/twap");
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

macro_rules! pubkey_get_op {
  ($(#[$meta:meta])* $name:ident, $prefix:literal, $suffix:literal, $resp:ty) => {
    $(#[$meta])*
    #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
    #[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
    pub struct $name {
      /// Target user, authority, or trader Solana public key.
      pubkey: Pubkey,
    }

    impl HttpOperation for $name {
      type Response = $resp;

      #[cfg(feature = "serde")]
      fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
        let key = self.pubkey.to_string();
        let path = encode_path_with_middle_segment($prefix, &key, $suffix);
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
  };
}

pubkey_get_op!(
  /// `GET /v1/users/{user_pubkey}/positions` — lists open positions for a user wallet.
  ListUserPositions,
  "/v1/users/",
  "/positions",
  ThinVec<Position>
);

pubkey_get_op!(
  /// `GET /v1/traders/{trader_pubkey}/pnl` — fetches aggregate realized/unrealized PnL summary.
  GetTraderPnl,
  "/v1/traders/",
  "/pnl",
  PnlSummary
);

pubkey_get_op!(
  /// `GET /v1/traders/{trader_pubkey}/pnl/markets` — fetches per-market PnL breakdown.
  GetTraderMarketPnl,
  "/v1/traders/",
  "/pnl/markets",
  ThinVec<MarketPnl>
);

pubkey_get_op!(
  /// `GET /v1/traders/{trader_pubkey}/portfolio-values` — fetches historical portfolio equity
  /// points.
  GetTraderPortfolioValues,
  "/v1/traders/",
  "/portfolio-values",
  ThinVec<PortfolioValuePoint>
);

pubkey_get_op!(
  /// `GET /v1/users/{user_pubkey}/collateral-totals` — fetches cumulative deposit/withdrawal
  /// totals.
  GetUserCollateralTotals,
  "/v1/users/",
  "/collateral-totals",
  CollateralTotals
);

pubkey_get_op!(
  /// `GET /v1/users/{user_pubkey}/liquidation-history` — fetches forced liquidation history.
  GetUserLiquidationHistory,
  "/v1/users/",
  "/liquidation-history",
  ThinVec<LiquidationRecord>
);

pubkey_get_op!(
  /// `GET /v1/trader/{authority}/funding-history` — fetches trader funding payment history.
  GetTraderFundingHistory,
  "/v1/trader/",
  "/funding-history",
  ThinVec<FundingHistoryEntry>
);

pubkey_get_op!(
  /// `GET /v1/users/{user_pubkey}/funding-hourly` — fetches hourly funding ledger for a user.
  GetUserFundingHourly,
  "/v1/users/",
  "/funding-hourly",
  ThinVec<FundingHistoryEntry>
);

pubkey_get_op!(
  /// `GET /v1/trader/{authority}/collateral-history-v2` — fetches collateral ledger v2 entries.
  GetTraderCollateralHistoryV2,
  "/v1/trader/",
  "/collateral-history-v2",
  ThinVec<CollateralHistoryEntry>
);

pubkey_get_op!(
  /// `GET /v1/users/{user_pubkey}/trades_v2` — fetches v2 trade fill history by user wallet.
  GetUserTradesV2,
  "/v1/users/",
  "/trades_v2",
  ThinVec<TradeRecord>
);

pubkey_get_op!(
  /// `GET /v1/traders/{trader_pubkey}/trades_v2` — fetches v2 trade fill history by trader PDA.
  GetTraderTradesV2,
  "/v1/traders/",
  "/trades_v2",
  ThinVec<TradeRecord>
);

/// `GET /v1/users/{user_pubkey}/orders_v2` — fetches cursor-paginated order history by user wallet.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetUserOrdersV2 {
  /// User wallet authority public key.
  #[view(get(const))]
  user_pubkey: Pubkey,
  /// Optional pagination cursor returned by a previous page.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
  /// Optional page size limit.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetUserOrdersV2 {
  type Response = OrderHistoryV2;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.user_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/users/", &key, "/orders_v2");
    let mut qb = QueryBuilder::new();
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /v1/traders/{trader_pubkey}/orders_v2` — fetches cursor-paginated order history by trader
/// PDA pubkey.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetTraderOrdersV2 {
  /// Trader PDA public key.
  #[view(get(const))]
  trader_pubkey: Pubkey,
  /// Optional pagination cursor.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  cursor: Option<Utf8Bytes>,
  /// Optional page size limit.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  limit: Option<u64>,
}

impl HttpOperation for GetTraderOrdersV2 {
  type Response = OrderHistoryV2;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.trader_pubkey.to_string();
    let path = encode_path_with_middle_segment("/v1/traders/", &key, "/orders_v2");
    let mut qb = QueryBuilder::new();
    if let Some(cursor) = &self.cursor {
      qb.push_str("cursor", cursor.as_str());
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

/// `GET /positions/{position_id}/events` — fetches lifecycle events for a position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetPositionEvents {
  /// Target position identifier.
  #[view(new(into))]
  position_id: PositionId,
}

impl HttpOperation for GetPositionEvents {
  type Response = ThinVec<PositionEvent>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let id = validate_non_empty_segment("position_id", self.position_id.as_str())?;
    let path = encode_path_with_middle_segment("/positions/", id, "/events");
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

/// `GET /positions/{position_id}/trades` — fetches trade fills associated with a position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetPositionTrades {
  /// Target position identifier.
  #[view(new(into))]
  position_id: PositionId,
}

impl HttpOperation for GetPositionTrades {
  type Response = ThinVec<TradeRecord>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let id = validate_non_empty_segment("position_id", self.position_id.as_str())?;
    let path = encode_path_with_middle_segment("/positions/", id, "/trades");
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

/// `GET /positions/{position_id}/series` — fetches equity/PnL time-series samples for a position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetPositionSeries {
  /// Target position identifier.
  #[view(new(into))]
  position_id: PositionId,
}

impl HttpOperation for GetPositionSeries {
  type Response = ThinVec<PositionSeriesPoint>;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let id = validate_non_empty_segment("position_id", self.position_id.as_str())?;
    let path = encode_path_with_middle_segment("/positions/", id, "/series");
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
