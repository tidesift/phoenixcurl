//! Pure-data decoded on-chain Solana account models for Phoenix Eternal and its companion
//! programs (`#![forbid(unsafe_code)]`, pure `no_std`).
//!
//! Each struct models the strongly-typed Rust representation decoded by Layer 1 safe little-endian
//! binary readers from raw Solana `getAccountInfo` account bytes after verifying the 8-byte Anchor
//! discriminant (`SHA-256("account:<snake_name>")[..8]`).

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec,
  decimal::{
    BaseLots, Bps, QuoteAtoms, SignedBaseLots, SignedQuoteAtoms, SlotU64, Ticks, TimestampSec,
  },
  enums::Side,
  ids::{
    AssetId, ClientOrderId, CollateralAssetIndex, OrderSequenceNumber, SubaccountIndex,
    TraderPdaIndex,
  },
  solana::Pubkey,
};

/// Decoded on-chain `GlobalConfiguration` account (`account:global_configuration`, 2560 bytes on
/// mainnet `2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    const,
    attrs(
      inline,
      allow(
        clippy::too_many_arguments,
        reason = "on-chain GlobalConfiguration header carries 9 protocol configuration fields"
      )
    )
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GlobalConfiguration {
  /// Governance / admin authority public key.
  authority: Pubkey,
  /// Canonical quote / USDC mint public key.
  canonical_mint: Pubkey,
  /// Global collateral custody vault public key.
  global_vault: Pubkey,
  /// `PerpAssetMap` account address.
  perp_asset_map: Pubkey,
  /// `WithdrawQueueHeader` account address.
  withdraw_queue: Pubkey,
  /// Number of registered perpetual markets.
  num_markets: u32,
  /// Protocol default taker fee in basis points.
  taker_fee_bps: Bps,
  /// Protocol default maker fee/rebate in basis points.
  maker_fee_bps: Bps,
  /// Whether trading is globally paused.
  paused: bool,
}

/// Decoded on-chain `Market` header (`account:market`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    const,
    attrs(
      inline,
      allow(
        clippy::too_many_arguments,
        reason = "on-chain MarketHeader carries 11 core perpetual market parameters"
      )
    )
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketHeader {
  /// Numeric perpetual asset ID.
  asset_id: AssetId,
  /// Associated `OrderbookHeader` account address.
  orderbook: Pubkey,
  /// Associated `SplineCollectionHeader` account address.
  spline_collection: Pubkey,
  /// Oracle price feed account address.
  oracle: Pubkey,
  /// Quote atoms per discrete price tick.
  quote_atoms_per_tick: QuoteAtoms,
  /// Base-lot decimal exponent (`10^-base_lots_decimals`).
  base_lots_decimals: u8,
  /// Initial margin ratio in basis points.
  initial_margin_bps: Bps,
  /// Maintenance margin ratio in basis points.
  maintenance_margin_bps: Bps,
  /// Last settled cumulative funding index (scaled integer).
  cumulative_funding_index: i128,
  /// Last funding update timestamp in Unix seconds.
  last_funding_timestamp: TimestampSec,
  /// Whether matching is currently active on this market.
  active: bool,
}

/// Decoded on-chain `OrderbookHeader` account (`account:orderbook`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderbookHeader {
  /// Owning perpetual `Market` account address.
  market: Pubkey,
  /// Next order sequence number to be assigned on this book.
  next_order_sequence_number: OrderSequenceNumber,
  /// Number of active resting bid orders in the arena.
  num_bids: u32,
  /// Number of active resting ask orders in the arena.
  num_asks: u32,
  /// Last Solana slot in which the book was updated.
  last_updated_slot: SlotU64,
}

/// Decoded on-chain `SplineCollectionHeader` account (`account:spline_collection`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SplineCollectionHeader {
  /// Owning perpetual `Market` account address.
  market: Pubkey,
  /// Number of active spline liquidity curves.
  num_splines: u32,
  /// Last Solana slot in which spline curves were updated.
  last_updated_slot: SlotU64,
}

/// Single resting L3 order decoded from a Phoenix Eternal FIFO order book arena.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RestingOrder {
  /// Order sequence number uniquely identifying this resting order.
  order_sequence_number: OrderSequenceNumber,
  /// Order book side (`Bid` or `Ask`).
  side: Side,
  /// Discrete limit price in market ticks.
  price_in_ticks: Ticks,
  /// Remaining resting base lots.
  num_base_lots: BaseLots,
  /// Owning trader account index or authority pubkey.
  trader: Pubkey,
  /// 128-bit client order identifier.
  client_order_id: ClientOrderId,
  /// Last valid Unix timestamp in seconds (`0` for no expiry).
  last_valid_unix_timestamp_in_seconds: TimestampSec,
}

/// Single open perpetual position slot inside a decoded on-chain [`TraderAccount`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OnChainPosition {
  /// Numeric perpetual asset ID.
  asset_id: AssetId,
  /// Signed net base lots (`> 0` long, `< 0` short).
  base_lots: SignedBaseLots,
  /// Signed quote entry cost basis in atomic quote units.
  quote_atoms: SignedQuoteAtoms,
  /// Cumulative funding snapshot applied to this position.
  last_cumulative_funding_index: i128,
}

/// Decoded on-chain `Trader` account (`account:trader`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    const,
    attrs(
      inline,
      allow(
        clippy::too_many_arguments,
        reason = "on-chain TraderAccount carries identity, subaccount indices, margin balances, and positions"
      )
    )
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderAccount {
  /// Owning wallet authority public key.
  authority: Pubkey,
  /// Optional delegated trading signer (`Pubkey::ZERO` when undelegated).
  delegate: Pubkey,
  /// Trader PDA derivation index.
  pda_index: TraderPdaIndex,
  /// Subaccount index (`0` for cross-margin).
  subaccount_index: SubaccountIndex,
  /// Signed USDC quote collateral balance in atomic units.
  quote_atoms: SignedQuoteAtoms,
  /// Trader preference bitflags.
  preference_bits: u64,
  /// Active perpetual positions held by this trader account.
  #[view(get(const = false))]
  positions: ThinVec<OnChainPosition>,
  /// Number of open resting orders across markets.
  open_order_count: u32,
}

/// Single asset mapping inside an on-chain [`PerpAssetMap`] account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpAssetMapEntry {
  /// Numeric perpetual asset ID.
  asset_id: AssetId,
  /// Associated on-chain `Market` account address.
  market: Pubkey,
  /// Associated collateral index (if applicable).
  collateral_index: CollateralAssetIndex,
}

/// Decoded on-chain `PerpAssetMap` account (`account:perp_asset_map`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpAssetMap {
  /// Number of registered asset entries.
  count: u32,
  /// Asset-to-market registry entries.
  #[view(get(const = false))]
  entries: ThinVec<PerpAssetMapEntry>,
}

/// Decoded on-chain `ConditionalOrderHeader` account (`account:conditional_order`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ConditionalOrderHeader {
  /// Owning trader account address.
  trader: Pubkey,
  /// Number of active conditional orders stored in this account.
  active_count: u32,
  /// Next conditional order sequence number.
  next_sequence_number: OrderSequenceNumber,
}

/// Decoded on-chain `StopLosses` account header (`account:stop_losses`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StopLossesHeader {
  /// Owning trader account address.
  trader: Pubkey,
  /// Number of active stop-loss entries.
  active_count: u32,
}

/// Decoded on-chain `EscrowHeader` account (`account:escrow`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EscrowHeader {
  /// Builder or beneficiary authority public key.
  authority: Pubkey,
  /// Pending escrowed quote atoms.
  pending_quote_atoms: QuoteAtoms,
  /// Number of pending escrow requests.
  pending_requests: u32,
}

/// Decoded on-chain `PermissionAccount` (`account:permission_account`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PermissionAccount {
  /// Owning trader authority.
  authority: Pubkey,
  /// Authorized delegate public key.
  delegate: Pubkey,
  /// Granted permission bitmask.
  permissions: u64,
  /// Optional expiration timestamp in Unix seconds (`0` for non-expiring).
  expires_at: TimestampSec,
}

/// Decoded on-chain Flight `GlobalState` account (`account:global_state`, PDA seeded with
/// `[PHOENIX_PROGRAM_ID, b"global_state"]`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlightGlobalState {
  /// Flight governance authority.
  authority: Pubkey,
  /// Associated Phoenix Eternal program ID.
  phoenix_program_id: Pubkey,
  /// Maximum permitted builder fee rate in basis points.
  max_builder_fee_bps: Bps,
  /// Protocol share of builder fees in basis points.
  protocol_fee_share_bps: Bps,
  /// PDA bump seed.
  bump: u8,
}

/// Decoded on-chain Flight `BuilderState` account (`account:builder_state`, PDA seeded with
/// `[PHOENIX_PROGRAM_ID, builder_authority, b"builder_state"]`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlightBuilderState {
  /// Builder authority wallet public key.
  builder_authority: Pubkey,
  /// Authorized onboarder signer public key (`Pubkey::ZERO` if unset).
  onboarder_signer: Pubkey,
  /// Builder's Phoenix trader account receiving builder fees.
  fee_recipient_trader: Pubkey,
  /// Default taker fee in basis points.
  default_taker_fee_bps: Bps,
  /// Default maker fee in basis points.
  default_maker_fee_bps: Bps,
  /// Total accumulated quote atoms earned.
  total_fees_quote_atoms: QuoteAtoms,
  /// PDA bump seed.
  bump: u8,
}

/// Decoded on-chain Ember vault state PDA (`[PHOENIX_PROGRAM_ID, b"state"]`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EmberVaultState {
  /// Vault manager / authority public key.
  authority: Pubkey,
  /// Vault custody token account PDA (`[PHOENIX_PROGRAM_ID, b"vault"]`).
  vault_pda: Pubkey,
  /// Total issued vault shares.
  total_shares: u128,
  /// Total managed quote atoms.
  total_quote_atoms: QuoteAtoms,
  /// Performance fee in basis points.
  performance_fee_bps: Bps,
  /// PDA bump seed.
  bump: u8,
}

/// Decoded on-chain Flicker TWAP account (`FLickry...`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    const,
    attrs(
      inline,
      allow(
        clippy::too_many_arguments,
        reason = "on-chain FlickerTwapAccount carries trader, market, sizing, schedule, and progress fields"
      )
    )
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlickerTwapAccount {
  /// Owning trader authority.
  authority: Pubkey,
  /// Target perpetual asset ID.
  asset_id: AssetId,
  /// Order side (`Bid` or `Ask`).
  side: Side,
  /// Total target base lots across all slices.
  total_base_lots: BaseLots,
  /// Base lots filled so far.
  filled_base_lots: BaseLots,
  /// Optional limit tick bound (`0` for unpriced).
  limit_price_in_ticks: Ticks,
  /// Start timestamp in Unix seconds.
  start_timestamp: TimestampSec,
  /// Scheduled end timestamp in Unix seconds.
  end_timestamp: TimestampSec,
  /// Minimum interval between slices in seconds.
  interval_secs: u64,
  /// Whether this TWAP is active.
  active: bool,
}
