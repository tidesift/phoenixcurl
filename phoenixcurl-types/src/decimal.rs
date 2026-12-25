//! Exact base-10 decimal seam, scaled UI values, fixed-point on-chain integer quantities, and
//! unit-explicit Solana slots and timestamps for Phoenix Perpetuals.

use core::{
  fmt,
  ops::{Add, Neg, Sub},
  str::FromStr,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Utf8Bytes, error::ParseDecimalError};

/// Exact base-10 decimal number supporting both JSON numbers and decimal strings on the wire.
///
/// Phoenix Eternal's REST and WebSocket endpoints mix JSON floats (such as `82.00999999999999` on
/// `allMids` and `l2Book`), JSON integers, and quoted base-10 strings. This transparent wrapper
/// hides the underlying backend so the crate can swap decimal engines without breaking the public
/// API while preserving exact parsed precision and serializing canonically as base-10 strings.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct Decimal(rust_decimal::Decimal);

impl Decimal {
  /// The additive identity (`0`).
  pub const ZERO: Self = Self(rust_decimal::Decimal::ZERO);

  /// The multiplicative identity (`1`).
  pub const ONE: Self = Self(rust_decimal::Decimal::ONE);

  /// The value `10`.
  pub const TEN: Self = Self(rust_decimal::Decimal::TEN);

  /// Constructs a `Decimal` from raw 96-bit mantissa parts, sign flag, and base-10 scale (`0..=28`).
  #[inline]
  pub const fn from_parts(lo: u32, mid: u32, hi: u32, negative: bool, scale: u32) -> Self {
    Self(rust_decimal::Decimal::from_parts(
      lo, mid, hi, negative, scale,
    ))
  }

  /// Parses an exact base-10 decimal string without silent precision rounding.
  #[inline]
  pub fn from_str_exact(s: &str) -> Result<Self, ParseDecimalError> {
    rust_decimal::Decimal::from_str_exact(s)
      .map(Self)
      .map_err(ParseDecimalError::new)
  }

  /// Parses a scientific-notation decimal string (for example, `"1.5e-4"`).
  #[inline]
  pub fn from_scientific(s: &str) -> Result<Self, ParseDecimalError> {
    rust_decimal::Decimal::from_scientific(s)
      .map(Self)
      .map_err(ParseDecimalError::new)
  }

  /// Constructs a `Decimal` from a scaled signed integer (`unscaled * 10^-decimals`).
  ///
  /// Returns `None` if `decimals > 28`.
  #[inline]
  pub const fn from_scaled_i64(unscaled: i64, decimals: u8) -> Option<Self> {
    if decimals > 28 {
      return None;
    }
    let abs = unscaled.unsigned_abs();
    Some(Self(rust_decimal::Decimal::from_parts(
      abs as u32,
      (abs >> 32) as u32,
      0,
      unscaled < 0,
      decimals as u32,
    )))
  }

  /// Constructs a `Decimal` from a scaled unsigned integer (`unscaled * 10^-decimals`).
  ///
  /// Returns `None` if `decimals > 28`.
  #[inline]
  pub const fn from_scaled_u64(unscaled: u64, decimals: u8) -> Option<Self> {
    if decimals > 28 {
      return None;
    }
    Some(Self(rust_decimal::Decimal::from_parts(
      unscaled as u32,
      (unscaled >> 32) as u32,
      0,
      false,
      decimals as u32,
    )))
  }

  /// Returns `true` if the value is zero.
  #[inline]
  pub const fn is_zero(&self) -> bool {
    self.0.is_zero()
  }

  /// Returns `true` if the value is strictly less than zero.
  #[inline]
  pub const fn is_negative(&self) -> bool {
    self.0.is_sign_negative() && !self.0.is_zero()
  }

  /// Returns `true` if the value is strictly greater than zero.
  #[inline]
  pub const fn is_positive(&self) -> bool {
    self.0.is_sign_positive() && !self.0.is_zero()
  }

  /// Returns the number of fractional digits preserved by this value.
  #[inline]
  pub const fn scale(&self) -> u32 {
    self.0.scale()
  }

  /// Returns the absolute value of `self`.
  #[inline]
  pub fn abs(self) -> Self {
    Self(self.0.abs())
  }

  /// Strips trailing fractional zeros (for example, `"100.00"` becomes `"100"`).
  #[inline]
  pub fn normalize(self) -> Self {
    Self(self.0.normalize())
  }

  /// Checked addition, returning `None` on overflow.
  #[inline]
  pub fn checked_add(self, rhs: Self) -> Option<Self> {
    self.0.checked_add(rhs.0).map(Self)
  }

  /// Checked subtraction, returning `None` on overflow.
  #[inline]
  pub fn checked_sub(self, rhs: Self) -> Option<Self> {
    self.0.checked_sub(rhs.0).map(Self)
  }

  /// Checked multiplication, returning `None` on overflow.
  #[inline]
  pub fn checked_mul(self, rhs: Self) -> Option<Self> {
    self.0.checked_mul(rhs.0).map(Self)
  }

  /// Checked division, returning `None` on division by zero or overflow.
  #[inline]
  pub fn checked_div(self, rhs: Self) -> Option<Self> {
    self.0.checked_div(rhs.0).map(Self)
  }
}

impl fmt::Display for Decimal {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.0.fmt(f)
  }
}

impl FromStr for Decimal {
  type Err = ParseDecimalError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, ParseDecimalError> {
    Self::from_str_exact(s)
  }
}

impl TryFrom<&str> for Decimal {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: &str) -> Result<Self, ParseDecimalError> {
    Self::from_str_exact(s)
  }
}

impl TryFrom<Utf8Bytes> for Decimal {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: Utf8Bytes) -> Result<Self, ParseDecimalError> {
    Self::from_str_exact(s.as_str())
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
impl TryFrom<std::string::String> for Decimal {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: std::string::String) -> Result<Self, ParseDecimalError> {
    Self::from_str_exact(s.as_str())
  }
}

macro_rules! impl_from_int {
  ($($int:ty),* $(,)?) => {
    $(
      impl From<$int> for Decimal {
        #[inline]
        fn from(value: $int) -> Self {
          Self(rust_decimal::Decimal::from(value))
        }
      }
    )*
  };
}

impl_from_int!(u8, u16, u32, u64, i8, i16, i32, i64);

impl Neg for Decimal {
  type Output = Self;

  #[inline]
  fn neg(self) -> Self::Output {
    Self(-self.0)
  }
}

impl Add for Decimal {
  type Output = Self;

  #[inline]
  fn add(self, rhs: Self) -> Self::Output {
    Self(self.0 + rhs.0)
  }
}

impl Sub for Decimal {
  type Output = Self;

  #[inline]
  fn sub(self, rhs: Self) -> Self::Output {
    Self(self.0 - rhs.0)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt::Write as _;

  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, Unexpected, Visitor},
  };

  use crate::utils::serde::StackStr;

  impl Serialize for Decimal {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      rust_decimal::serde::str::serialize(&self.0, serializer)
    }
  }

  impl<'de> Deserialize<'de> for Decimal {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct DecimalVisitor;

      impl Visitor<'_> for DecimalVisitor {
        type Value = Decimal;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a base-10 decimal string or JSON number")
        }

        fn visit_i64<E: DeError>(self, value: i64) -> Result<Self::Value, E> {
          Ok(Decimal(rust_decimal::Decimal::from(value)))
        }

        fn visit_u64<E: DeError>(self, value: u64) -> Result<Self::Value, E> {
          Ok(Decimal(rust_decimal::Decimal::from(value)))
        }

        fn visit_i128<E: DeError>(self, value: i128) -> Result<Self::Value, E> {
          rust_decimal::Decimal::try_from_i128_with_scale(value, 0)
            .map(Decimal)
            .map_err(|_| E::custom(format_args!("decimal i128 out of range: {value}")))
        }

        fn visit_u128<E: DeError>(self, value: u128) -> Result<Self::Value, E> {
          i128::try_from(value)
            .ok()
            .and_then(|v| rust_decimal::Decimal::try_from_i128_with_scale(v, 0).ok())
            .map(Decimal)
            .ok_or_else(|| E::custom(format_args!("decimal u128 out of range: {value}")))
        }

        fn visit_f64<E: DeError>(self, value: f64) -> Result<Self::Value, E> {
          if !value.is_finite() {
            return Err(E::invalid_value(Unexpected::Float(value), &self));
          }
          if value == 0.0 {
            return Ok(Decimal::ZERO);
          }
          let mut buf = StackStr::<64>::new();
          if write!(buf, "{value:e}").is_err() {
            return Err(E::invalid_value(Unexpected::Float(value), &self));
          }
          let s = buf.as_str();
          rust_decimal::Decimal::from_scientific(s)
            .or_else(|_| rust_decimal::Decimal::from_scientific_lossy(s))
            .map(Decimal)
            .map_err(|_| E::invalid_value(Unexpected::Float(value), &self))
        }

        fn visit_str<E: DeError>(self, value: &str) -> Result<Self::Value, E> {
          rust_decimal::Decimal::from_str_exact(value)
            .or_else(|_| rust_decimal::Decimal::from_scientific(value))
            .map(Decimal)
            .map_err(|_| E::invalid_value(Unexpected::Str(value), &self))
        }
      }

      deserializer.deserialize_any(DecimalVisitor)
    }
  }
};

/// Scaled UI quantity object (`{ value, decimals, ui }`) used by Phoenix Eternal market metadata
/// and trader margin views.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UiValue {
  /// Raw unscaled integer or decimal representation.
  value: Decimal,
  /// Signed base-10 decimal exponent separating `value` from `ui`.
  decimals: i8,
  /// Scaled human-readable decimal representation.
  ui: Decimal,
}

int_id_newtype!(
  /// Unsigned on-chain base lot quantity (`u64`).
  BaseLots(u64)
);

int_id_newtype!(
  /// Signed on-chain base lot position or delta (`i64`).
  SignedBaseLots(i64)
);

int_id_newtype!(
  /// Discrete on-chain price tick count (`u64`).
  Ticks(u64)
);

int_id_newtype!(
  /// Unsigned on-chain quote-currency atomic units (`u64`, e.g. USDC atoms at 10^-6).
  QuoteAtoms(u64)
);

int_id_newtype!(
  /// Signed on-chain quote-currency atomic balance or PnL delta (`i64`).
  SignedQuoteAtoms(i64)
);

int_id_newtype!(
  /// Basis points (`u32`, where `10_000` equals `100%`).
  Bps(u32)
);

impl Bps {
  /// Zero basis points (`0`).
  pub const ZERO: Self = Self(0);

  /// `100%` expressed in basis points (`10_000`).
  pub const FULL: Self = Self(10_000);

  /// Widens a `u16` basis-point value into [`Bps`].
  #[inline]
  pub const fn from_u16(value: u16) -> Self {
    Self(value as u32)
  }

  /// Converts basis points to a [`Decimal`] fraction (`bps / 10_000`).
  #[inline]
  pub const fn as_fraction(self) -> Decimal {
    match Decimal::from_scaled_u64(self.0 as u64, 4) {
      Some(value) => value,
      None => Decimal::ZERO,
    }
  }
}

int_id_newtype!(
  /// Solana slot number encoded as a JSON integer (`u64`, e.g. `/v1/view/orderbook/{symbol}` and
  /// WS `l2Book`).
  ///
  /// See [`StringSlotU64`] for routes that encode `slot` as a quoted base-10 string.
  SlotU64(u64)
);

impl SlotU64 {
  /// Sentinel zero slot (`0`).
  pub const ZERO: Self = Self(0);

  /// Converts to [`StringSlotU64`] for endpoints expecting a quoted slot string.
  #[inline]
  pub const fn as_string_slot(self) -> StringSlotU64 {
    StringSlotU64::new(self.0)
  }
}

/// Solana slot number encoded as a quoted base-10 JSON string (`"480290723"`, e.g.
/// `GET /v1/collateral/assets`).
///
/// Serializes strictly as a JSON string. Under `strict-serde`, rejects unquoted JSON integers;
/// outside `strict-serde`, also accepts JSON unsigned integers.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct StringSlotU64(u64);

impl StringSlotU64 {
  /// Sentinel zero slot (`0`).
  pub const ZERO: Self = Self(0);

  /// Creates a [`StringSlotU64`] from a raw Solana slot number.
  #[inline]
  pub const fn new(slot: u64) -> Self {
    Self(slot)
  }

  /// Returns the raw Solana slot number.
  #[inline]
  pub const fn get(self) -> u64 {
    self.0
  }

  /// Converts to [`SlotU64`].
  #[inline]
  pub const fn as_slot(self) -> SlotU64 {
    SlotU64::new(self.0)
  }
}

impl From<u64> for StringSlotU64 {
  #[inline]
  fn from(slot: u64) -> Self {
    Self(slot)
  }
}

impl From<StringSlotU64> for u64 {
  #[inline]
  fn from(slot: StringSlotU64) -> Self {
    slot.0
  }
}

impl From<SlotU64> for StringSlotU64 {
  #[inline]
  fn from(slot: SlotU64) -> Self {
    Self(slot.get())
  }
}

impl From<StringSlotU64> for SlotU64 {
  #[inline]
  fn from(slot: StringSlotU64) -> Self {
    SlotU64::new(slot.0)
  }
}

impl fmt::Display for StringSlotU64 {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

impl FromStr for StringSlotU64 {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, core::num::ParseIntError> {
    s.parse::<u64>().map(Self)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer};

  impl Serialize for StringSlotU64 {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      crate::utils::serde::u64_as_str::serialize(&self.0, serializer)
    }
  }

  impl<'de> Deserialize<'de> for StringSlotU64 {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      crate::utils::serde::u64_as_str::deserialize(deserializer).map(Self)
    }
  }
};

/// Unix epoch timestamp in **seconds** (`i64`, e.g. WebSocket `l2Book.timestamp`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TimestampSec(i64);

impl TimestampSec {
  /// Sentinel zero timestamp (`0`).
  pub const ZERO: Self = Self(0);

  /// Creates a [`TimestampSec`] from raw Unix seconds.
  #[inline]
  pub const fn new(secs: i64) -> Self {
    Self(secs)
  }

  /// Returns the raw Unix seconds value.
  #[inline]
  pub const fn as_secs(self) -> i64 {
    self.0
  }

  /// Converts to [`TimestampMs`], returning `None` on signed 64-bit overflow.
  #[inline]
  pub const fn to_millis(self) -> Option<TimestampMs> {
    match self.0.checked_mul(1_000) {
      Some(ms) => Some(TimestampMs::new(ms)),
      None => None,
    }
  }

  /// Returns `true` if this timestamp equals `0`.
  #[inline]
  pub const fn is_zero(self) -> bool {
    self.0 == 0
  }
}

impl From<i64> for TimestampSec {
  #[inline]
  fn from(secs: i64) -> Self {
    Self(secs)
  }
}

impl From<TimestampSec> for i64 {
  #[inline]
  fn from(ts: TimestampSec) -> Self {
    ts.0
  }
}

impl fmt::Display for TimestampSec {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

impl FromStr for TimestampSec {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, core::num::ParseIntError> {
    s.parse::<i64>().map(Self)
  }
}

/// Unix epoch timestamp in **milliseconds** encoded as a JSON integer (`i64`).
///
/// See [`StringTimestampMs`] for routes such as `GET /v1/markets/stats/latest` that encode
/// `timestamp_ms` as a quoted string.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TimestampMs(i64);

impl TimestampMs {
  /// Sentinel zero timestamp (`0`).
  pub const ZERO: Self = Self(0);

  /// Creates a [`TimestampMs`] from raw Unix milliseconds.
  #[inline]
  pub const fn new(millis: i64) -> Self {
    Self(millis)
  }

  /// Returns the raw Unix milliseconds value.
  #[inline]
  pub const fn as_millis(self) -> i64 {
    self.0
  }

  /// Converts to whole Unix seconds, truncating toward zero.
  #[inline]
  pub const fn as_secs_trunc(self) -> TimestampSec {
    TimestampSec::new(self.0 / 1_000)
  }

  /// Converts to [`StringTimestampMs`].
  #[inline]
  pub const fn as_string_timestamp_ms(self) -> StringTimestampMs {
    StringTimestampMs::new(self.0)
  }

  /// Returns `true` if this timestamp equals `0`.
  #[inline]
  pub const fn is_zero(self) -> bool {
    self.0 == 0
  }
}

impl From<i64> for TimestampMs {
  #[inline]
  fn from(millis: i64) -> Self {
    Self(millis)
  }
}

impl From<TimestampMs> for i64 {
  #[inline]
  fn from(ts: TimestampMs) -> Self {
    ts.0
  }
}

impl fmt::Display for TimestampMs {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

impl FromStr for TimestampMs {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, core::num::ParseIntError> {
    s.parse::<i64>().map(Self)
  }
}

/// Unix epoch timestamp in **milliseconds** encoded as a quoted base-10 JSON string
/// (`"1797011106000"`, e.g. `GET /v1/markets/stats/latest`).
///
/// Serializes strictly as a JSON string. Under `strict-serde`, rejects unquoted JSON integers;
/// outside `strict-serde`, also accepts JSON integers.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct StringTimestampMs(i64);

impl StringTimestampMs {
  /// Sentinel zero timestamp (`0`).
  pub const ZERO: Self = Self(0);

  /// Creates a [`StringTimestampMs`] from raw Unix milliseconds.
  #[inline]
  pub const fn new(millis: i64) -> Self {
    Self(millis)
  }

  /// Returns the raw Unix milliseconds value.
  #[inline]
  pub const fn as_millis(self) -> i64 {
    self.0
  }

  /// Converts to [`TimestampMs`].
  #[inline]
  pub const fn as_timestamp_ms(self) -> TimestampMs {
    TimestampMs::new(self.0)
  }

  /// Converts to whole Unix seconds, truncating toward zero.
  #[inline]
  pub const fn as_secs_trunc(self) -> TimestampSec {
    TimestampSec::new(self.0 / 1_000)
  }

  /// Returns `true` if this timestamp equals `0`.
  #[inline]
  pub const fn is_zero(self) -> bool {
    self.0 == 0
  }
}

impl From<i64> for StringTimestampMs {
  #[inline]
  fn from(millis: i64) -> Self {
    Self(millis)
  }
}

impl From<StringTimestampMs> for i64 {
  #[inline]
  fn from(ts: StringTimestampMs) -> Self {
    ts.0
  }
}

impl From<TimestampMs> for StringTimestampMs {
  #[inline]
  fn from(ts: TimestampMs) -> Self {
    Self(ts.as_millis())
  }
}

impl From<StringTimestampMs> for TimestampMs {
  #[inline]
  fn from(ts: StringTimestampMs) -> Self {
    TimestampMs::new(ts.0)
  }
}

impl fmt::Display for StringTimestampMs {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

impl FromStr for StringTimestampMs {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, core::num::ParseIntError> {
    s.parse::<i64>().map(Self)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer};

  impl Serialize for StringTimestampMs {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      crate::utils::serde::i64_as_str::serialize(&self.0, serializer)
    }
  }

  impl<'de> Deserialize<'de> for StringTimestampMs {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      crate::utils::serde::i64_as_str::deserialize(deserializer).map(Self)
    }
  }
};
