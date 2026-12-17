//! Phoenix Eternal JWT authentication challenge, login, refresh, logout, and JWKS REST operations
//! (`/v1/auth/*`).

#[cfg(feature = "serde")]
use std::string::ToString as _;

use phoenixcurl_types::{
  Empty, Pubkey,
  rest::auth::{
    AuthNonce, AuthSession, JwksResponse, PrivyLoginRequest, RefreshTokenRequest,
    ServiceChallengeRequest, ServiceChallengeResponse, ServiceLoginRequest, WalletLoginRequest,
    WalletTransactionChallengeRequest, WalletTransactionChallengeResponse,
    WalletTransactionLoginRequest,
  },
};
use vitrina::View;

use crate::http::operation::HttpOperation;
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::{EncodedBody, QueryBuilder},
    codec::{JsonCodec, decode_phoenix_empty, decode_phoenix_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};

/// `GET /v1/auth/nonce?wallet_pubkey=<b58>` — requests a fresh wallet login challenge nonce.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetAuthNonce {
  /// Wallet authority public key requesting a login challenge.
  wallet_pubkey: Pubkey,
}

impl HttpOperation for GetAuthNonce {
  type Response = AuthNonce;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new();
    let key = self.wallet_pubkey.to_string();
    qb.push_str("wallet_pubkey", &key);
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      qb.finish("/v1/auth/nonce"),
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

macro_rules! auth_post_op {
  ($(#[$meta:meta])* $name:ident, $path:literal, $req:ty, $resp:ty) => {
    $(#[$meta])*
    #[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
    #[view(new(attrs(inline)), get(attrs(inline)))]
    pub struct $name {
      /// Authentication request payload.
      request: $req,
    }

    impl HttpOperation for $name {
      type Response = $resp;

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

auth_post_op!(
  /// `POST /v1/auth/login/wallet` — exchanges an Ed25519-signed nonce challenge for a JWT session.
  LoginWallet,
  "/v1/auth/login/wallet",
  WalletLoginRequest,
  AuthSession
);

auth_post_op!(
  /// `POST /v1/auth/wallet/transaction-challenge` — requests an unsigned Solana memo transaction
  /// challenge for hardware wallets.
  CreateWalletTransactionChallenge,
  "/v1/auth/wallet/transaction-challenge",
  WalletTransactionChallengeRequest,
  WalletTransactionChallengeResponse
);

auth_post_op!(
  /// `POST /v1/auth/login/wallet/transaction` — exchanges a signed hardware-wallet memo
  /// transaction for a JWT session.
  LoginWalletTransaction,
  "/v1/auth/login/wallet/transaction",
  WalletTransactionLoginRequest,
  AuthSession
);

auth_post_op!(
  /// `POST /v1/auth/login/service/challenge` — requests a service-account login challenge.
  CreateServiceChallenge,
  "/v1/auth/login/service/challenge",
  ServiceChallengeRequest,
  ServiceChallengeResponse
);

auth_post_op!(
  /// `POST /v1/auth/login/service` — exchanges a signed service-account challenge for a JWT
  /// session.
  LoginService,
  "/v1/auth/login/service",
  ServiceLoginRequest,
  AuthSession
);

auth_post_op!(
  /// `POST /v1/auth/login/privy` — exchanges a Privy identity token for a JWT session.
  LoginPrivy,
  "/v1/auth/login/privy",
  PrivyLoginRequest,
  AuthSession
);

auth_post_op!(
  /// `POST /v1/auth/refresh` — rotates a single-use refresh token into a fresh JWT session pair.
  RefreshAuthSession,
  "/v1/auth/refresh",
  RefreshTokenRequest,
  AuthSession
);

/// `POST /v1/auth/logout` — revokes a refresh token and ends the session (`204 No Content`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct LogoutAuthSession {
  /// Single-use refresh token payload to revoke.
  request: RefreshTokenRequest,
}

impl HttpOperation for LogoutAuthSession {
  type Response = Empty;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    let bytes = codec.encode_vec(&self.request)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      "/v1/auth/logout",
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

/// `GET /v1/auth/jwks` — fetches active JSON Web Key Set verification keys for Phoenix JWTs.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GetJwks;

impl HttpOperation for GetJwks {
  type Response = JwksResponse;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Get,
      "/v1/auth/jwks",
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
