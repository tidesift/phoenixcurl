//! Ed25519 challenge-response JWT authentication and JWKS wire models (`/v1/auth/*`).
//!
//! Secret bearer tokens (`access_token`, `refresh_token`, `privy_token`) are redacted in `Debug`
//! output so credentials are never printed to logs.

use core::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  ids::NonceId,
  solana::{Pubkey, Signature},
};

/// Challenge nonce returned by `GET /v1/auth/nonce?wallet_pubkey=<b58>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AuthNonce {
  /// Unique challenge nonce identifier echoed in [`WalletLoginRequest`].
  nonce_id: NonceId,
  /// Exact UTF-8 message bytes to Ed25519-sign.
  #[view(get(const = false))]
  message: Utf8Bytes,
  /// Optional RFC 3339 challenge expiration timestamp.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  expires_at: Option<Utf8Bytes>,
}

/// Request payload for `POST /v1/auth/login/wallet`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WalletLoginRequest {
  /// Signer's Solana wallet public key (Base58).
  wallet_pubkey: Pubkey,
  /// Base58-encoded Ed25519 signature over `AuthNonce::message`.
  signature: Signature,
  /// Challenge nonce identifier issued by `GET /v1/auth/nonce`.
  nonce_id: NonceId,
}

/// Request payload for `POST /v1/auth/wallet/transaction-challenge` (hardware-wallet memo flow).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WalletTransactionChallengeRequest {
  /// Hardware wallet public key requesting a signable memo transaction.
  wallet_pubkey: Pubkey,
}

/// Response payload for `POST /v1/auth/wallet/transaction-challenge`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WalletTransactionChallengeResponse {
  /// Challenge nonce identifier.
  nonce_id: NonceId,
  /// Base64-encoded unsigned Solana memo transaction to sign.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(alias = "unsigned_transaction"))]
  transaction: Utf8Bytes,
  /// Optional RFC 3339 challenge expiration timestamp.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  expires_at: Option<Utf8Bytes>,
}

/// Request payload for `POST /v1/auth/login/wallet/transaction`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WalletTransactionLoginRequest {
  /// Signer's Solana wallet public key.
  wallet_pubkey: Pubkey,
  /// Challenge nonce identifier.
  nonce_id: NonceId,
  /// Base64-encoded signed Solana memo transaction.
  #[view(new(into), get(const = false))]
  signed_transaction: Utf8Bytes,
}

/// Request payload for `POST /v1/auth/login/service/challenge`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ServiceChallengeRequest {
  /// Registered service account identifier.
  #[view(new(into), get(const = false))]
  service_id: Utf8Bytes,
}

/// Response payload for `POST /v1/auth/login/service/challenge`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ServiceChallengeResponse {
  /// Unique challenge nonce identifier.
  nonce_id: NonceId,
  /// Exact UTF-8 message bytes to Ed25519-sign.
  #[view(get(const = false))]
  message: Utf8Bytes,
  /// Optional RFC 3339 expiration timestamp.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  expires_at: Option<Utf8Bytes>,
}

/// Request payload for `POST /v1/auth/login/service`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ServiceLoginRequest {
  /// Registered service account identifier.
  #[view(new(into), get(const = false))]
  service_id: Utf8Bytes,
  /// Base58-encoded Ed25519 signature over the service challenge message.
  signature: Signature,
  /// Challenge nonce identifier.
  nonce_id: NonceId,
}

/// Request payload for `POST /v1/auth/login/privy`.
///
/// The `Debug` implementation redacts `identity_token`.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PrivyLoginRequest {
  /// Privy identity JWT token.
  #[view(new(into), get(const = false))]
  identity_token: Utf8Bytes,
}

impl fmt::Debug for PrivyLoginRequest {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("PrivyLoginRequest")
      .field("identity_token", &"[REDACTED]")
      .finish()
  }
}

/// JWT session token bundle returned by `/v1/auth/login/*` and `POST /v1/auth/refresh`.
///
/// Refresh tokens are single-use (7-day TTL); rotating yields a fresh pair while the previous
/// `access_token` remains valid for a 30-second grace window. The `Debug` implementation redacts
/// both `access_token` and `refresh_token`.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AuthSession {
  /// Authorization header scheme (typically `"Bearer"`).
  #[view(get(const = false))]
  token_type: Utf8Bytes,
  /// Short-lived JWT access token (`expires_in` seconds, typically `900`).
  #[view(get(const = false))]
  access_token: Utf8Bytes,
  /// Access token TTL in seconds (`900`).
  expires_in: u64,
  /// Single-use refresh token (`refresh_expires_in` seconds, typically `604800`).
  #[view(get(const = false))]
  refresh_token: Utf8Bytes,
  /// Refresh token TTL in seconds (`604800`).
  refresh_expires_in: u64,
  /// Optional proof-of-possession key bound to this session.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pop_key: Option<Utf8Bytes>,
}

impl fmt::Debug for AuthSession {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("AuthSession")
      .field("token_type", &self.token_type)
      .field("access_token", &"[REDACTED]")
      .field("expires_in", &self.expires_in)
      .field("refresh_token", &"[REDACTED]")
      .field("refresh_expires_in", &self.refresh_expires_in)
      .finish()
  }
}

/// Request payload for `POST /v1/auth/refresh` and `POST /v1/auth/logout`.
///
/// The `Debug` implementation redacts `refresh_token`.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RefreshTokenRequest {
  /// Single-use refresh token to rotate or revoke.
  #[view(new(into), get(const = false))]
  refresh_token: Utf8Bytes,
}

impl fmt::Debug for RefreshTokenRequest {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("RefreshTokenRequest")
      .field("refresh_token", &"[REDACTED]")
      .finish()
  }
}

/// Single JSON Web Key entry returned by `GET /v1/auth/jwks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct JwkKey {
  /// Key type (`"OKP"`, `"RSA"`, `"EC"`).
  #[view(get(const = false))]
  kty: Utf8Bytes,
  /// Key identifier (`kid`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  kid: Option<Utf8Bytes>,
  /// Key usage (`"sig"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "use", default, skip_serializing_if = "Option::is_none")
  )]
  key_use: Option<Utf8Bytes>,
  /// Cryptographic algorithm (`"EdDSA"`, `"RS256"`, `"ES256"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  alg: Option<Utf8Bytes>,
  /// Elliptic curve name (`"Ed25519"`, `"P-256"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  crv: Option<Utf8Bytes>,
  /// Base64url-encoded public key X coordinate.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  x: Option<Utf8Bytes>,
  /// Base64url-encoded public key Y coordinate (EC keys).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  y: Option<Utf8Bytes>,
  /// Base64url-encoded RSA modulus.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  n: Option<Utf8Bytes>,
  /// Base64url-encoded RSA public exponent.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  e: Option<Utf8Bytes>,
}

/// JSON Web Key Set response returned by `GET /v1/auth/jwks`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct JwksResponse {
  /// Public verification keys currently active for Phoenix JWT signatures.
  #[view(get(const = false))]
  keys: ThinVec<JwkKey>,
}
