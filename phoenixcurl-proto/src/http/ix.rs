//! Server-assisted unsigned Solana transaction builders (`POST /v1/ix/*`), onboarding, invites,
//! and referral activation operations.

#[cfg(feature = "serde")]
use std::string::ToString as _;

use phoenixcurl_types::{
  Pubkey, Signature,
  rest::ix::{
    ActivateReferralTxRequest, BuildRegisterIxsRequest, BuildTxResponse,
    CancelConditionalOrderRequest, CancelStopLossOrderRequest, CollateralSwapRequest,
    InviteCheckResponse, PlaceAttachedConditionalOrderRequest,
    PlaceIsolatedLimitOrderEnhancedRequest, PlaceIsolatedLimitOrderRequest,
    PlaceIsolatedLimitOrderWithConditionalsRequest, PlaceIsolatedMarketOrderEnhancedRequest,
    PlaceIsolatedMarketOrderRequest, PlacePositionConditionalOrderRequest,
    PlaceStopLossOrderRequest, ReferralActivationPermission, SendRegisterIxsRequest,
  },
};
use vitrina::View;

use crate::http::operation::HttpOperation;
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::{EncodedBody, QueryBuilder, encode_path_with_segment},
    codec::{JsonCodec, decode_phoenix_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};

macro_rules! json_post_op {
  ($(#[$meta:meta])* $name:ident, $path:literal, $req:ty, $resp:ty, auth = $auth:expr) => {
    $(#[$meta])*
    #[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
    #[view(new(attrs(inline)), get(attrs(inline)))]
    pub struct $name {
      /// Request payload serialized as compact UTF-8 JSON.
      request: $req,
    }

    impl HttpOperation for $name {
      type Response = $resp;
      const REQUIRES_AUTH: bool = $auth;

      #[cfg(feature = "serde")]
      fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
        let bytes = codec.encode_vec(&self.request)?;
        Ok(EncodedRequest::new(
          Self::SURFACE,
          HttpMethod::Post,
          $path,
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
        decode_phoenix_response(codec, status, body)
      }
    }
  };
}

json_post_op!(
  /// `POST /v1/ix/place-isolated-limit-order` — builds an unsigned isolated limit order
  /// transaction.
  BuildIsolatedLimitOrder,
  "/v1/ix/place-isolated-limit-order",
  PlaceIsolatedLimitOrderRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/place-isolated-market-order` — builds an unsigned isolated market order
  /// transaction.
  BuildIsolatedMarketOrder,
  "/v1/ix/place-isolated-market-order",
  PlaceIsolatedMarketOrderRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/place-isolated-limit-order-enhanced` — builds an unsigned enhanced isolated
  /// limit order transaction with leverage/priority fee controls.
  BuildIsolatedLimitOrderEnhanced,
  "/v1/ix/place-isolated-limit-order-enhanced",
  PlaceIsolatedLimitOrderEnhancedRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/place-isolated-market-order-enhanced` — builds an unsigned enhanced isolated
  /// market order transaction with leverage/priority fee controls.
  BuildIsolatedMarketOrderEnhanced,
  "/v1/ix/place-isolated-market-order-enhanced",
  PlaceIsolatedMarketOrderEnhancedRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/place-isolated-limit-order-with-conditionals` — builds an unsigned isolated
  /// limit order transaction with attached TP/SL legs.
  BuildIsolatedLimitOrderWithConditionals,
  "/v1/ix/place-isolated-limit-order-with-conditionals",
  PlaceIsolatedLimitOrderWithConditionalsRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/place-stop-loss-order` — builds an unsigned standalone stop-loss order
  /// transaction.
  BuildStopLossOrder,
  "/v1/ix/place-stop-loss-order",
  PlaceStopLossOrderRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/cancel-stop-loss-order` — builds an unsigned stop-loss cancellation
  /// transaction.
  BuildCancelStopLossOrder,
  "/v1/ix/cancel-stop-loss-order",
  CancelStopLossOrderRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/place-attached-conditional-order` — builds an unsigned attached TP/SL order
  /// transaction.
  BuildAttachedConditionalOrder,
  "/v1/ix/place-attached-conditional-order",
  PlaceAttachedConditionalOrderRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/place-position-conditional-order` — builds an unsigned position-level TP/SL
  /// order transaction.
  BuildPositionConditionalOrder,
  "/v1/ix/place-position-conditional-order",
  PlacePositionConditionalOrderRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/cancel-conditional-order` — builds an unsigned conditional order cancellation
  /// transaction.
  BuildCancelConditionalOrder,
  "/v1/ix/cancel-conditional-order",
  CancelConditionalOrderRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/ix/swap` — builds an authenticated unsigned spot multi-collateral swap transaction
  /// (requires Bearer JWT).
  BuildCollateralSwap,
  "/v1/ix/swap",
  CollateralSwapRequest,
  BuildTxResponse,
  auth = true
);

json_post_op!(
  /// `POST /v1/exchange/build-register-ixs` — builds unsigned trader registration instructions.
  BuildRegisterIxs,
  "/v1/exchange/build-register-ixs",
  BuildRegisterIxsRequest,
  BuildTxResponse,
  auth = false
);

json_post_op!(
  /// `POST /v1/exchange/send-register-ixs` — relays a signed trader registration transaction.
  SendRegisterIxs,
  "/v1/exchange/send-register-ixs",
  SendRegisterIxsRequest,
  Signature,
  auth = false
);

json_post_op!(
  /// `POST /v1/referral/activate-tx` — builds an unsigned referral activation transaction.
  ActivateReferralTx,
  "/v1/referral/activate-tx",
  ActivateReferralTxRequest,
  BuildTxResponse,
  auth = false
);

/// `GET /v1/invite/check/{wallet}` — checks whether a wallet is authorized to onboard while gated.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct CheckInvite {
  /// Wallet authority public key to check.
  wallet: Pubkey,
}

impl HttpOperation for CheckInvite {
  type Response = InviteCheckResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let key = self.wallet.to_string();
    let path = encode_path_with_segment("/v1/invite/check/", &key);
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

/// `GET /v1/referral/activation-permission` — checks whether a wallet can activate a referral code.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetReferralActivationPermission {
  /// Wallet authority public key.
  wallet: Pubkey,
}

impl HttpOperation for GetReferralActivationPermission {
  type Response = ReferralActivationPermission;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new();
    let key = self.wallet.to_string();
    qb.push_str("wallet", &key);
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish("/v1/referral/activation-permission"),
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
