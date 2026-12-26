//! Exchange status, global keys, markets, multi-collateral assets, and RWA calendar operations.

use phoenixcurl_types::{
  MarketCalendarId, MarketSymbol, ThinVec,
  rest::exchange::{
    CollateralAssetsResponse, ExchangeKeys, ExchangeSnapshot, ExchangeStatus, ExchangeView,
    MarketCalendar, MarketCalendarTransition, MarketInfo,
  },
};
use vitrina::View;

use crate::http::operation::HttpOperation;
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::{
      EncodedBody, encode_path_with_middle_segment, encode_path_with_segment,
      validate_non_empty_segment,
    },
    codec::{JsonCodec, decode_phoenix_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};

macro_rules! simple_get_op {
  ($(#[$meta:meta])* $name:ident, $path:literal, $resp:ty) => {
    $(#[$meta])*
    #[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
    pub struct $name;

    impl HttpOperation for $name {
      type Response = $resp;

      #[cfg(feature = "serde")]
      fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
        Ok(EncodedRequest::new(
          Self::SURFACE,
          HttpMethod::Get,
          $path,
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

simple_get_op!(
  /// `GET /v1/view/exchange` — fetches the full public exchange view (`keys` and `markets`).
  GetExchangeView,
  "/v1/view/exchange",
  ExchangeView
);

simple_get_op!(
  /// `GET /v1/view/exchange/keys` — fetches global on-chain Solana program and PDA addresses.
  GetExchangeKeys,
  "/v1/view/exchange/keys",
  ExchangeKeys
);

simple_get_op!(
  /// `GET /v1/view/exchange/status` — fetches current exchange operational status.
  GetExchangeStatus,
  "/v1/view/exchange/status",
  ExchangeStatus
);

simple_get_op!(
  /// `GET /v1/exchange/snapshot` — fetches the latest exchange snapshot.
  GetExchangeSnapshot,
  "/v1/exchange/snapshot",
  ExchangeSnapshot
);

simple_get_op!(
  /// `GET /v1/collateral/assets` — lists supported multi-collateral assets and weights.
  GetCollateralAssets,
  "/v1/collateral/assets",
  CollateralAssetsResponse
);

simple_get_op!(
  /// `GET /v1/view/exchange/markets` — lists all active Phoenix Eternal perpetual markets.
  ListMarkets,
  "/v1/view/exchange/markets",
  ThinVec<MarketInfo>
);

simple_get_op!(
  /// `GET /v1/market/commodity-calendar` — fetches the commodity RWA market trading calendar.
  GetCommodityCalendar,
  "/v1/market/commodity-calendar",
  MarketCalendar
);

simple_get_op!(
  /// `GET /v1/market/next-commodity-market-transition` — fetches the next commodity session
  /// transition.
  GetNextCommodityTransition,
  "/v1/market/next-commodity-market-transition",
  MarketCalendarTransition
);

/// `GET /v1/view/exchange/market/{symbol}` — fetches specification metadata for one perpetual
/// market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetMarket {
  /// Target market ticker symbol (for example, `"SOL"`).
  #[view(new(into))]
  symbol: MarketSymbol,
}

impl HttpOperation for GetMarket {
  type Response = MarketInfo;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_segment("/v1/view/exchange/market/", symbol);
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

/// `GET /v1/market/{symbol}/market-calendar` — fetches the RWA trading calendar for one market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetMarketCalendar {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
}

impl HttpOperation for GetMarketCalendar {
  type Response = MarketCalendar;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path = encode_path_with_middle_segment("/v1/market/", symbol, "/market-calendar");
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

/// `GET /v1/market/{symbol}/next-market-calendar-transition` — fetches the next session transition
/// for an RWA market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetNextMarketCalendarTransition {
  /// Target market ticker symbol.
  #[view(new(into))]
  symbol: MarketSymbol,
}

impl HttpOperation for GetNextMarketCalendarTransition {
  type Response = MarketCalendarTransition;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let symbol = validate_non_empty_segment("symbol", self.symbol.as_str())?;
    let path =
      encode_path_with_middle_segment("/v1/market/", symbol, "/next-market-calendar-transition");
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

/// `GET /v1/market-calendar/{id}` — fetches a market calendar schedule by calendar identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct GetMarketCalendarById {
  /// Target market calendar identifier.
  #[view(new(into))]
  id: MarketCalendarId,
}

impl HttpOperation for GetMarketCalendarById {
  type Response = MarketCalendar;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let id = validate_non_empty_segment("id", self.id.as_str())?;
    let path = encode_path_with_segment("/v1/market-calendar/", id);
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
