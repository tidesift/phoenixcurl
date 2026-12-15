//! Companion Solana program data models: Flight builder codes (`F1ight...`), Ember liquidity
//! vaults (`EMBER...`), Hawkeye on-chain simulation views (`RiSeVw...`), and Flicker on-chain
//! TWAP orders (`FLickry...`).

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Utf8Bytes,
  decimal::{Bps, Decimal, SlotU64, TimestampSec},
  enums::Side,
  ids::MarketSymbol,
  solana::Pubkey,
};

/// Flight builder-code fee configuration attached to order routing via
/// `FlightInstruction::ProxyInstruction` or `ProxyInstructionWithFeeOverride`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlightBuilderConfig {
  /// Builder authority public key (`builder_authority` PDA seed).
  builder_authority: Pubkey,
  /// Builder fee rate in basis points.
  fee_bps: Bps,
  /// Optional explicit fee override flag (selects `ProxyInstructionWithFeeOverride`).
  #[view(default(value = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  use_fee_override: bool,
}

/// Flight builder fee schedule distinguishing immediate taker routing vs. T+1 escrow maker fees.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlightFeeSchedule {
  /// Taker / crossing-limit builder fee routed directly in-transaction (in bps).
  taker_fee_bps: Bps,
  /// Resting-maker / conditional builder fee settled via T+1 escrow (in bps).
  maker_fee_bps: Bps,
  /// Maximum allowed fee cap enforced by Flight `GlobalState` (in bps).
  max_fee_bps: Bps,
}

/// Summary of a registered Flight builder (`F1ight...`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlightBuilderStateSummary {
  /// Builder authority wallet public key.
  builder_authority: Pubkey,
  /// Derived Flight `BuilderState` PDA address.
  builder_state_pda: Pubkey,
  /// Builder's Phoenix trader account receiving fees.
  fee_recipient_trader: Pubkey,
  /// Optional authorized onboarder signer public key.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  onboarder_signer: Option<Pubkey>,
  /// Active builder fee schedule.
  fee_schedule: FlightFeeSchedule,
  /// Cumulative fees earned in quote currency.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total_fees_earned: Option<Decimal>,
  /// Optional human-readable builder name.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  name: Option<Utf8Bytes>,
}

/// T+1 Flight builder fee escrow claim summary (`AcceptEscrowRequest` / `ClaimFees`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlightEscrowSummary {
  /// On-chain `EscrowHeader` account address.
  escrow_pubkey: Pubkey,
  /// Builder authority entitled to claim.
  builder_authority: Pubkey,
  /// Claimable quote balance pending acceptance.
  claimable_amount: Decimal,
  /// Timestamp when the T+1 escrow unlocks, if applicable.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  unlock_timestamp: Option<TimestampSec>,
}

/// Ember liquidity vault summary (`EMBER...`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EmberVaultSummary {
  /// Ember vault state PDA (`[PHOENIX_PROGRAM_ID, b"state"]`).
  state_pda: Pubkey,
  /// Ember vault custody PDA (`[PHOENIX_PROGRAM_ID, b"vault"]`).
  vault_pda: Pubkey,
  /// Optional human-readable vault label.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  name: Option<Utf8Bytes>,
  /// Total value locked in quote currency.
  tvl: Decimal,
  /// Current net asset value per vault share.
  share_price: Decimal,
  /// Optional 30-day annualized return.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  apr_30d: Option<Decimal>,
  /// Optional total depositor count.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  depositor_count: Option<u64>,
  /// Whether new deposits are currently open.
  #[cfg_attr(feature = "serde", serde(default))]
  deposits_open: bool,
}

/// Individual depositor position in an Ember liquidity vault.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EmberVaultPosition {
  /// Depositor wallet authority.
  depositor: Pubkey,
  /// Ember vault state PDA.
  vault_state_pda: Pubkey,
  /// Vault shares owned.
  shares: Decimal,
  /// Current quote value of owned shares.
  equity: Decimal,
  /// Optional cumulative PnL earned in the vault.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pnl: Option<Decimal>,
  /// Optional earliest withdrawal unlock timestamp in Unix seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  lockup_expires_at: Option<TimestampSec>,
}

/// Request payload for building an Ember vault deposit instruction (`EmberInstruction::Deposit`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EmberVaultDepositRequest {
  /// Depositor wallet authority.
  depositor: Pubkey,
  /// Ember vault state PDA.
  vault_state_pda: Pubkey,
  /// Quote amount to deposit.
  amount: Decimal,
}

/// Request payload for building an Ember vault withdrawal instruction
/// (`EmberInstruction::Withdraw`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EmberVaultWithdrawRequest {
  /// Depositor wallet authority.
  depositor: Pubkey,
  /// Ember vault state PDA.
  vault_state_pda: Pubkey,
  /// Vault shares to redeem.
  shares: Decimal,
}

/// On-chain margin calculation returned by Hawkeye (`view_margin` / `view_margin_for_asset`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct HawkeyeMarginView {
  /// Total weighted collateral equity.
  equity: Decimal,
  /// Initial margin requirement.
  initial_margin_requirement: Decimal,
  /// Maintenance margin requirement.
  maintenance_margin_requirement: Decimal,
  /// Free withdrawable collateral.
  free_collateral: Decimal,
  /// Solana slot of the simulated view.
  slot: SlotU64,
}

/// Estimated liquidation price returned by Hawkeye (`view_liquidation_price`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct HawkeyeLiquidationView {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Estimated liquidation price (`None` if the position cannot be liquidated at positive price).
  liquidation_price: Option<Decimal>,
  /// Solana slot of the simulated view.
  slot: SlotU64,
}

/// On-chain best bid/offer snapshot returned by Hawkeye (`view_bbo`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct HawkeyeBboView {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Best bid price, if any.
  best_bid: Option<Decimal>,
  /// Best ask price, if any.
  best_ask: Option<Decimal>,
  /// Solana slot of the simulated view.
  slot: SlotU64,
}

/// Simulated order execution quote across FIFO + Spline liquidity returned by Hawkeye
/// (`view_order_quote`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct HawkeyeOrderQuote {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Quoted order side (`"bid"` or `"ask"`).
  side: Side,
  /// Requested base quantity.
  requested_size: Decimal,
  /// Estimated executable base quantity.
  filled_size: Decimal,
  /// Volume-weighted average execution price.
  average_price: Decimal,
  /// Estimated protocol + builder fees in quote currency.
  estimated_fee: Decimal,
  /// Solana slot of the simulated quote.
  slot: SlotU64,
}

/// Flicker on-chain TWAP order parameters (`PlaceTWAPOrder`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlickerTwapConfig {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Execution side (`"bid"` or `"ask"`).
  side: Side,
  /// Total base size to execute across slices.
  total_size: Decimal,
  /// Total execution horizon in seconds.
  duration_secs: u64,
  /// Minimum interval between slice executions in seconds.
  interval_secs: u64,
  /// Optional limit price bound.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  limit_price: Option<Decimal>,
  /// Whether slices are strictly reduce-only.
  #[view(default(value = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  reduce_only: bool,
}

/// Flicker on-chain TWAP execution progress summary.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FlickerTwapStatus {
  /// On-chain Flicker TWAP account address.
  twap_account: Pubkey,
  /// Number of slices executed so far.
  slices_executed: u32,
  /// Total scheduled slices.
  slices_total: u32,
  /// Cumulative base size filled so far.
  filled_size: Decimal,
  /// Volume-weighted average fill price so far, if any slice executed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  average_fill_price: Option<Decimal>,
  /// Timestamp of the next eligible slice execution in Unix seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_execution_at: Option<TimestampSec>,
}
