//! Exchange status, global keys, market specifications, Spline liquidity configuration,
//! multi-collateral assets, exchange snapshots, and RWA market calendars.

// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::collections::BTreeMap;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Decimal, SlotU64, StringSlotU64, TimestampSec, UiValue},
  enums::{
    AssetClass, CalendarSessionKind, CommodityMarketState, EarningsTime, MarketStatus,
    RunningState, ValidationRule,
  },
  ids::{AssetId, AssetSymbol, CollateralAssetIndex, MarketCalendarId, MarketSymbol},
  solana::Pubkey,
};

#[cfg(feature = "serde")]
const fn default_true() -> bool {
  true
}

#[cfg(feature = "serde")]
fn default_running_state() -> RunningState {
  RunningState::Unknown
}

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
  #[cfg_attr(feature = "serde", serde(default = "default_running_state"))]
  running_state: RunningState,
  /// Whether onboarding or trading is currently invite-gated.
  gated: bool,
  /// Whether collateral withdrawals are currently enabled.
  #[cfg_attr(feature = "serde", serde(default = "default_true"))]
  withdrawals_available: bool,
}

/// On-chain governance and risk authority public keys for the exchange.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AuthoritySet {
  /// Root governance authority public key.
  root_authority: Pubkey,
  /// Risk parameter authority public key.
  risk_authority: Pubkey,
  /// Market listing and parameter authority public key.
  market_authority: Pubkey,
  /// Oracle price update authority public key.
  oracle_authority: Pubkey,
  /// Auto-deleveraging authority public key, when reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  adl_authority: Option<Pubkey>,
  /// Risk order-cancellation authority public key, when reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cancel_authority: Option<Pubkey>,
  /// Backstop liquidation authority public key, when reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  backstop_authority: Option<Pubkey>,
}

/// Global Solana account addresses returned by `GET /v1/view/exchange/keys`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeKeys {
  /// Optional active Phoenix Eternal program ID echoed by the API.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  program_id: Option<Pubkey>,
  /// `GlobalConfiguration` PDA address (`globalConfig`).
  #[cfg_attr(feature = "serde", serde(alias = "globalConfiguration"))]
  global_config: Pubkey,
  /// Currently active exchange authority set.
  current_authorities: AuthoritySet,
  /// Pending exchange authority set awaiting activation.
  pending_authorities: AuthoritySet,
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
}

/// Position-size leverage bracket inside [`MarketInfo`] and [`ExchangeMarketSnapshot`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LeverageTier {
  /// Maximum allowed leverage in this tier.
  max_leverage: Decimal,
  /// Maximum position size in base lots covered by this tier.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  max_size_base_lots: u64,
  /// Limit-order margin risk factor (percentage on view routes or basis points on snapshots).
  limit_order_risk_factor: Decimal,
  /// Optional limit-order margin risk factor in basis points (`6000` = 60%).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  limit_order_risk_factor_bps: Option<u16>,
}

/// Margin and liquidation risk factor thresholds for a perpetual market.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RiskFactors {
  /// Maintenance margin risk factor percentage.
  maintenance: Decimal,
  /// Optional maintenance margin risk factor in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  maintenance_bps: Option<u16>,
  /// Backstop liquidation risk factor percentage.
  backstop: Decimal,
  /// Optional backstop liquidation risk factor in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  backstop_bps: Option<u16>,
  /// High-risk threshold percentage.
  high_risk: Decimal,
  /// Optional high-risk threshold in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  high_risk_bps: Option<u16>,
  /// Positive unrealized PnL risk factor percentage.
  upnl: Decimal,
  /// Optional positive unrealized PnL risk factor in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  upnl_bps: Option<u16>,
  /// Positive unrealized PnL risk factor percentage for withdrawals.
  upnl_for_withdrawals: Decimal,
  /// Optional positive unrealized PnL risk factor in basis points for withdrawals.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  upnl_for_withdrawals_bps: Option<u16>,
  /// Cancel-order risk factor percentage.
  cancel_order: Decimal,
  /// Optional cancel-order risk factor in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cancel_order_bps: Option<u16>,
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

/// Lower and upper price clamp bounds inside [`CommodityMetadata`].
///
/// Accepts both `{ lower, upper }` (snapshot/WS payloads) and `{ min, max }` (market view
/// payloads).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketPriceBand {
  /// Lower price clamp bound (`lower` or `min`).
  #[cfg_attr(feature = "serde", serde(alias = "min"))]
  lower: UiValue,
  /// Upper price clamp bound (`upper` or `max`).
  #[cfg_attr(feature = "serde", serde(alias = "max"))]
  upper: UiValue,
}

/// Commodity / RWA session clamp metadata inside [`MarketInfo`] and [`ExchangeMarketSnapshot`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CommodityMetadata {
  /// Whether this market uses commodity/RWA session clamps.
  is_commodity: bool,
  /// Whether the market is currently in a reopen transition.
  is_reopen: bool,
  /// Whether the market is currently in after-hours mode.
  is_after_hours: bool,
  /// Current commodity market state (`"active"`, `"reopen"`, or `"afterHours"`).
  status: CommodityMarketState,
  /// Scaled after-hours execution radius (`UiValue { value, decimals, ui }`).
  after_hours_radius: UiValue,
  /// Last known external index price used during after-hours/reopen clamping.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_known_index_price: Option<UiValue>,
  /// Mark-price clamp band around the last known index price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price_band: Option<MarketPriceBand>,
  /// Execution-visible orderbook price clamp band.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  execution_price_band: Option<MarketPriceBand>,
  /// Unix second timestamp when `last_known_index_price` expires.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_index_expiry_timestamp: Option<TimestampSec>,
}

/// Scheduled corporate earnings entry (`earningsDatesV2`) on equity perpetual markets.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EarningsDate {
  /// ISO-8601 date string (`YYYY-MM-DD`).
  #[view(get(const = false))]
  date: Utf8Bytes,
  /// Optional reporting session (`"amc"` or `"bmo"`).
  #[cfg_attr(feature = "serde", serde(default))]
  time: Option<EarningsTime>,
}

/// Calendar reference metadata embedded inside [`MarketMetadata`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketCalendarSummary {
  /// Stable market calendar identifier (for example, `"cme_commodities"`).
  id: MarketCalendarId,
  /// Human-readable calendar description.
  #[view(get(const = false))]
  description: Utf8Bytes,
  /// Public URI pointing to the calendar JSON definition.
  #[view(get(const = false))]
  calendar_uri: Utf8Bytes,
  /// SHA-256 hex digest of the calendar JSON content.
  #[view(get(const = false))]
  content_sha256: Utf8Bytes,
  /// Optional RFC 3339 UTC timestamp of the next scheduled session transition.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_market_transition_utc: Option<Utf8Bytes>,
}

/// Descriptive off-chain metadata embedded on [`MarketInfo`] and [`ExchangeMarketSnapshot`].
///
/// Note that `asset_class` and `tokens_xyz_asset_id` are nullable on live mainnet markets (for
/// example, pre-IPO or newly listed markets such as `SPCX`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketMetadata {
  /// Known earnings timestamps (RFC 3339) in ascending order.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  earnings_dates: ThinVec<Utf8Bytes>,
  /// Structured earnings dates with optional AMC/BMO session labels.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  earnings_dates_v2: ThinVec<EarningsDate>,
  /// Optional human-readable asset name (for example, `"Solana"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  name: Option<Utf8Bytes>,
  /// Optional asset description.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  description: Option<Utf8Bytes>,
  /// Optional search alias tickers.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "ThinVec::is_empty")
  )]
  search_aliases: ThinVec<Utf8Bytes>,
  /// Classification tags (for example, `"solana"`, `"l1"`, `"featured"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "ThinVec::is_empty")
  )]
  classifications: ThinVec<Utf8Bytes>,
  /// Optional logo image URI.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  logo_uri: Option<Utf8Bytes>,
  /// Optional CoinGecko asset identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  coin_gecko_id: Option<Utf8Bytes>,
  /// Optional CoinMarketCap numeric identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  coin_market_cap_id: Option<i64>,
  /// Optional external `tokens.xyz` asset identifier (nullable on live mainnet).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  tokens_xyz_asset_id: Option<Utf8Bytes>,
  /// Optional RWA trading calendar reference.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  calendar: Option<MarketCalendarSummary>,
  /// Optional hex brand color for UI display.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_color: Option<Utf8Bytes>,
  /// Optional circulating supply or shares outstanding.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  circulating_supply: Option<Decimal>,
  /// Optional asset class classification (`crypto`, `equities`, `commodities`, `other`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  asset_class: Option<AssetClass>,
}

/// Optional live stats seed embedded on [`MarketInfo`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStatsSnapshot {
  /// Solana slot of the snapshot.
  slot: SlotU64,
  /// Intra-slot sequence index.
  slot_index: u32,
  /// Open interest in base lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  open_interest_base_lots: u64,
  /// Funding interval start timestamp in Unix seconds.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  funding_start_interval_timestamp: u64,
  /// Cumulative funding rate in raw protocol units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::i64_str_or_num"))]
  cumulative_funding_rate: i64,
}

/// Complete Phoenix Eternal perpetual market specification returned by
/// `GET /v1/view/exchange/markets`, `GET /v1/view/exchange/market/{symbol}`, and
/// [`ExchangeView`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketInfo {
  /// Market ticker symbol (for example, `"SOL"`, `"BTC"`, `"NVDA"`, `"SPCX"`).
  symbol: MarketSymbol,
  /// Optional display label for the market.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name: Option<Utf8Bytes>,
  /// Numeric perpetual asset ID.
  asset_id: AssetId,
  /// Current market lifecycle status (`marketStatus`).
  market_status: MarketStatus,
  /// Optional classification metadata (`assetClass` may be omitted or null).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  metadata: Option<MarketMetadata>,
  /// Optional commodity/RWA clamp metadata.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  commodity_metadata: Option<CommodityMetadata>,
  /// On-chain Phoenix Eternal `Market` Solana account address.
  market_pubkey: Pubkey,
  /// On-chain `SplineCollectionHeader` PDA address derived from `market_pubkey`.
  spline_pubkey: Pubkey,
  /// Tick size in quote lots per base lot per tick.
  tick_size: u64,
  /// Signed base-lot decimal exponent (`10^-baseLotsDecimals` per base lot).
  base_lots_decimals: i8,
  /// Taker fee fraction.
  taker_fee: Decimal,
  /// Maker fee fraction (negative indicates a rebate).
  maker_fee: Decimal,
  /// Position-size leverage tiers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  leverage_tiers: ThinVec<LeverageTier>,
  /// Maintenance, backstop, high-risk, uPnL, and cancel-order risk factors.
  risk_factors: RiskFactors,
  /// Funding settlement interval in seconds.
  funding_interval_seconds: u32,
  /// Funding period denominator in seconds.
  funding_period_seconds: u32,
  /// Maximum absolute funding rate per interval.
  max_funding_rate_per_interval: Decimal,
  /// Optional maximum absolute funding rate per interval expressed as a percentage of notional.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_funding_rate_per_interval_percentage: Option<Decimal>,
  /// Open interest cap in base lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  open_interest_cap_base_lots: u64,
  /// Maximum liquidation size in base lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  max_liquidation_size_base_lots: u64,
  /// Whether this market only supports isolated margin positions.
  isolated_only: bool,
  /// Optional live stats snapshot for seeding clients prior to WebSocket updates.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stats_snapshot: Option<MarketStatsSnapshot>,
}

/// Standalone oracle price for a non-perp spot collateral asset (`SpotAssetConfig::oracle_price`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotOraclePriceView {
  /// Price in ticks per synthetic base lot.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  ticks: u64,
  /// Quote lots per synthetic base lot per tick.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  tick_size: u64,
  /// Signed base-lot decimal exponent of the synthetic base lot.
  base_lot_decimals: i8,
  /// Optional chain slot of the latest accepted oracle price write.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::opt_u64_str_or_num"
    )
  )]
  last_update_slot: Option<u64>,
  /// Optional Unix second timestamp of the latest accepted oracle price update.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::opt_u64_str_or_num"
    )
  )]
  last_update_timestamp: Option<u64>,
  /// Optional valuation staleness threshold in slots (`0` disables the oracle).
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::opt_u64_str_or_num"
    )
  )]
  stale_threshold_slots: Option<u64>,
  /// Optional hard-stale multiplier applied to `stale_threshold_slots`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  hard_stale_multiplier: Option<u8>,
}

/// Live on-chain risk configuration for a non-quote spot collateral asset.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotAssetConfig {
  /// SPL token mint address (`None` for native SOL).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mint: Option<Pubkey>,
  /// Whether this asset is currently enabled as collateral.
  is_active: bool,
  /// Optional linked perpetual market asset index used for valuation.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  perp_asset_index: Option<AssetId>,
  /// Optional linked perpetual market ticker symbol.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  perp_market_symbol: Option<MarketSymbol>,
  /// Maximum balance a single trader may hold, in native asset units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  max_per_trader_balance: u64,
  /// Maximum aggregate balance across all traders, in native asset units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  max_global_balance: u64,
  /// Current aggregate balance across all traders, in native asset units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  curr_global_balance: u64,
  /// Minimum margin haircut discount in basis points (at zero balance).
  min_margin_discount_bps: u32,
  /// Maximum margin haircut discount in basis points (at global cap).
  max_margin_discount_bps: u32,
  /// Maximum liquidation discount in basis points.
  max_liquidation_discount_bps: u32,
  /// Minimum liquidation slippage in basis points.
  min_liquidation_slippage_bps: u32,
  /// Maximum liquidatable size per liquidation call, in native asset units.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  max_liquidation_size: u64,
  /// Standalone oracle price when the asset is not valued via a perpetual market.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  oracle_price: Option<SpotOraclePriceView>,
}

/// Optional UI presentation metadata attached to a [`CollateralAsset`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralAssetMetadata {
  /// Optional display symbol for user interfaces.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_symbol: Option<Utf8Bytes>,
  /// Optional logo image URI.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  logo_uri: Option<Utf8Bytes>,
  /// Optional hex brand color for user interfaces.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_color: Option<Utf8Bytes>,
}

/// Multi-collateral asset entry returned inside [`CollateralAssetsResponse`]
/// (`GET /v1/collateral/assets`) and [`ExchangeSnapshot`].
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
  /// Native-unit decimal precision.
  decimals: u32,
  /// Live spot-collateral risk configuration (`None` for canonical quote collateral USDC).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spot: Option<SpotAssetConfig>,
  /// Optional UI presentation metadata.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  metadata: Option<CollateralAssetMetadata>,
}

/// Response payload for `GET /v1/collateral/assets`.
///
/// `slot` is encoded as a quoted base-10 string (`"480290723"`), unlike
/// `/v1/view/orderbook/{symbol}` which uses an integer `slot`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralAssetsResponse {
  /// Optional Solana slot encoded as a quoted base-10 string (`"480290723"`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<StringSlotU64>,
  /// Supported multi-collateral assets (`USDC`, `SOL`, `cbBTC`, `hSOL`, `wETH`, `wHYPE`, `JitoSOL`).
  #[view(get(const = false))]
  assets: ThinVec<CollateralAsset>,
}

/// Public exchange view returned by `GET /v1/view/exchange`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeView {
  /// Global on-chain Solana program and PDA addresses.
  keys: ExchangeKeys,
  /// Active perpetual market specifications.
  #[view(get(const = false))]
  markets: ThinVec<MarketInfo>,
}

/// Exchange-level configuration and status state inside [`ExchangeSnapshot`] and WebSocket
/// `exchange` snapshots/deltas.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeStateSnapshot {
  /// Active Phoenix Eternal program ID.
  program_id: Pubkey,
  /// `GlobalConfiguration` PDA address.
  global_config: Pubkey,
  /// Active authority set.
  current_authorities: AuthoritySet,
  /// Canonical quote SPL mint address.
  canonical_mint: Pubkey,
  /// USDC SPL mint address.
  usdc_mint: Pubkey,
  /// Global collateral vault address.
  global_vault: Pubkey,
  /// `PerpAssetMap` registry address.
  perp_asset_map: Pubkey,
  /// `GlobalTraderIndex` account addresses.
  #[view(get(const = false))]
  global_trader_index: ThinVec<Pubkey>,
  /// `ActiveTraderBuffer` account addresses.
  #[view(get(const = false))]
  active_trader_buffer: ThinVec<Pubkey>,
  /// `WithdrawQueue` account address.
  withdraw_queue: Pubkey,
  /// Pending withdrawal throttle replenishment amount.
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde::u64_str_or_num")
  )]
  pending_withdraw_throttle_replenishment: u64,
  /// Raw on-chain exchange status bitmask.
  exchange_status_bits: u8,
  /// Human-readable enabled exchange status feature flags.
  #[view(get(const = false))]
  exchange_status_features: ThinVec<Utf8Bytes>,
  /// Effective operational running state.
  #[cfg_attr(feature = "serde", serde(default = "default_running_state"))]
  running_state: RunningState,
  /// Whether the exchange is currently active.
  active: bool,
  /// Whether onboarding is currently invite-gated.
  gated: bool,
  /// Whether withdrawals are currently enabled.
  #[cfg_attr(feature = "serde", serde(default = "default_true"))]
  withdrawals_available: bool,
}

/// Funding interval parameters inside [`ExchangeMarketSnapshot`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeFundingConfig {
  /// Funding settlement interval in seconds.
  funding_interval_seconds: u64,
  /// Funding rate normalization period in seconds.
  funding_period_seconds: u64,
  /// Maximum absolute funding rate per interval in protocol units.
  max_funding_rate_per_interval: i64,
}

/// Fee schedule update payload inside WebSocket `exchange` market parameter deltas.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeFeeConfig {
  /// Taker fee fraction.
  taker_fee: Decimal,
  /// Maker fee fraction (negative indicates a rebate).
  maker_fee: Decimal,
}

/// On-chain mark-price computation and staleness parameters inside [`ExchangeMarketSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeMarkPriceParameters {
  /// EMA window length in slots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  ema_period_slots: u64,
  /// EMA divergence clamp radius.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  ema_diff_radius: u64,
  /// Book-price clamp radius.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  book_price_radius: u64,
  /// Commodities after-hours radius in ticks.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  commodities_after_hours_radius: u64,
  /// Commodities after-hours radius in basis points.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  commodities_after_hours_radius_bps: u64,
  /// Weight assigned to adjusted spot oracle price.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  adjusted_exchange_spot_price_weight: u64,
  /// Weight assigned to local orderbook price.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  book_price_weight: u64,
  /// Weight assigned to external perpetual price.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  exchange_perp_price_weight: u64,
  /// Spot price staleness threshold in slots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  spot_price_stale_threshold: u64,
  /// Orderbook price staleness threshold in slots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  book_price_stale_threshold: u64,
  /// Hard-stale multiplier applied to book price staleness.
  #[cfg_attr(feature = "serde", serde(default))]
  book_hard_stale_multiplier: u8,
  /// External perp price staleness threshold in slots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  perp_price_stale_threshold: u64,
  /// Three-dimensional matrix of price-validity rules indexed by risk action.
  #[view(get(const = false))]
  risk_action_price_validity_rules: ThinVec<ThinVec<ThinVec<ValidationRule>>>,
  /// Maximum oracle divergence radius in basis points.
  oracle_divergence_radius: u16,
  /// Hard-stale multiplier applied to oracle staleness.
  #[cfg_attr(feature = "serde", serde(default))]
  oracle_hard_stale_multiplier: u8,
  /// Minimum quorum of oracle responses required.
  min_oracle_responses: u8,
}

/// Market specification entry inside [`ExchangeSnapshot`] and WebSocket `exchange` snapshots.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeMarketSnapshot {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Optional display label.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name: Option<Utf8Bytes>,
  /// Numeric perpetual asset ID.
  asset_id: AssetId,
  /// Current market lifecycle status.
  market_status: MarketStatus,
  /// On-chain `Market` account public key.
  market_pubkey: Pubkey,
  /// On-chain `SplineCollectionHeader` account public key.
  spline_pubkey: Pubkey,
  /// Tick size in quote lots per base lot per tick.
  tick_size: u64,
  /// Signed base-lot decimal exponent.
  base_lots_decimals: i8,
  /// Taker fee fraction.
  taker_fee: Decimal,
  /// Maker fee fraction (negative indicates a rebate).
  maker_fee: Decimal,
  /// Configured leverage tiers.
  #[view(get(const = false))]
  leverage_tiers: ThinVec<LeverageTier>,
  /// Margin and liquidation risk factors.
  risk_factors: RiskFactors,
  /// Funding interval and cap parameters.
  funding_config: ExchangeFundingConfig,
  /// Open interest cap in base lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  open_interest_cap_base_lots: u64,
  /// Maximum liquidation size in base lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  max_liquidation_size_base_lots: u64,
  /// Whether this market only supports isolated margin positions.
  isolated_only: bool,
  /// Mark-price computation and staleness parameters.
  mark_price_parameters: ExchangeMarkPriceParameters,
  /// Optional commodity/RWA session metadata.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  commodity_metadata: Option<CommodityMetadata>,
  /// Optional off-chain public market metadata.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  metadata: Option<MarketMetadata>,
}

/// Full sequenced exchange snapshot returned by `GET /v1/exchange/snapshot`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeSnapshot {
  /// Snapshot wire schema version.
  version: u16,
  /// Optional monotonic exchange stream sequence number.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::opt_u64_str_or_num"
    )
  )]
  sequence_number: Option<u64>,
  /// Solana slot at which this snapshot was captured.
  slot: SlotU64,
  /// Intra-slot sequence index.
  slot_index: u32,
  /// Exchange-level keys and operational state.
  exchange: ExchangeStateSnapshot,
  /// Active perpetual market snapshots.
  #[view(get(const = false))]
  markets: ThinVec<ExchangeMarketSnapshot>,
  /// Multi-collateral spot asset configurations.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  spot_collaterals: ThinVec<CollateralAsset>,
}

/// Single named session interval inside [`CalendarDaySchedule`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CalendarSessionRange {
  /// Session start wall-clock time (`HH:MM:SS`).
  #[view(get(const = false))]
  start: Utf8Bytes,
  /// Session end wall-clock time (`HH:MM:SS`).
  #[view(get(const = false))]
  end: Utf8Bytes,
  /// Session mode label (for example, `"EXTERNAL"` or `"INTERNAL"`).
  #[view(get(const = false))]
  mode: Utf8Bytes,
}

/// Single weekday or override-date session schedule inside [`CalendarSchedule`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CalendarDaySchedule {
  /// Ordered trading sessions for this day.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  sessions: ThinVec<CalendarSessionRange>,
}

/// Parsed weekly and holiday override schedule inside [`MarketCalendar`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CalendarSchedule {
  /// Optional IANA timezone identifier (defaults to `America/New_York` when omitted).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  timezone: Option<Utf8Bytes>,
  /// Recurring weekly schedules keyed by weekday label (for example, `"Mon"`).
  #[cfg_attr(feature = "serde", serde(default))]
  weekly_schedule: BTreeMap<Utf8Bytes, CalendarDaySchedule>,
  /// Specific date overrides keyed by ISO-8601 date (`YYYY-MM-DD`).
  #[cfg_attr(feature = "serde", serde(default))]
  date_overrides: BTreeMap<Utf8Bytes, CalendarDaySchedule>,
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
  /// Optional market symbol or calendar name (present on market and commodity calendar routes).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  market: Option<Utf8Bytes>,
  /// Optional stable calendar identifier (present on `/market-calendar` and `/market-calendar/{id}`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  market_calendar_id: Option<MarketCalendarId>,
  /// Optional calendar kind label (for example, `"equities"`, `"commodities"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  kind: Option<Utf8Bytes>,
  /// Optional human-readable description.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  description: Option<Utf8Bytes>,
  /// Optional backing storage path (present on `/v1/market-calendar/{id}`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  s3_path: Option<Utf8Bytes>,
  /// Optional public URI pointing to the calendar JSON document.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  calendar_uri: Option<Utf8Bytes>,
  /// Optional SHA-256 hex digest of `raw_json`.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  content_sha256: Option<Utf8Bytes>,
  /// RFC 3339 UTC timestamp when the server loaded this calendar.
  #[view(get(const = false))]
  loaded_at: Utf8Bytes,
  /// Optional RFC 3339 UTC timestamp when the calendar record was last updated.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  updated_at: Option<Utf8Bytes>,
  /// Raw JSON source text of the calendar schedule.
  #[view(get(const = false))]
  raw_json: Utf8Bytes,
  /// Optional structured weekly and override schedule.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  calendar: Option<CalendarSchedule>,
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
  /// Target market symbol or commodity calendar identifier.
  #[view(get(const = false))]
  market: Utf8Bytes,
  /// Optional calendar identifier (present on per-market calendar transition routes).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  market_calendar_id: Option<MarketCalendarId>,
  /// Optional public URI pointing to the calendar JSON document.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  calendar_uri: Option<Utf8Bytes>,
  /// RFC 3339 UTC timestamp when the calendar was loaded.
  #[view(get(const = false))]
  loaded_at: Utf8Bytes,
  /// Optional RFC 3339 UTC timestamp of the next scheduled session transition.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  utc_next_transition: Option<Utf8Bytes>,
  /// Optional session phase that begins at `utc_next_transition` (`"open"` or `"afterHours"`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_market_state: Option<CalendarSessionKind>,
  /// Current session phase (`"open"` or `"afterHours"`).
  current_state: CalendarSessionKind,
}
