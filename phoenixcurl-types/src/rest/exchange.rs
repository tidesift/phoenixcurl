//! Exchange status, global keys, market specifications, Spline liquidity configuration,
//! multi-collateral assets, and RWA market calendars.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Decimal, SlotU64, StringSlotU64, TimestampSec, UiValue},
  enums::{AssetClass, CalendarSessionKind, MarketStatus, RunningState},
  ids::{AssetId, AssetSymbol, CollateralAssetIndex, MarketCalendarId, MarketSymbol},
  solana::Pubkey,
};

/// Exchange operational status returned by `GET /v1/view/exchange/status`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeStatus {
  /// Whether the exchange is currently active.
  active: bool,
  /// Detailed exchange running state (for example, `"active"`).
  running_state: RunningState,
  /// Whether onboarding or trading is currently invite-gated.
  gated: bool,
  /// Whether collateral withdrawals are currently enabled.
  withdrawals_available: bool,
}

/// Global Solana account addresses returned by `GET /v1/view/exchange/keys`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeKeys {
  /// `GlobalConfiguration` PDA address.
  #[cfg_attr(feature = "serde", serde(alias = "globalConfig"))]
  global_configuration: Pubkey,
  /// Canonical USDC/quote SPL mint address.
  canonical_mint: Pubkey,
  /// Global collateral vault token account address.
  global_vault: Pubkey,
  /// `PerpAssetMap` registry account address.
  perp_asset_map: Pubkey,
  /// `GlobalTraderIndex` account addresses.
  #[view(get(const = false))]
  global_trader_index: ThinVec<Pubkey>,
  /// `ActiveTraderBuffer` account addresses.
  #[view(get(const = false))]
  active_trader_buffer: ThinVec<Pubkey>,
  /// `WithdrawQueue` account address.
  withdraw_queue: Pubkey,
  /// Optional Phoenix Eternal program ID echoed by the API.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  phoenix_program_id: Option<Pubkey>,
  /// Optional Phoenix log authority PDA.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  log_authority: Option<Pubkey>,
}

/// Position-notional leverage bracket inside [`MarketInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LeverageTier {
  /// Maximum position notional covered by this tier.
  max_notional: Decimal,
  /// Maximum allowed leverage in this tier.
  max_leverage: Decimal,
  /// Initial margin fraction for this tier, if provided.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  initial_margin_fraction: Option<Decimal>,
  /// Maintenance margin fraction for this tier, if provided.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  maintenance_margin_fraction: Option<Decimal>,
}

/// Initial and maintenance margin risk parameters for a [`MarketInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskFactors {
  /// Base initial margin fraction.
  initial_margin_fraction: Decimal,
  /// Base maintenance margin fraction.
  maintenance_margin_fraction: Decimal,
  /// Optional liquidation fee fraction.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_fee_fraction: Option<Decimal>,
  /// Optional open-interest cap in base or quote terms.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  open_interest_cap: Option<Decimal>,
}

/// On-chain Spline Liquidity configuration associated with a perpetual market.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SplineLiquidityConfig {
  /// On-chain `SplineCollectionHeader` account address for this market.
  spline_pubkey: Pubkey,
  /// Whether Spline liquidity matching is currently active alongside the FIFO book.
  #[view(default(value = true))]
  #[cfg_attr(feature = "serde", serde(default))]
  enabled: bool,
  /// Optional maximum Spline quote capacity.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_quote_capacity: Option<Decimal>,
  /// Optional Spline execution band spread radius.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  execution_band_bps: Option<u32>,
}

/// Commodity-specific RWA contract metadata inside [`MarketInfo`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CommodityMetadata {
  /// Physical commodity unit (for example, `"oz"`, `"bbl"`, `"mmbtu"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  unit: Option<Utf8Bytes>,
  /// Reference futures exchange or benchmark identifier (for example, `"COMEX"`, `"NYMEX"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reference_exchange: Option<Utf8Bytes>,
  /// Reference contract ticker symbol.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reference_ticker: Option<Utf8Bytes>,
}

/// Scheduled corporate earnings entry (`earningsDatesV2`) on equity perpetual markets.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EarningsDate {
  /// ISO-8601 date string or scheduled earnings date label.
  #[view(get(const = false))]
  date: Utf8Bytes,
  /// Optional Unix timestamp in seconds for the earnings release.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timestamp: Option<TimestampSec>,
  /// Optional timing qualifier (for example, `"beforeOpen"`, `"afterClose"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timing: Option<Utf8Bytes>,
}

/// Descriptive classification metadata embedded on [`MarketInfo`].
///
/// Note that `asset_class` and `tokens_xyz_asset_id` are nullable on live mainnet markets (for
/// example, pre-IPO or newly listed markets such as `SPCX`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketMetadata {
  /// Optional asset class classification (`crypto`, `equities`, `commodities`, `forex`, `etf`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  asset_class: Option<AssetClass>,
  /// Optional UI display name.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name: Option<Utf8Bytes>,
  /// Optional underlying base asset symbol.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  base_asset: Option<AssetSymbol>,
  /// Optional quote settlement asset symbol.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quote_asset: Option<AssetSymbol>,
  /// Optional external `tokens.xyz` asset identifier (nullable on live mainnet).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  tokens_xyz_asset_id: Option<Utf8Bytes>,
  /// Optional RWA trading calendar identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  market_calendar_id: Option<MarketCalendarId>,
  /// Optional pre-IPO market indicator.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_pre_ipo: Option<bool>,
}

/// Complete Phoenix Eternal perpetual market specification returned by
/// `GET /v1/view/exchange/markets` and `GET /v1/view/exchange/market/{symbol}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketInfo {
  /// Market ticker symbol (for example, `"SOL"`, `"BTC"`, `"NVDA"`, `"SPCX"`).
  symbol: MarketSymbol,
  /// Numeric perpetual asset ID.
  asset_id: AssetId,
  /// On-chain Phoenix Eternal `Market` Solana account address.
  market_pubkey: Pubkey,
  /// Optional on-chain `SplineCollectionHeader` Solana account address.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spline_pubkey: Option<Pubkey>,
  /// Optional on-chain `OrderbookHeader` Solana account address.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  orderbook_pubkey: Option<Pubkey>,
  /// Current market lifecycle status.
  status: MarketStatus,
  /// Minimum discrete price increment.
  tick_size: Decimal,
  /// Base-lot decimal exponent (`10^-baseLotsDecimals` per base lot).
  base_lots_decimals: u8,
  /// Optional quote decimal precision.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quote_decimals: Option<u8>,
  /// Optional minimum order size in base units.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  min_order_size: Option<Decimal>,
  /// Optional maximum allowed leverage across tiers.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_leverage: Option<Decimal>,
  /// Position notional leverage tiers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  leverage_tiers: ThinVec<LeverageTier>,
  /// Initial and maintenance margin risk factors.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  risk_factors: Option<RiskFactors>,
  /// Scaled after-hours execution radius (`UiValue { value, decimals, ui }`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  after_hours_radius: Option<UiValue>,
  /// Optional classification metadata (`assetClass` may be omitted/null).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  metadata: Option<MarketMetadata>,
  /// Optional commodity metadata for RWA commodity perpetuals.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  commodity_metadata: Option<CommodityMetadata>,
  /// Scheduled corporate earnings dates for equity perpetuals.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  earnings_dates_v2: ThinVec<EarningsDate>,
  /// Optional Spline liquidity configuration.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spline_config: Option<SplineLiquidityConfig>,
  /// Optional Solana slot at which this market view was read.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
}

/// Multi-collateral asset entry returned inside [`CollateralAssetsResponse`]
/// (`GET /v1/collateral/assets`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralAsset {
  /// Sentinel-aware collateral index (`4294967295` for USDC, `4294901760` for native SOL).
  asset_index: CollateralAssetIndex,
  /// Collateral asset ticker (for example, `"USDC"`, `"SOL"`, `"cbBTC"`, `"JitoSOL"`).
  symbol: AssetSymbol,
  /// SPL token mint address (or wrapped SOL mint for native SOL).
  mint: Pubkey,
  /// On-chain SPL token decimal precision.
  decimals: u8,
  /// Collateral margin haircut / weight factor (for example, `1.0` for USDC, `0.9` for SOL).
  collateral_weight: Decimal,
  /// Optional oracle / mark USD price for the collateral asset.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_usd: Option<Decimal>,
  /// Optional maximum deposit cap in asset units.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  deposit_cap: Option<Decimal>,
  /// Optional flag indicating whether deposits are currently enabled.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  deposits_enabled: Option<bool>,
  /// Optional flag indicating whether withdrawals are currently enabled.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  withdrawals_enabled: Option<bool>,
}

/// Response payload for `GET /v1/collateral/assets`.
///
/// **Live-verified wire quirk:** `slot` is encoded as a **quoted base-10 string**
/// (`"480290723"`), unlike `/v1/view/orderbook/{symbol}` which uses an integer `slot`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralAssetsResponse {
  /// Solana slot encoded as a quoted base-10 string (`"480290723"`).
  slot: StringSlotU64,
  /// Supported multi-collateral assets (`USDC`, `SOL`, `cbBTC`, `hSOL`, `wETH`, `wHYPE`, `JitoSOL`).
  #[view(get(const = false))]
  assets: ThinVec<CollateralAsset>,
}

/// Full exchange snapshot payload returned by `GET /v1/exchange/snapshot` and `GET /v1/view/exchange`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeSnapshot {
  /// Solana slot at which this snapshot was captured.
  slot: SlotU64,
  /// Current exchange operational status.
  status: ExchangeStatus,
  /// Global on-chain Solana account keys, when included.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  keys: Option<ExchangeKeys>,
  /// Active perpetual market specifications.
  #[view(get(const = false))]
  markets: ThinVec<MarketInfo>,
  /// Supported multi-collateral assets, when included.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  collateral_assets: ThinVec<CollateralAsset>,
}

/// RWA equity or commodity market calendar schedule returned by
/// `GET /v1/market/{symbol}/market-calendar`, `/v1/market/commodity-calendar`, and
/// `/v1/market-calendar/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketCalendar {
  /// Calendar identifier.
  id: MarketCalendarId,
  /// Current trading session phase (`regular`, `preMarket`, `afterHours`, `closed`, `holiday`,
  /// `continuous`).
  current_session: CalendarSessionKind,
  /// Whether normal continuous matching is open right now.
  is_open: bool,
  /// Optional after-hours price radius bound active during extended sessions.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  after_hours_radius: Option<UiValue>,
  /// Optional next scheduled session transition.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_transition: Option<MarketCalendarTransition>,
}

/// Upcoming RWA session transition returned by
/// `GET /v1/market/{symbol}/next-market-calendar-transition` and
/// `GET /v1/market/next-commodity-market-transition`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketCalendarTransition {
  /// Session phase that begins at `transition_at`.
  next_session: CalendarSessionKind,
  /// Scheduled transition timestamp in Unix seconds.
  transition_at: TimestampSec,
  /// Optional market symbol when queried per market.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  symbol: Option<MarketSymbol>,
}
