//! Pure `no_std` Solana wire primitives, zero-allocation Base58 codecs, and verified Phoenix
//! Eternal program addresses.
//!
//! Avoids pulling in `solana-sdk` while providing fixed-size [`Pubkey`] (`[u8; 32]`),
//! [`Signature`] (`[u8; 64]`), [`AccountMeta`], [`CompiledInstruction`], [`Instruction`], and
//! verified [`ProgramIds`] for Phoenix Eternal and its companion programs (Flight, Ember, Hawkeye,
//! and Flicker).

use core::{fmt, str::FromStr};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec,
  error::{Base58Error, InvalidPubkeyError, InvalidSignatureError},
};

/// Default Phoenix Eternal mainnet REST API base URL.
pub const PROD_REST_URL: &str = "https://perp-api.phoenix.trade";

/// Default Phoenix Eternal mainnet WebSocket endpoint URL.
pub const PROD_WS_URL: &str = "wss://perp-api.phoenix.trade/v1/ws";

const BASE58_ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

const fn build_base58_decode_table() -> [u8; 128] {
  let mut table = [0xFF_u8; 128];
  let mut i = 0;
  while i < BASE58_ALPHABET.len() {
    table[BASE58_ALPHABET[i] as usize] = i as u8;
    i += 1;
  }
  table
}

const BASE58_DECODE_TABLE: [u8; 128] = build_base58_decode_table();

/// Encodes a fixed-size byte array into Bitcoin/Solana Base58 inside a stack buffer.
///
/// Returns `(buf, start)` such that `&buf[start..OUT]` is valid ASCII Base58.
const fn encode_base58<const IN: usize, const OUT: usize>(input: &[u8; IN]) -> ([u8; OUT], usize) {
  let mut zeros = 0;
  while zeros < IN && input[zeros] == 0 {
    zeros += 1;
  }

  let mut buf = [0_u8; OUT];
  let mut start = OUT;
  let mut i = zeros;
  while i < IN {
    let mut carry = input[i] as u32;
    let mut j = OUT;
    while j > start || carry != 0 {
      j -= 1;
      carry += (buf[j] as u32) << 8;
      buf[j] = (carry % 58) as u8;
      carry /= 58;
    }
    start = j;
    i += 1;
  }

  let mut k = start;
  while k < OUT {
    buf[k] = BASE58_ALPHABET[buf[k] as usize];
    k += 1;
  }

  let out_start = start - zeros;
  let mut z = out_start;
  while z < start {
    buf[z] = b'1';
    z += 1;
  }

  (buf, out_start)
}

/// Decodes a Bitcoin/Solana Base58 string into a fixed-size byte array of length `OUT`.
const fn decode_base58<const OUT: usize>(s: &str) -> Result<[u8; OUT], Base58Error> {
  let bytes = s.as_bytes();
  if bytes.is_empty() {
    return Err(Base58Error::InvalidLength);
  }

  let mut leading_ones = 0;
  while leading_ones < bytes.len() && bytes[leading_ones] == b'1' {
    leading_ones += 1;
  }

  let mut buf = [0_u8; OUT];
  let mut start = OUT;
  let mut i = leading_ones;
  while i < bytes.len() {
    let b = bytes[i];
    if b >= 128 {
      return Err(Base58Error::InvalidCharacter);
    }
    let digit = BASE58_DECODE_TABLE[b as usize];
    if digit == 0xFF {
      return Err(Base58Error::InvalidCharacter);
    }

    let mut carry = digit as u32;
    let mut j = OUT;
    while j > start || carry != 0 {
      if j == 0 {
        return Err(Base58Error::InvalidLength);
      }
      j -= 1;
      carry += (buf[j] as u32) * 58;
      buf[j] = (carry & 0xFF) as u8;
      carry >>= 8;
    }
    start = j;
    i += 1;
  }

  let payload_len = OUT - start;
  match leading_ones.checked_add(payload_len) {
    Some(total) if total == OUT => Ok(buf),
    _ => Err(Base58Error::InvalidLength),
  }
}

/// 32-byte Solana Ed25519 public key / account address with pure `no_std` Base58 codecs.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct Pubkey([u8; 32]);

impl Pubkey {
  /// Byte length of a Solana public key (`32`).
  pub const BYTES: usize = 32;

  /// Maximum Base58 string length of a 32-byte Solana public key (`44`).
  pub const MAX_BASE58_LEN: usize = 44;

  /// All-zero public key (`11111111111111111111111111111111`, the Solana System Program ID).
  pub const ZERO: Self = Self([0_u8; 32]);

  /// Constructs a [`Pubkey`] from a raw 32-byte array.
  #[inline]
  pub const fn new_from_array(bytes: [u8; 32]) -> Self {
    Self(bytes)
  }

  /// Decodes a Base58-encoded 32-byte Solana public key.
  #[inline]
  pub const fn from_base58(s: &str) -> Result<Self, Base58Error> {
    match decode_base58::<32>(s) {
      Ok(bytes) => Ok(Self(bytes)),
      Err(err) => Err(err),
    }
  }

  /// Returns the underlying 32-byte array by copy.
  #[inline]
  pub const fn to_bytes(self) -> [u8; 32] {
    self.0
  }

  /// Borrows the underlying 32-byte array.
  #[inline]
  pub const fn as_bytes(&self) -> &[u8; 32] {
    &self.0
  }

  /// Returns `true` if all 32 bytes are zero.
  #[inline]
  pub const fn is_zero(&self) -> bool {
    let mut i = 0;
    while i < 32 {
      if self.0[i] != 0 {
        return false;
      }
      i += 1;
    }
    true
  }

  /// Encodes this public key into a stack-allocated Base58 buffer, returning `(buf, start)`
  /// where `&buf[start..]` contains the ASCII Base58 bytes.
  #[inline]
  pub const fn encode_base58(&self) -> ([u8; Self::MAX_BASE58_LEN], usize) {
    encode_base58::<32, { Self::MAX_BASE58_LEN }>(&self.0)
  }
}

impl AsRef<[u8]> for Pubkey {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

impl From<[u8; 32]> for Pubkey {
  #[inline]
  fn from(bytes: [u8; 32]) -> Self {
    Self(bytes)
  }
}

impl From<Pubkey> for [u8; 32] {
  #[inline]
  fn from(pubkey: Pubkey) -> Self {
    pubkey.0
  }
}

impl TryFrom<&[u8]> for Pubkey {
  type Error = InvalidPubkeyError;

  #[inline]
  fn try_from(slice: &[u8]) -> Result<Self, InvalidPubkeyError> {
    let bytes: [u8; 32] = slice.try_into().map_err(|_| InvalidPubkeyError::new())?;
    Ok(Self(bytes))
  }
}

impl TryFrom<&str> for Pubkey {
  type Error = Base58Error;

  #[inline]
  fn try_from(s: &str) -> Result<Self, Base58Error> {
    Self::from_base58(s)
  }
}

impl FromStr for Pubkey {
  type Err = Base58Error;

  #[inline]
  fn from_str(s: &str) -> Result<Self, Base58Error> {
    Self::from_base58(s)
  }
}

impl fmt::Display for Pubkey {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (buf, start) = self.encode_base58();
    let s = core::str::from_utf8(&buf[start..]).expect("Base58 alphabet is valid ASCII");
    f.write_str(s)
  }
}

impl fmt::Debug for Pubkey {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (buf, start) = self.encode_base58();
    let s = core::str::from_utf8(&buf[start..]).expect("Base58 alphabet is valid ASCII");
    f.debug_tuple("Pubkey").field(&s).finish()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, Unexpected, Visitor},
  };

  impl Serialize for Pubkey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let (buf, start) = self.encode_base58();
      let s = core::str::from_utf8(&buf[start..]).expect("Base58 alphabet is valid ASCII");
      serializer.serialize_str(s)
    }
  }

  impl<'de> Deserialize<'de> for Pubkey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct PubkeyVisitor;

      impl Visitor<'_> for PubkeyVisitor {
        type Value = Pubkey;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Base58-encoded 32-byte Solana pubkey")
        }

        fn visit_str<E: DeError>(self, value: &str) -> Result<Self::Value, E> {
          Pubkey::from_base58(value).map_err(|_| E::invalid_value(Unexpected::Str(value), &self))
        }
      }

      deserializer.deserialize_str(PubkeyVisitor)
    }
  }
};

/// 64-byte Solana Ed25519 signature with pure `no_std` Base58 codecs.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct Signature([u8; 64]);

impl Signature {
  /// Byte length of a Solana Ed25519 signature (`64`).
  pub const BYTES: usize = 64;

  /// Maximum Base58 string length of a 64-byte Solana signature (`88`).
  pub const MAX_BASE58_LEN: usize = 88;

  /// All-zero signature (`64` zero bytes, encoded as 64 `'1'` characters).
  pub const ZERO: Self = Self([0_u8; 64]);

  /// Constructs a [`Signature`] from a raw 64-byte array.
  #[inline]
  pub const fn new_from_array(bytes: [u8; 64]) -> Self {
    Self(bytes)
  }

  /// Decodes a Base58-encoded 64-byte Solana signature.
  #[inline]
  pub const fn from_base58(s: &str) -> Result<Self, Base58Error> {
    match decode_base58::<64>(s) {
      Ok(bytes) => Ok(Self(bytes)),
      Err(err) => Err(err),
    }
  }

  /// Returns the underlying 64-byte array by copy.
  #[inline]
  pub const fn to_bytes(self) -> [u8; 64] {
    self.0
  }

  /// Borrows the underlying 64-byte array.
  #[inline]
  pub const fn as_bytes(&self) -> &[u8; 64] {
    &self.0
  }

  /// Returns `true` if all 64 bytes are zero.
  #[inline]
  pub const fn is_zero(&self) -> bool {
    let mut i = 0;
    while i < 64 {
      if self.0[i] != 0 {
        return false;
      }
      i += 1;
    }
    true
  }

  /// Encodes this signature into a stack-allocated Base58 buffer, returning `(buf, start)`
  /// where `&buf[start..]` contains the ASCII Base58 bytes.
  #[inline]
  pub const fn encode_base58(&self) -> ([u8; Self::MAX_BASE58_LEN], usize) {
    encode_base58::<64, { Self::MAX_BASE58_LEN }>(&self.0)
  }
}

impl Default for Signature {
  #[inline]
  fn default() -> Self {
    Self::ZERO
  }
}

impl AsRef<[u8]> for Signature {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

impl From<[u8; 64]> for Signature {
  #[inline]
  fn from(bytes: [u8; 64]) -> Self {
    Self(bytes)
  }
}

impl From<Signature> for [u8; 64] {
  #[inline]
  fn from(sig: Signature) -> Self {
    sig.0
  }
}

impl TryFrom<&[u8]> for Signature {
  type Error = InvalidSignatureError;

  #[inline]
  fn try_from(slice: &[u8]) -> Result<Self, InvalidSignatureError> {
    let bytes: [u8; 64] = slice.try_into().map_err(|_| InvalidSignatureError::new())?;
    Ok(Self(bytes))
  }
}

impl TryFrom<&str> for Signature {
  type Error = Base58Error;

  #[inline]
  fn try_from(s: &str) -> Result<Self, Base58Error> {
    Self::from_base58(s)
  }
}

impl FromStr for Signature {
  type Err = Base58Error;

  #[inline]
  fn from_str(s: &str) -> Result<Self, Base58Error> {
    Self::from_base58(s)
  }
}

impl fmt::Display for Signature {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (buf, start) = self.encode_base58();
    let s = core::str::from_utf8(&buf[start..]).expect("Base58 alphabet is valid ASCII");
    f.write_str(s)
  }
}

impl fmt::Debug for Signature {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let (buf, start) = self.encode_base58();
    let s = core::str::from_utf8(&buf[start..]).expect("Base58 alphabet is valid ASCII");
    f.debug_tuple("Signature").field(&s).finish()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, Unexpected, Visitor},
  };

  impl Serialize for Signature {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let (buf, start) = self.encode_base58();
      let s = core::str::from_utf8(&buf[start..]).expect("Base58 alphabet is valid ASCII");
      serializer.serialize_str(s)
    }
  }

  impl<'de> Deserialize<'de> for Signature {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct SignatureVisitor;

      impl Visitor<'_> for SignatureVisitor {
        type Value = Signature;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Base58-encoded 64-byte Solana signature")
        }

        fn visit_str<E: DeError>(self, value: &str) -> Result<Self::Value, E> {
          Signature::from_base58(value).map_err(|_| E::invalid_value(Unexpected::Str(value), &self))
        }
      }

      deserializer.deserialize_str(SignatureVisitor)
    }
  }
};

/// Solana instruction account metadata pairing an account [`Pubkey`] with its signer and writable
/// privileges.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountMeta {
  /// Referenced Solana account public key.
  pubkey: Pubkey,
  /// Whether this account must sign the enclosing transaction.
  is_signer: bool,
  /// Whether this account is writable during instruction execution.
  is_writable: bool,
}

impl AccountMeta {
  /// Constructs a writable [`AccountMeta`].
  #[inline]
  pub const fn writable(pubkey: Pubkey, is_signer: bool) -> Self {
    Self {
      pubkey,
      is_signer,
      is_writable: true,
    }
  }

  /// Constructs a read-only [`AccountMeta`].
  #[inline]
  pub const fn readonly(pubkey: Pubkey, is_signer: bool) -> Self {
    Self {
      pubkey,
      is_signer,
      is_writable: false,
    }
  }
}

/// Compact compiled Solana instruction referencing message account-key indices.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CompiledInstruction {
  /// Index of the executing program ID in the transaction message's account keys list.
  program_id_index: u8,
  /// Account key indices referenced by this instruction.
  #[view(get(const = false))]
  accounts: ThinVec<u8>,
  /// Opaque instruction payload bytes (8-byte Anchor discriminant followed by Borsh arguments).
  #[view(get(const = false))]
  data: ThinVec<u8>,
}

/// Uncompiled Solana instruction carrying full program ID, account metas, and instruction bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Instruction {
  /// Target Solana program ID.
  program_id: Pubkey,
  /// Ordered account metas required by this instruction.
  #[view(get(const = false))]
  accounts: ThinVec<AccountMeta>,
  /// Opaque instruction payload bytes.
  #[view(get(const = false))]
  data: ThinVec<u8>,
}

/// Verified Solana program IDs and core global addresses for Phoenix Eternal and its companion
/// programs (Flight, Ember, Hawkeye, and Flicker).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ProgramIds {
  /// Phoenix Eternal perpetuals program ID.
  phoenix: Pubkey,
  /// Phoenix Eternal log authority PDA.
  log_authority: Pubkey,
  /// Phoenix Eternal global configuration PDA.
  global_config: Pubkey,
  /// Flight builder codes companion program ID.
  flight: Pubkey,
  /// Ember vault companion program ID.
  ember: Pubkey,
  /// Hawkeye on-chain view/simulation companion program ID.
  hawkeye: Pubkey,
  /// Flicker on-chain TWAP companion program ID.
  flicker: Pubkey,
  /// Canonical Solana USDC SPL mint (`EPjFWdd5...`).
  canonical_usdc_mint: Pubkey,
  /// Phoenix canonical quote mint (`PhUsd11Y...`).
  phoenix_usdc_mint: Pubkey,
}

impl ProgramIds {
  /// Solana System Program (`11111111111111111111111111111111`).
  pub const SYSTEM: Pubkey = Pubkey::ZERO;

  /// Production mainnet Phoenix Eternal program (`EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih`).
  pub const PROD_PHOENIX: Pubkey = Pubkey::new_from_array([
    206, 112, 214, 251, 86, 142, 67, 235, 252, 150, 74, 144, 21, 108, 59, 233, 86, 59, 8, 23, 6,
    124, 171, 105, 78, 188, 131, 239, 221, 179, 126, 134,
  ]);

  /// Beta/dev Phoenix Eternal program (`phDEVv4w6BcfkLrLNeXr8HhhgQxnxziVGXpGPcaadMf`).
  pub const BETA_PHOENIX: Pubkey = Pubkey::new_from_array([
    12, 55, 195, 191, 223, 144, 237, 92, 46, 111, 78, 223, 221, 213, 54, 141, 40, 254, 139, 232,
    27, 118, 34, 41, 116, 232, 167, 181, 136, 148, 78, 214,
  ]);

  /// Production mainnet Phoenix log authority (`GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS`).
  pub const PROD_LOG_AUTHORITY: Pubkey = Pubkey::new_from_array([
    232, 87, 38, 192, 178, 181, 188, 250, 246, 102, 139, 124, 27, 131, 105, 251, 1, 201, 152, 95,
    204, 22, 127, 11, 66, 153, 191, 29, 125, 30, 194, 165,
  ]);

  /// Beta/dev Phoenix log authority (`8Q1zeC7qAPUhJ2ncHAW8N1TGcpMVDsSxdSBPLaE8G2ab`).
  pub const BETA_LOG_AUTHORITY: Pubkey = Pubkey::new_from_array([
    109, 231, 74, 114, 12, 63, 13, 106, 50, 207, 159, 126, 210, 140, 38, 141, 180, 153, 84, 190,
    255, 177, 193, 255, 56, 45, 167, 227, 228, 225, 149, 104,
  ]);

  /// Production mainnet `GlobalConfiguration` PDA (`2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ`).
  pub const PROD_GLOBAL_CONFIG: Pubkey = Pubkey::new_from_array([
    29, 175, 47, 92, 51, 210, 108, 155, 85, 255, 152, 249, 55, 122, 220, 47, 198, 18, 2, 159, 201,
    35, 13, 89, 37, 168, 225, 164, 90, 78, 71, 202,
  ]);

  /// Beta/dev `GlobalConfiguration` PDA (`3CkM38UaZW6nyTJku4ABE5jjS5AComQErrkd55LGTfxa`).
  pub const BETA_GLOBAL_CONFIG: Pubkey = Pubkey::new_from_array([
    32, 185, 198, 12, 4, 189, 168, 230, 54, 7, 62, 44, 81, 15, 203, 103, 32, 248, 200, 186, 33, 39,
    250, 126, 97, 62, 39, 210, 108, 14, 39, 207,
  ]);

  /// Flight builder codes program (`F1ightu9cujFYo34k9CabifLrJT8qzfDVM2Q7BqhJn2W`).
  pub const FLIGHT: Pubkey = Pubkey::new_from_array([
    208, 50, 191, 247, 4, 141, 60, 27, 10, 204, 186, 198, 3, 153, 92, 32, 215, 255, 123, 202, 240,
    232, 137, 170, 208, 59, 168, 40, 152, 171, 99, 83,
  ]);

  /// Ember vault program (`EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy`).
  pub const EMBER: Pubkey = Pubkey::new_from_array([
    198, 83, 29, 115, 0, 180, 85, 12, 224, 1, 166, 20, 58, 234, 43, 8, 63, 30, 176, 113, 184, 86,
    125, 118, 14, 204, 18, 87, 3, 196, 103, 200,
  ]);

  /// Hawkeye on-chain view/simulation program (`RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj`).
  pub const HAWKEYE: Pubkey = Pubkey::new_from_array([
    6, 84, 204, 89, 148, 190, 223, 156, 81, 62, 147, 154, 229, 213, 36, 68, 175, 133, 0, 46, 1, 30,
    156, 240, 76, 21, 197, 11, 72, 28, 178, 20,
  ]);

  /// Flicker on-chain TWAP program (`FLickryJ5sBSyBRj7sSzMnsP93jvPxEqNKjvG49q9CEU`).
  pub const FLICKER: Pubkey = Pubkey::new_from_array([
    213, 16, 181, 80, 17, 98, 132, 130, 195, 65, 246, 56, 18, 29, 148, 118, 227, 191, 102, 163,
    106, 94, 117, 77, 150, 72, 157, 164, 153, 237, 254, 25,
  ]);

  /// Canonical Solana USDC SPL mint (`EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v`).
  pub const CANONICAL_USDC_MINT: Pubkey = Pubkey::new_from_array([
    198, 250, 122, 243, 190, 219, 173, 58, 61, 101, 243, 106, 171, 201, 116, 49, 177, 187, 228,
    194, 210, 246, 224, 228, 124, 166, 2, 3, 69, 47, 93, 97,
  ]);

  /// Phoenix canonical quote mint (`PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A`).
  pub const PHOENIX_USDC_MINT: Pubkey = Pubkey::new_from_array([
    5, 208, 140, 160, 67, 126, 231, 86, 43, 102, 72, 231, 109, 80, 148, 175, 53, 11, 87, 195, 130,
    11, 103, 22, 252, 150, 231, 119, 212, 73, 169, 221,
  ]);

  /// Complete verified production mainnet program suite.
  pub const PROD: Self = Self {
    phoenix: Self::PROD_PHOENIX,
    log_authority: Self::PROD_LOG_AUTHORITY,
    global_config: Self::PROD_GLOBAL_CONFIG,
    flight: Self::FLIGHT,
    ember: Self::EMBER,
    hawkeye: Self::HAWKEYE,
    flicker: Self::FLICKER,
    canonical_usdc_mint: Self::CANONICAL_USDC_MINT,
    phoenix_usdc_mint: Self::PHOENIX_USDC_MINT,
  };

  /// Complete verified beta/dev program suite.
  pub const BETA: Self = Self {
    phoenix: Self::BETA_PHOENIX,
    log_authority: Self::BETA_LOG_AUTHORITY,
    global_config: Self::BETA_GLOBAL_CONFIG,
    flight: Self::FLIGHT,
    ember: Self::EMBER,
    hawkeye: Self::HAWKEYE,
    flicker: Self::FLICKER,
    canonical_usdc_mint: Self::CANONICAL_USDC_MINT,
    phoenix_usdc_mint: Self::PHOENIX_USDC_MINT,
  };

  /// Returns the production mainnet program suite ([`Self::PROD`]).
  #[inline]
  pub const fn prod() -> Self {
    Self::PROD
  }

  /// Returns the beta/dev program suite ([`Self::BETA`]).
  #[inline]
  pub const fn beta() -> Self {
    Self::BETA
  }
}

impl Default for ProgramIds {
  #[inline]
  fn default() -> Self {
    Self::PROD
  }
}
