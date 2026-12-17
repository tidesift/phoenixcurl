//! Zero-crypto JWT authentication lifecycle tracking and wallet/transaction signing boundaries for
//! Phoenix Eternal.
//!
//! Phoenix Eternal authenticates protected REST routes with `Authorization: Bearer <access_token>`
//! obtained via `/v1/auth/nonce` + `/v1/auth/login/wallet` (or hardware-wallet transaction
//! challenge / service account / Privy login). Refresh tokens are single-use (7-day TTL);
//! rotating yields a fresh pair while the previous `access_token` stays valid for a 30-second
//! grace window (`JWT_REFRESH_GRACE_WINDOW_SECS`).
//!
//! This crate intentionally carries zero cryptographic dependencies. Callers or higher layers
//! implement [`WalletChallengeSigner`] (for Ed25519 message signing) and [`TransactionSigner`]
//! (for signing server-built unsigned Solana transactions).

use core::fmt;
use std::string::String;

use phoenixcurl_types::{
  Pubkey, Signature, Utf8Bytes,
  rest::auth::{AuthSession, RefreshTokenRequest},
};
use vitrina::View;

use crate::{error::AuthError, network::JWT_REFRESH_GRACE_WINDOW_SECS};

/// Validated Bearer JWT access token with redacted `Debug` output.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(skip)]
pub struct BearerToken {
  value: Utf8Bytes,
}

impl BearerToken {
  /// Validates and wraps a raw JWT access token string (without the `"Bearer "` prefix).
  pub fn new(token: impl AsRef<str>) -> Result<Self, AuthError> {
    let trimmed = token.as_ref().trim();
    if trimmed.is_empty()
      || trimmed
        .bytes()
        .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
      return Err(AuthError::InvalidToken);
    }
    Ok(Self {
      value: Utf8Bytes::copy_from_str(trimmed),
    })
  }

  /// Returns the raw JWT access token string.
  #[inline]
  pub fn as_str(&self) -> &str {
    self.value.as_str()
  }

  /// Formats the HTTP `Authorization` header value (`"Bearer <token>"`).
  pub fn authorization_header_value(&self) -> String {
    let mut out = String::with_capacity(7 + self.value.len());
    out.push_str("Bearer ");
    out.push_str(self.value.as_str());
    out
  }
}

impl fmt::Debug for BearerToken {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_tuple("BearerToken").field(&"[REDACTED]").finish()
  }
}

/// Pure deterministic tracker for a Phoenix Eternal JWT session and its 30-second rotation grace
/// window.
///
/// Owns no system clock: callers supply Unix timestamps in seconds (`now_secs`).
#[derive(Clone, PartialEq, Eq, Default)]
pub struct JwtSessionTracker {
  active: Option<AuthSession>,
  issued_at_secs: u64,
  previous_access_token: Option<BearerToken>,
  previous_grace_until_secs: u64,
}

impl JwtSessionTracker {
  /// Creates an empty, unauthenticated [`JwtSessionTracker`].
  #[inline]
  pub const fn new() -> Self {
    Self {
      active: None,
      issued_at_secs: 0,
      previous_access_token: None,
      previous_grace_until_secs: 0,
    }
  }

  /// Creates a [`JwtSessionTracker`] seeded with an initial [`AuthSession`] obtained at
  /// `now_secs`.
  #[inline]
  pub const fn with_session(session: AuthSession, now_secs: u64) -> Self {
    Self {
      active: Some(session),
      issued_at_secs: now_secs,
      previous_access_token: None,
      previous_grace_until_secs: 0,
    }
  }

  /// Returns `true` if an active [`AuthSession`] is currently held.
  #[inline]
  pub const fn has_session(&self) -> bool {
    self.active.is_some()
  }

  /// Borrows the current [`AuthSession`], if authenticated.
  #[inline]
  pub const fn session(&self) -> Option<&AuthSession> {
    self.active.as_ref()
  }

  /// Returns the Unix timestamp in seconds when the current access token expires, if active.
  #[inline]
  pub fn access_expires_at_secs(&self) -> Option<u64> {
    self
      .active
      .as_ref()
      .map(|s| self.issued_at_secs.saturating_add(s.expires_in()))
  }

  /// Returns the Unix timestamp in seconds when the single-use refresh token expires, if active.
  #[inline]
  pub fn refresh_expires_at_secs(&self) -> Option<u64> {
    self
      .active
      .as_ref()
      .map(|s| self.issued_at_secs.saturating_add(s.refresh_expires_in()))
  }

  /// Returns `true` if there is no active session or the access token has reached expiry at
  /// `now_secs`.
  #[inline]
  pub fn is_access_expired(&self, now_secs: u64) -> bool {
    self
      .access_expires_at_secs()
      .is_none_or(|exp| now_secs >= exp)
  }

  /// Returns `true` if the access token should be proactively refreshed within `lead_secs` of
  /// expiry (provided the refresh token itself has not expired).
  #[inline]
  pub fn needs_refresh(&self, now_secs: u64, lead_secs: u64) -> bool {
    let Some(access_exp) = self.access_expires_at_secs() else {
      return false;
    };
    !self.is_refresh_expired(now_secs) && now_secs.saturating_add(lead_secs) >= access_exp
  }

  /// Returns `true` if there is no active session or the refresh token has expired at `now_secs`.
  #[inline]
  pub fn is_refresh_expired(&self, now_secs: u64) -> bool {
    self
      .refresh_expires_at_secs()
      .is_none_or(|exp| now_secs >= exp)
  }

  /// Returns the current [`BearerToken`] if an active session is installed.
  pub fn bearer_token(&self) -> Option<BearerToken> {
    self
      .active
      .as_ref()
      .and_then(|s| BearerToken::new(s.access_token()).ok())
  }

  /// Returns the previously rotated [`BearerToken`] if `now_secs` is still within Phoenix's
  /// 30-second rotation grace window.
  #[inline]
  pub fn grace_bearer_token(&self, now_secs: u64) -> Option<&BearerToken> {
    if now_secs < self.previous_grace_until_secs {
      self.previous_access_token.as_ref()
    } else {
      None
    }
  }

  /// Builds a [`RefreshTokenRequest`] for `POST /v1/auth/refresh` or `POST /v1/auth/logout` from
  /// the active session's single-use refresh token.
  pub fn refresh_request(&self) -> Result<RefreshTokenRequest, AuthError> {
    let session = self.active.as_ref().ok_or(AuthError::NoActiveSession)?;
    Ok(RefreshTokenRequest::new(Utf8Bytes::copy_from_str(
      session.refresh_token(),
    )))
  }

  /// Installs a freshly rotated [`AuthSession`] at `now_secs`, moving the previous access token
  /// into the 30-second grace window (`JWT_REFRESH_GRACE_WINDOW_SECS`).
  pub fn rotate(&mut self, now_secs: u64, next: AuthSession) {
    if let Some(prev_token) = self.bearer_token() {
      self.previous_access_token = Some(prev_token);
      self.previous_grace_until_secs = now_secs.saturating_add(JWT_REFRESH_GRACE_WINDOW_SECS);
    }
    self.active = Some(next);
    self.issued_at_secs = now_secs;
  }

  /// Clears the active session and any grace-window token (for example, on logout or a terminal
  /// refresh error such as `invalid_refresh_token`, `refresh_expired`, or `session_missing`).
  pub fn invalidate(&mut self) {
    self.active = None;
    self.issued_at_secs = 0;
    self.previous_access_token = None;
    self.previous_grace_until_secs = 0;
  }
}

impl fmt::Debug for JwtSessionTracker {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("JwtSessionTracker")
      .field("has_session", &self.active.is_some())
      .field("issued_at_secs", &self.issued_at_secs)
      .field(
        "has_previous_grace_token",
        &self.previous_access_token.is_some(),
      )
      .field("previous_grace_until_secs", &self.previous_grace_until_secs)
      .finish()
  }
}

/// Source of Bearer JWT access tokens for authenticated Phoenix Eternal REST endpoints.
pub trait AccessTokenSource {
  /// Returns the current [`BearerToken`], if authenticated.
  fn bearer_token(&self) -> Option<BearerToken>;
}

impl AccessTokenSource for JwtSessionTracker {
  #[inline]
  fn bearer_token(&self) -> Option<BearerToken> {
    JwtSessionTracker::bearer_token(self)
  }
}

impl AccessTokenSource for BearerToken {
  #[inline]
  fn bearer_token(&self) -> Option<BearerToken> {
    Some(self.clone())
  }
}

/// Zero-crypto signing boundary for Ed25519 wallet or service-account JWT login challenges
/// (`GET /v1/auth/nonce` -> `POST /v1/auth/login/wallet` and
/// `POST /v1/auth/login/service/challenge` -> `POST /v1/auth/login/service`).
pub trait WalletChallengeSigner {
  /// Returns the signer's Solana public key.
  fn pubkey(&self) -> Pubkey;

  /// Signs the exact UTF-8 challenge message bytes returned by Phoenix Eternal and returns a
  /// 64-byte Ed25519 [`Signature`].
  fn sign_challenge_message(&self, message: &[u8]) -> Result<Signature, AuthError>;
}

/// Zero-crypto signing boundary for unsigned Solana transactions returned by server-assisted
/// `/v1/ix/*`, `/v1/exchange/build-register-ixs`, `/v1/referral/activate-tx`, and
/// `/v1/auth/wallet/transaction-challenge` endpoints.
pub trait TransactionSigner {
  /// Returns the fee-payer / authority Solana public key.
  fn authority(&self) -> Pubkey;

  /// Signs a Base64-encoded unsigned Solana transaction message and returns the Base64-encoded
  /// signed transaction ready for submission via Solana `sendTransaction` or
  /// `/v1/exchange/send-register-ixs`.
  fn sign_transaction_base64(&self, unsigned_tx_base64: &str) -> Result<Utf8Bytes, AuthError>;
}
