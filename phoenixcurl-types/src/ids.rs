//! Strongly-typed Phoenix Eternal identifiers, collateral indices, subaccount coordinates, and
//! order sequence numbers.

use core::{fmt, str::FromStr};

use vitrina::View;

int_id_newtype!(
  /// Numeric Phoenix Eternal perpetual asset or market index (`u32`).
  AssetId(u32)
);

int_id_newtype!(
  /// Multi-collateral asset index (`u32`) returned by `GET /v1/collateral/assets`.
  ///
  /// Uses dedicated sentinel values for canonical USDC (`4294967295`, [`Self::USDC`]) and native
  /// SOL (`4294901760`, [`Self::NATIVE_SOL`]).
  CollateralAssetIndex(u32)
);

impl CollateralAssetIndex {
  /// Sentinel index for canonical USDC (`u32::MAX` = `4294967295`).
  pub const USDC: Self = Self(u32::MAX);

  /// Sentinel index for native Solana SOL (`0xFFFF_0000` = `4294901760`).
  pub const NATIVE_SOL: Self = Self(0xFFFF_0000);

  /// Returns `true` if this index refers to canonical USDC.
  #[inline]
  pub const fn is_usdc(self) -> bool {
    self.0 == Self::USDC.0
  }

  /// Returns `true` if this index refers to native SOL.
  #[inline]
  pub const fn is_native_sol(self) -> bool {
    self.0 == Self::NATIVE_SOL.0
  }
}

int_id_newtype!(
  /// Trader PDA derivation index (`u8`) in the `(authority, pda_index, subaccount_index)` tuple.
  TraderPdaIndex(u8)
);

int_id_newtype!(
  /// Subaccount index (`u8`) distinguishing cross-margin (`0`) and isolated subaccounts.
  SubaccountIndex(u8)
);

impl SubaccountIndex {
  /// Default cross-margin subaccount index (`0`).
  pub const CROSS: Self = Self(0);

  /// Returns `true` if this subaccount is the primary cross-margin subaccount (`0`).
  #[inline]
  pub const fn is_cross(self) -> bool {
    self.0 == 0
  }
}

int_id_newtype!(
  /// Exchange-assigned monotonic order sequence number (`u64`).
  OrderSequenceNumber(u64)
);

/// Monotonic WebSocket `exchange` channel sequence number (`u64`) serialized as a quoted base-10
/// JSON string (e.g. `"1048576"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct StringSequenceNumber(u64);

impl StringSequenceNumber {
  /// Creates a [`StringSequenceNumber`] from its raw `u64` value.
  #[inline]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the underlying `u64` value.
  #[inline]
  pub const fn get(self) -> u64 {
    self.0
  }
}

impl From<u64> for StringSequenceNumber {
  #[inline]
  fn from(value: u64) -> Self {
    Self(value)
  }
}

impl From<StringSequenceNumber> for u64 {
  #[inline]
  fn from(value: StringSequenceNumber) -> Self {
    value.0
  }
}

impl fmt::Display for StringSequenceNumber {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

impl FromStr for StringSequenceNumber {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, core::num::ParseIntError> {
    s.parse::<u64>().map(Self)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  impl Serialize for StringSequenceNumber {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      crate::utils::serde::u64_as_str::serialize(&self.0, serializer)
    }
  }

  impl<'de> Deserialize<'de> for StringSequenceNumber {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      crate::utils::serde::u64_as_str::deserialize(deserializer).map(Self)
    }
  }
};

/// 128-bit client-assigned order identifier (`u128`).
///
/// Serializes canonically as a base-10 JSON string so values above `2^53` never suffer IEEE-754
/// precision loss, while deserializing from either JSON strings or integers.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct ClientOrderId(u128);

impl ClientOrderId {
  /// Zero sentinel client order ID (`0`).
  pub const ZERO: Self = Self(0);

  /// Creates a [`ClientOrderId`] from its raw `u128` value.
  #[inline]
  pub const fn new(value: u128) -> Self {
    Self(value)
  }

  /// Returns the raw `u128` identifier.
  #[inline]
  pub const fn get(self) -> u128 {
    self.0
  }
}

impl From<u128> for ClientOrderId {
  #[inline]
  fn from(value: u128) -> Self {
    Self(value)
  }
}

impl From<u64> for ClientOrderId {
  #[inline]
  fn from(value: u64) -> Self {
    Self(u128::from(value))
  }
}

impl From<ClientOrderId> for u128 {
  #[inline]
  fn from(value: ClientOrderId) -> Self {
    value.0
  }
}

impl fmt::Display for ClientOrderId {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

impl FromStr for ClientOrderId {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, core::num::ParseIntError> {
    s.parse::<u128>().map(Self)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  impl Serialize for ClientOrderId {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      crate::utils::serde::u128_str_or_num::serialize(&self.0, serializer)
    }
  }

  impl<'de> Deserialize<'de> for ClientOrderId {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      crate::utils::serde::u128_str_or_num::deserialize(deserializer).map(Self)
    }
  }
};

#[cfg(any(feature = "std", feature = "alloc"))]
string_id_newtype!(
  /// Phoenix Eternal market symbol (for example, `"SOL"`, `"BTC"`, `"NVDA"`, or `"SPCX"`).
  MarketSymbol
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_id_newtype!(
  /// Phoenix Eternal collateral or spot asset symbol (for example, `"USDC"`, `"SOL"`, `"cbBTC"`,
  /// `"hSOL"`, `"wETH"`, `"wHYPE"`, or `"JitoSOL"`).
  AssetSymbol
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_id_newtype!(
  /// Opaque position identifier used by `/v1/positions/{position_id}` endpoints.
  PositionId
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_id_newtype!(
  /// Market calendar identifier used by `/v1/market-calendar/{id}` endpoints.
  MarketCalendarId
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_id_newtype!(
  /// Referral code string used during trader onboarding and referral activation.
  ReferralCode
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_id_newtype!(
  /// Challenge nonce identifier returned by `GET /v1/auth/nonce` and echoed on wallet login.
  NonceId
);

#[cfg(any(feature = "std", feature = "alloc"))]
string_id_newtype!(
  /// Server-assigned WebSocket client identifier echoed on `subscriptionStatus` control frames.
  ClientId
);
