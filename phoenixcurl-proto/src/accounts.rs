//! Safe `#![forbid(unsafe_code)]` little-endian Solana account binary decoders, compact-u16
//! shortvec codecs, and pure-Rust Base64 account payload decoding.
//!
//! Instead of `bytemuck` transmuting or `#[repr(C)]` pointer casts, every account decoder reads
//! fields explicitly through [`BinaryCursor`] after verifying the leading 8-byte Anchor account
//! discriminant and checking exact slice bounds.

#[cfg(any(feature = "std", feature = "alloc"))]
use std::vec::Vec;

use phoenixcurl_types::{
  AssetId, Bps, ConditionalOrderHeader, EmberVaultState, EscrowHeader, FlightBuilderState,
  FlightGlobalState, GlobalConfiguration, MarketHeader, OrderSequenceNumber, OrderbookHeader,
  PermissionAccount, Pubkey, QuoteAtoms, Side, SlotU64, SplineCollectionHeader, StopLossesHeader,
  TimestampSec,
};

use crate::{error::AccountDecodeError, network::GLOBAL_CONFIGURATION_DISCRIMINANT};

/// Safe, bounds-checked little-endian binary reader for raw Solana account byte buffers.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct BinaryCursor<'a> {
  bytes: &'a [u8],
  offset: usize,
}

impl<'a> BinaryCursor<'a> {
  /// Creates a [`BinaryCursor`] positioned at byte offset `0`.
  #[inline]
  pub const fn new(bytes: &'a [u8]) -> Self {
    Self { bytes, offset: 0 }
  }

  /// Returns the current byte offset within the underlying slice.
  #[inline]
  pub const fn offset(&self) -> usize {
    self.offset
  }

  /// Returns the number of unread bytes remaining.
  #[inline]
  pub const fn remaining(&self) -> usize {
    self.bytes.len().saturating_sub(self.offset)
  }

  /// Returns `true` if no unread bytes remain.
  #[inline]
  pub const fn is_empty(&self) -> bool {
    self.offset >= self.bytes.len()
  }

  /// Returns the unread tail slice.
  #[inline]
  pub fn remaining_slice(&self) -> &'a [u8] {
    self.bytes.get(self.offset..).unwrap_or(&[])
  }

  /// Reads exactly `N` bytes into a fixed-size array.
  #[inline]
  pub fn read_array<const N: usize>(&mut self) -> Result<[u8; N], AccountDecodeError> {
    let end = self
      .offset
      .checked_add(N)
      .ok_or(AccountDecodeError::BufferTooShort)?;
    let slice = self
      .bytes
      .get(self.offset..end)
      .ok_or(AccountDecodeError::BufferTooShort)?;
    let mut arr = [0_u8; N];
    arr.copy_from_slice(slice);
    self.offset = end;
    Ok(arr)
  }

  /// Skips `count` padding or reserved bytes.
  #[inline]
  pub fn skip(&mut self, count: usize) -> Result<(), AccountDecodeError> {
    let end = self
      .offset
      .checked_add(count)
      .ok_or(AccountDecodeError::BufferTooShort)?;
    if end > self.bytes.len() {
      return Err(AccountDecodeError::BufferTooShort);
    }
    self.offset = end;
    Ok(())
  }

  /// Reads and verifies a leading 8-byte Anchor account discriminant.
  #[inline]
  pub fn expect_discriminant(&mut self, expected: &[u8; 8]) -> Result<(), AccountDecodeError> {
    let actual = self.read_array::<8>()?;
    if &actual != expected {
      return Err(AccountDecodeError::DiscriminantMismatch);
    }
    Ok(())
  }

  /// Reads a single unsigned byte (`u8`).
  #[inline]
  pub fn read_u8(&mut self) -> Result<u8, AccountDecodeError> {
    Ok(self.read_array::<1>()?[0])
  }

  /// Reads a single boolean byte (`0` => `false`, `1` => `true`).
  #[inline]
  pub fn read_bool(&mut self) -> Result<bool, AccountDecodeError> {
    match self.read_u8()? {
      0 => Ok(false),
      1 => Ok(true),
      _ => Err(AccountDecodeError::InvalidBool),
    }
  }

  /// Reads an order book [`Side`] byte (`0` => `Bid`, `1` => `Ask`).
  #[inline]
  pub fn read_side(&mut self) -> Result<Side, AccountDecodeError> {
    match self.read_u8()? {
      0 => Ok(Side::Bid),
      1 => Ok(Side::Ask),
      _ => Err(AccountDecodeError::InvalidSide),
    }
  }

  /// Reads a little-endian `u16`.
  #[inline]
  pub fn read_u16_le(&mut self) -> Result<u16, AccountDecodeError> {
    Ok(u16::from_le_bytes(self.read_array::<2>()?))
  }

  /// Reads a little-endian `u32`.
  #[inline]
  pub fn read_u32_le(&mut self) -> Result<u32, AccountDecodeError> {
    Ok(u32::from_le_bytes(self.read_array::<4>()?))
  }

  /// Reads a little-endian `u64`.
  #[inline]
  pub fn read_u64_le(&mut self) -> Result<u64, AccountDecodeError> {
    Ok(u64::from_le_bytes(self.read_array::<8>()?))
  }

  /// Reads a little-endian `i64`.
  #[inline]
  pub fn read_i64_le(&mut self) -> Result<i64, AccountDecodeError> {
    Ok(i64::from_le_bytes(self.read_array::<8>()?))
  }

  /// Reads a little-endian `u128`.
  #[inline]
  pub fn read_u128_le(&mut self) -> Result<u128, AccountDecodeError> {
    Ok(u128::from_le_bytes(self.read_array::<16>()?))
  }

  /// Reads a little-endian `i128`.
  #[inline]
  pub fn read_i128_le(&mut self) -> Result<i128, AccountDecodeError> {
    Ok(i128::from_le_bytes(self.read_array::<16>()?))
  }

  /// Reads a 32-byte Solana [`Pubkey`].
  #[inline]
  pub fn read_pubkey(&mut self) -> Result<Pubkey, AccountDecodeError> {
    Ok(Pubkey::new_from_array(self.read_array::<32>()?))
  }
}

/// Decodes a canonical Solana Compact-u16 (`shortvec`) unsigned integer from `cursor`.
///
/// Rejects non-canonical trailing-zero encodings and 3-byte sequences exceeding `u16::MAX`.
pub fn read_compact_u16(cursor: &mut BinaryCursor<'_>) -> Result<u16, AccountDecodeError> {
  let b0 = cursor
    .read_u8()
    .map_err(|_| AccountDecodeError::InvalidCompactU16)?;
  if b0 < 0x80 {
    return Ok(u16::from(b0));
  }
  let b1 = cursor
    .read_u8()
    .map_err(|_| AccountDecodeError::InvalidCompactU16)?;
  if b1 == 0 {
    return Err(AccountDecodeError::InvalidCompactU16);
  }
  if b1 < 0x80 {
    let val = u16::from(b0 & 0x7F) | (u16::from(b1) << 7);
    return Ok(val);
  }
  let b2 = cursor
    .read_u8()
    .map_err(|_| AccountDecodeError::InvalidCompactU16)?;
  if b2 == 0 || b2 > 0x03 {
    return Err(AccountDecodeError::InvalidCompactU16);
  }
  let val = u16::from(b0 & 0x7F) | (u16::from(b1 & 0x7F) << 7) | (u16::from(b2) << 14);
  Ok(val)
}

/// Encodes `value` into Solana's canonical 1-to-3 byte Compact-u16 (`shortvec`) wire format.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub fn encode_compact_u16(mut value: u16, out: &mut Vec<u8>) {
  loop {
    let mut byte = (value & 0x7F) as u8;
    value >>= 7;
    if value == 0 {
      out.push(byte);
      break;
    }
    byte |= 0x80;
    out.push(byte);
  }
}

/// Decodes a standard RFC 4648 Base64 string (such as Solana `getAccountInfo` `["<data>", "base64"]`)
/// into raw bytes without external dependencies or `unsafe` code.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub fn decode_base64(input: &str) -> Result<Vec<u8>, AccountDecodeError> {
  const fn decode_char(b: u8) -> u8 {
    match b {
      b'A'..=b'Z' => b - b'A',
      b'a'..=b'z' => b - b'a' + 26,
      b'0'..=b'9' => b - b'0' + 52,
      b'+' => 62,
      b'/' => 63,
      _ => 0xFF,
    }
  }

  let bytes = input.as_bytes();
  if bytes.is_empty() {
    return Ok(Vec::new());
  }
  let (chunks, remainder) = bytes.as_chunks::<4>();
  if !remainder.is_empty() {
    return Err(AccountDecodeError::InvalidBase64);
  }

  let mut out = Vec::with_capacity(chunks.len() * 3);
  let total_chunks = chunks.len();
  for (idx, chunk) in chunks.iter().enumerate() {
    let is_last = idx + 1 == total_chunks;
    let a = decode_char(chunk[0]);
    let b = decode_char(chunk[1]);
    if a == 0xFF || b == 0xFF {
      return Err(AccountDecodeError::InvalidBase64);
    }

    if chunk[2] == b'=' {
      if !is_last || chunk[3] != b'=' || (b & 0x0F) != 0 {
        return Err(AccountDecodeError::InvalidBase64);
      }
      out.push((a << 2) | (b >> 4));
      break;
    }
    let c = decode_char(chunk[2]);
    if c == 0xFF {
      return Err(AccountDecodeError::InvalidBase64);
    }
    if chunk[3] == b'=' {
      if !is_last || (c & 0x03) != 0 {
        return Err(AccountDecodeError::InvalidBase64);
      }
      out.push((a << 2) | (b >> 4));
      out.push((b << 4) | (c >> 2));
      break;
    }
    let d = decode_char(chunk[3]);
    if d == 0xFF {
      return Err(AccountDecodeError::InvalidBase64);
    }
    out.push((a << 2) | (b >> 4));
    out.push((b << 4) | (c >> 2));
    out.push((c << 6) | d);
  }
  Ok(out)
}

/// Decodes a Phoenix Eternal [`GlobalConfiguration`] account header after verifying its
/// live-verified 8-byte Anchor discriminant ([`GLOBAL_CONFIGURATION_DISCRIMINANT`]).
pub fn decode_global_configuration(
  bytes: &[u8],
) -> Result<GlobalConfiguration, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(&GLOBAL_CONFIGURATION_DISCRIMINANT)?;
  let authority = cur.read_pubkey()?;
  let canonical_mint = cur.read_pubkey()?;
  let global_vault = cur.read_pubkey()?;
  let perp_asset_map = cur.read_pubkey()?;
  let withdraw_queue = cur.read_pubkey()?;
  let num_markets = cur.read_u32_le()?;
  let taker_fee_bps = Bps::new(cur.read_u32_le()?);
  let maker_fee_bps = Bps::new(cur.read_u32_le()?);
  let paused = cur.read_bool()?;
  Ok(GlobalConfiguration::new(
    authority,
    canonical_mint,
    global_vault,
    perp_asset_map,
    withdraw_queue,
    num_markets,
    taker_fee_bps,
    maker_fee_bps,
    paused,
  ))
}

/// Decodes a Phoenix Eternal [`MarketHeader`] after verifying `expected_discriminant`.
pub fn decode_market_header(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<MarketHeader, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let asset_id = AssetId::new(cur.read_u32_le()?);
  let orderbook = cur.read_pubkey()?;
  let spline_collection = cur.read_pubkey()?;
  let oracle = cur.read_pubkey()?;
  let quote_atoms_per_tick = QuoteAtoms::new(cur.read_u64_le()?);
  let base_lots_decimals = cur.read_u8()?;
  let initial_margin_bps = Bps::new(cur.read_u32_le()?);
  let maintenance_margin_bps = Bps::new(cur.read_u32_le()?);
  let cumulative_funding_index = cur.read_i128_le()?;
  let last_funding_timestamp = TimestampSec::new(cur.read_i64_le()?);
  let active = cur.read_bool()?;
  Ok(MarketHeader::new(
    asset_id,
    orderbook,
    spline_collection,
    oracle,
    quote_atoms_per_tick,
    base_lots_decimals,
    initial_margin_bps,
    maintenance_margin_bps,
    cumulative_funding_index,
    last_funding_timestamp,
    active,
  ))
}

/// Decodes a Phoenix Eternal [`OrderbookHeader`] after verifying `expected_discriminant`.
pub fn decode_orderbook_header(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<OrderbookHeader, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let market = cur.read_pubkey()?;
  let next_order_sequence_number = OrderSequenceNumber::new(cur.read_u64_le()?);
  let num_bids = cur.read_u32_le()?;
  let num_asks = cur.read_u32_le()?;
  let last_updated_slot = SlotU64::new(cur.read_u64_le()?);
  Ok(OrderbookHeader::new(
    market,
    next_order_sequence_number,
    num_bids,
    num_asks,
    last_updated_slot,
  ))
}

/// Decodes a Phoenix Eternal [`SplineCollectionHeader`] after verifying `expected_discriminant`.
pub fn decode_spline_collection_header(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<SplineCollectionHeader, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let market = cur.read_pubkey()?;
  let num_splines = cur.read_u32_le()?;
  let last_updated_slot = SlotU64::new(cur.read_u64_le()?);
  Ok(SplineCollectionHeader::new(
    market,
    num_splines,
    last_updated_slot,
  ))
}

/// Decodes a Phoenix Eternal [`ConditionalOrderHeader`] after verifying `expected_discriminant`.
pub fn decode_conditional_order_header(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<ConditionalOrderHeader, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let trader = cur.read_pubkey()?;
  let active_count = cur.read_u32_le()?;
  let next_sequence_number = OrderSequenceNumber::new(cur.read_u64_le()?);
  Ok(ConditionalOrderHeader::new(
    trader,
    active_count,
    next_sequence_number,
  ))
}

/// Decodes a Phoenix Eternal [`StopLossesHeader`] after verifying `expected_discriminant`.
pub fn decode_stop_losses_header(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<StopLossesHeader, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let trader = cur.read_pubkey()?;
  let active_count = cur.read_u32_le()?;
  Ok(StopLossesHeader::new(trader, active_count))
}

/// Decodes a Phoenix Eternal [`EscrowHeader`] after verifying `expected_discriminant`.
pub fn decode_escrow_header(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<EscrowHeader, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let authority = cur.read_pubkey()?;
  let pending_quote_atoms = QuoteAtoms::new(cur.read_u64_le()?);
  let pending_requests = cur.read_u32_le()?;
  Ok(EscrowHeader::new(
    authority,
    pending_quote_atoms,
    pending_requests,
  ))
}

/// Decodes a Phoenix Eternal [`PermissionAccount`] after verifying `expected_discriminant`.
pub fn decode_permission_account(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<PermissionAccount, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let authority = cur.read_pubkey()?;
  let delegate = cur.read_pubkey()?;
  let permissions = cur.read_u64_le()?;
  let expires_at = TimestampSec::new(cur.read_i64_le()?);
  Ok(PermissionAccount::new(
    authority,
    delegate,
    permissions,
    expires_at,
  ))
}

/// Decodes a Flight [`FlightGlobalState`] PDA after verifying `expected_discriminant`.
pub fn decode_flight_global_state(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<FlightGlobalState, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let authority = cur.read_pubkey()?;
  let phoenix_program_id = cur.read_pubkey()?;
  let max_builder_fee_bps = Bps::new(cur.read_u32_le()?);
  let protocol_fee_share_bps = Bps::new(cur.read_u32_le()?);
  let bump = cur.read_u8()?;
  Ok(FlightGlobalState::new(
    authority,
    phoenix_program_id,
    max_builder_fee_bps,
    protocol_fee_share_bps,
    bump,
  ))
}

/// Decodes a Flight [`FlightBuilderState`] PDA after verifying `expected_discriminant`.
pub fn decode_flight_builder_state(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<FlightBuilderState, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let builder_authority = cur.read_pubkey()?;
  let onboarder_signer = cur.read_pubkey()?;
  let fee_recipient_trader = cur.read_pubkey()?;
  let default_taker_fee_bps = Bps::new(cur.read_u32_le()?);
  let default_maker_fee_bps = Bps::new(cur.read_u32_le()?);
  let total_fees_quote_atoms = QuoteAtoms::new(cur.read_u64_le()?);
  let bump = cur.read_u8()?;
  Ok(FlightBuilderState::new(
    builder_authority,
    onboarder_signer,
    fee_recipient_trader,
    default_taker_fee_bps,
    default_maker_fee_bps,
    total_fees_quote_atoms,
    bump,
  ))
}

/// Decodes an Ember [`EmberVaultState`] PDA after verifying `expected_discriminant`.
pub fn decode_ember_vault_state(
  bytes: &[u8],
  expected_discriminant: &[u8; 8],
) -> Result<EmberVaultState, AccountDecodeError> {
  let mut cur = BinaryCursor::new(bytes);
  cur.expect_discriminant(expected_discriminant)?;
  let authority = cur.read_pubkey()?;
  let vault_pda = cur.read_pubkey()?;
  let total_shares = cur.read_u128_le()?;
  let total_quote_atoms = QuoteAtoms::new(cur.read_u64_le()?);
  let performance_fee_bps = Bps::new(cur.read_u32_le()?);
  let bump = cur.read_u8()?;
  Ok(EmberVaultState::new(
    authority,
    vault_pda,
    total_shares,
    total_quote_atoms,
    performance_fee_bps,
    bump,
  ))
}
