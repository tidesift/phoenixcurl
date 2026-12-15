//! Trader state, capabilities, subaccounts, positions, PnL, order/trade/collateral/funding
//! history, conditional orders, TWAP orders, and authenticated notifications.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Decimal, SlotU64, TimestampMs, TimestampSec},
  enums::{
    CollateralEventKind, ConditionalOrderKind, MarginMode, OrderStatus, OrderType, PositionSide,
    Side, TriggerPriceKind,
  },
  error::Pagination,
  ids::{
    AssetSymbol, ClientOrderId, CollateralAssetIndex, MarketSymbol, OrderSequenceNumber,
    PositionId, SubaccountIndex, TraderPdaIndex,
  },
  solana::{Pubkey, Signature},
};

/// Single open or historical perpetual position snapshot (`/v1/users/{pubkey}/positions`,
/// `/v1/positions/{position_id}`, embedded in [`TraderState`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Position {
  /// Optional unique position identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  position_id: Option<PositionId>,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Position direction (`"long"` or `"short"`).
  side: PositionSide,
  /// Subaccount margin mode (`"cross"` or `"isolated"`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  margin_mode: Option<MarginMode>,
  /// Subaccount index (`0` for cross-margin).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subaccount_index: Option<SubaccountIndex>,
  /// Position size in base units (always non-negative; direction given by `side`).
  size: Decimal,
  /// Volume-weighted average entry price.
  entry_price: Decimal,
  /// Current mark price used for unrealized PnL.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  /// Estimated liquidation price, if applicable.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_price: Option<Decimal>,
  /// Current unrealized profit and loss in quote currency.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  unrealized_pnl: Option<Decimal>,
  /// Cumulative realized profit and loss in quote currency.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  realized_pnl: Option<Decimal>,
  /// Cumulative funding paid/received for this position.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cumulative_funding: Option<Decimal>,
  /// Allocated margin for isolated positions.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  margin: Option<Decimal>,
  /// Effective leverage ratio.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  leverage: Option<Decimal>,
}

/// Collateral balance entry inside a [`TraderSubaccount`] or [`TraderState`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderSubaccount {
  /// Trader PDA index (`0` default).
  trader_pda_index: TraderPdaIndex,
  /// Subaccount index (`0` for cross-margin; non-zero for isolated subaccounts).
  subaccount_index: SubaccountIndex,
  /// Margin mode (`"cross"` or `"isolated"`).
  margin_mode: MarginMode,
  /// Total account equity in quote currency.
  equity: Decimal,
  /// Available withdrawable / free margin in quote currency.
  free_collateral: Decimal,
  /// Initial margin required by open positions and resting orders.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  initial_margin_requirement: Option<Decimal>,
  /// Maintenance margin required to avoid liquidation.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  maintenance_margin_requirement: Option<Decimal>,
  /// Active perpetual positions held in this subaccount.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  positions: ThinVec<Position>,
}

/// Complete trader state view returned by `GET /v1/view/trader/{pubkey}` and
/// `GET /v1/trader/state/{authority_pubkey}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderState {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// On-chain `Trader` PDA account address.
  trader_pubkey: Pubkey,
  /// Trader PDA index.
  trader_pda_index: TraderPdaIndex,
  /// Optional Solana slot at which this state was read.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Aggregate account equity across collateral assets.
  equity: Decimal,
  /// Total USDC / quote collateral balance.
  collateral_balance: Decimal,
  /// Free margin available for new orders or withdrawal.
  free_collateral: Decimal,
  /// Optional aggregate unrealized PnL.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  unrealized_pnl: Option<Decimal>,
  /// Optional margin ratio / health metric.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  margin_ratio: Option<Decimal>,
  /// Active positions on the primary cross subaccount.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  positions: ThinVec<Position>,
  /// Cross and isolated subaccount summaries.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  subaccounts: ThinVec<TraderSubaccount>,
  /// Open resting orders.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  open_orders: ThinVec<OrderRecord>,
  /// Active conditional TP/SL orders.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_orders: ThinVec<ConditionalOrderRecord>,
  /// Active standalone stop-loss orders.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  stop_losses: ThinVec<StopLossRecord>,
}

/// Trader account capabilities and feature flags returned by `GET /v1/view/trader-capabilities`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderCapabilities {
  /// Trader wallet authority.
  authority: Pubkey,
  /// Whether the trader account is registered on-chain.
  registered: bool,
  /// Whether the trader is permitted to place orders.
  can_trade: bool,
  /// Whether the trader is permitted to withdraw collateral.
  can_withdraw: bool,
  /// Whether isolated subaccounts are enabled.
  #[cfg_attr(feature = "serde", serde(default))]
  isolated_subaccounts_enabled: bool,
  /// Optional Flight builder pubkey currently attached to this trader.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder: Option<Pubkey>,
}

/// Order record returned inside [`TraderState`] and [`OrderHistoryV2`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderRecord {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Exchange-assigned order sequence number.
  order_sequence_number: OrderSequenceNumber,
  /// Optional 128-bit client order identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
  /// Order side (`"bid"` or `"ask"`).
  side: Side,
  /// Order execution type (`"limit"`, `"market"`, `"postOnly"`, etc.).
  order_type: OrderType,
  /// Current lifecycle status (`"open"`, `"filled"`, `"cancelled"`, etc.).
  status: OrderStatus,
  /// Order limit price (optional for unpriced market orders).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price: Option<Decimal>,
  /// Original order size in base units.
  size: Decimal,
  /// Cumulative filled size in base units.
  filled_size: Decimal,
  /// Whether the order was marked reduce-only.
  #[cfg_attr(feature = "serde", serde(default))]
  reduce_only: bool,
  /// Optional subaccount index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subaccount_index: Option<SubaccountIndex>,
  /// Optional creation slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Creation timestamp in Unix milliseconds.
  created_at: TimestampMs,
  /// Optional last update timestamp in Unix milliseconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  updated_at: Option<TimestampMs>,
}

/// Paginated order history response returned by `GET /v1/users/{pubkey}/orders_v2` and
/// `GET /v1/traders/{pubkey}/orders_v2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderHistoryV2 {
  /// Matching order records for this page.
  #[view(get(const = false))]
  orders: ThinVec<OrderRecord>,
  /// Optional cursor pagination metadata.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pagination: Option<Pagination>,
}

/// Account trade fill record returned by `/v1/{users,traders}/{pubkey}/trades_v2` and
/// `/v1/trader/{authority}/trades-history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeRecord {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Side of the trader's fill (`"bid"` or `"ask"`).
  side: Side,
  /// Execution price.
  price: Decimal,
  /// Executed base size.
  size: Decimal,
  /// Protocol fee paid (negative for rebates).
  fee: Decimal,
  /// Optional Flight builder fee paid on this fill.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder_fee: Option<Decimal>,
  /// Optional realized PnL settled by this fill.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  realized_pnl: Option<Decimal>,
  /// Whether the trader acted as maker (`true`) or taker (`false`).
  is_maker: bool,
  /// Optional Solana slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Optional Solana transaction signature.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
  /// Fill timestamp in Unix milliseconds.
  timestamp: TimestampMs,
}

/// Collateral ledger entry returned by `/v1/trader/{authority}/collateral-history-v2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralHistoryEntry {
  /// Event category (`deposit`, `withdraw`, `transfer`, `swap`, `funding`, `fee`, etc.).
  kind: CollateralEventKind,
  /// Collateral asset ticker (for example, `"USDC"`, `"SOL"`).
  asset: AssetSymbol,
  /// Optional collateral asset index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  asset_index: Option<CollateralAssetIndex>,
  /// Signed amount delta in asset units.
  amount: Decimal,
  /// Optional resulting balance after this event.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  balance_after: Option<Decimal>,
  /// Optional Solana slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot: Option<SlotU64>,
  /// Optional Solana transaction signature.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
  /// Event timestamp in Unix milliseconds.
  timestamp: TimestampMs,
}

/// Aggregate deposit/withdrawal/transfer totals returned by `/v1/users/{pubkey}/collateral-totals`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralTotals {
  /// Cumulative deposits in quote currency.
  total_deposits: Decimal,
  /// Cumulative withdrawals in quote currency.
  total_withdrawals: Decimal,
  /// Net deposits minus withdrawals.
  net_deposits: Decimal,
}

/// Forced liquidation record returned by `/v1/users/{pubkey}/liquidation-history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationRecord {
  /// Liquidated market ticker symbol.
  symbol: MarketSymbol,
  /// Position side that was liquidated.
  side: PositionSide,
  /// Liquidated base size.
  size: Decimal,
  /// Liquidation execution price.
  price: Decimal,
  /// Liquidation penalty / fee charged.
  fee: Decimal,
  /// Solana slot of the liquidation.
  slot: SlotU64,
  /// Optional Solana transaction signature.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
  /// Liquidation timestamp in Unix milliseconds.
  timestamp: TimestampMs,
}

/// Funding payment history entry returned by `/v1/trader/{authority}/funding-history` and
/// `/v1/users/{pubkey}/funding-hourly`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingHistoryEntry {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Signed funding payment in quote currency (positive = received, negative = paid).
  payment: Decimal,
  /// Applied funding rate for the interval.
  funding_rate: Decimal,
  /// Position size at the funding snapshot.
  position_size: Decimal,
  /// Funding settlement timestamp in Unix milliseconds.
  timestamp: TimestampMs,
}

/// Conditional take-profit or stop-loss order record.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ConditionalOrderRecord {
  /// Conditional order sequence identifier.
  order_sequence_number: OrderSequenceNumber,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Conditional order kind (`"takeProfit"` or `"stopLoss"`).
  kind: ConditionalOrderKind,
  /// Order side executed upon trigger (`"bid"` or `"ask"`).
  side: Side,
  /// Reference price source (`"mark"`, `"index"`, or `"last"`).
  trigger_price_kind: TriggerPriceKind,
  /// Trigger activation price.
  trigger_price: Decimal,
  /// Optional limit execution price upon trigger (`None` for market execution).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  limit_price: Option<Decimal>,
  /// Optional explicit base size (`None` closes full position).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size: Option<Decimal>,
  /// Current conditional order lifecycle status.
  status: OrderStatus,
  /// Whether this conditional order is attached to a parent resting order.
  #[cfg_attr(feature = "serde", serde(default))]
  is_attached: bool,
  /// Optional parent order sequence number when attached.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  parent_order_sequence_number: Option<OrderSequenceNumber>,
  /// Optional client order identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
}

/// Standalone stop-loss record stored in a trader's `StopLosses` account.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StopLossRecord {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Stop-loss sequence identifier.
  order_sequence_number: OrderSequenceNumber,
  /// Order side executed when triggered.
  side: Side,
  /// Stop trigger price.
  trigger_price: Decimal,
  /// Optional worst-acceptable limit execution price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  limit_price: Option<Decimal>,
  /// Optional base quantity to close (`None` closes entire position).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size: Option<Decimal>,
  /// Current stop-loss status.
  status: OrderStatus,
}

/// Flicker on-chain TWAP order record returned by `GET /v1/trader/{authority}/twap` and WS `twap`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapOrderRecord {
  /// On-chain Flicker TWAP account address.
  twap_account: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Execution side (`"bid"` or `"ask"`).
  side: Side,
  /// Total target base quantity across all slices.
  total_size: Decimal,
  /// Cumulative filled base quantity so far.
  filled_size: Decimal,
  /// Total scheduled duration in seconds.
  duration_secs: u64,
  /// Minimum interval between consecutive slices in seconds.
  interval_secs: u64,
  /// Optional limit price bound.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  limit_price: Option<Decimal>,
  /// Whether the TWAP order is reduce-only.
  #[cfg_attr(feature = "serde", serde(default))]
  reduce_only: bool,
  /// Current lifecycle status.
  status: OrderStatus,
  /// Start timestamp in Unix seconds.
  started_at: TimestampSec,
  /// Scheduled end timestamp in Unix seconds.
  ends_at: TimestampSec,
}

/// Position lifecycle event returned by `GET /positions/{position_id}/events`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionEvent {
  /// Position identifier.
  position_id: PositionId,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Event label (for example, `"open"`, `"increase"`, `"decrease"`, `"close"`, `"liquidate"`).
  #[view(get(const = false))]
  event_type: Utf8Bytes,
  /// Size change in base units.
  size_delta: Decimal,
  /// Execution price for this event.
  price: Decimal,
  /// Realized PnL delta from this event.
  realized_pnl: Decimal,
  /// Event timestamp in Unix milliseconds.
  timestamp: TimestampMs,
}

/// Time-series point returned by `GET /positions/{position_id}/series` and `GET /position-series`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionSeriesPoint {
  /// Sample timestamp in Unix milliseconds.
  timestamp: TimestampMs,
  /// Position size at `timestamp`.
  size: Decimal,
  /// Mark price at `timestamp`.
  mark_price: Decimal,
  /// Unrealized PnL at `timestamp`.
  unrealized_pnl: Decimal,
}

/// Aggregate trader PnL summary returned by `GET /v1/traders/{pubkey}/pnl` and `GET /pnl`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PnlSummary {
  /// Realized profit and loss over the requested window.
  realized_pnl: Decimal,
  /// Unrealized profit and loss on open positions.
  unrealized_pnl: Decimal,
  /// Total profit and loss (`realized + unrealized`).
  total_pnl: Decimal,
  /// Cumulative trading fees paid.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total_fees: Option<Decimal>,
  /// Cumulative funding paid/received.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total_funding: Option<Decimal>,
}

/// Per-market PnL breakdown returned by `GET /v1/traders/{pubkey}/pnl/markets`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketPnl {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Realized profit and loss in this market.
  realized_pnl: Decimal,
  /// Unrealized profit and loss in this market.
  unrealized_pnl: Decimal,
  /// Cumulative fees in this market.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fees: Option<Decimal>,
  /// Cumulative funding in this market.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding: Option<Decimal>,
}

/// Historical portfolio equity point returned by `GET /v1/traders/{pubkey}/portfolio-values`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PortfolioValuePoint {
  /// Sample timestamp in Unix milliseconds.
  timestamp: TimestampMs,
  /// Total portfolio equity at `timestamp`.
  equity: Decimal,
  /// Optional cumulative PnL at `timestamp`.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cumulative_pnl: Option<Decimal>,
}

/// Authenticated trader notification returned by `GET /v1/traders/{pubkey}/notifications`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Notification {
  /// Notification identifier.
  #[view(get(const = false))]
  id: Utf8Bytes,
  /// Notification category (for example, `"fill"`, `"liquidation"`, `"funding"`).
  #[view(get(const = false))]
  category: Utf8Bytes,
  /// Human-readable notification title.
  #[view(get(const = false))]
  title: Utf8Bytes,
  /// Human-readable notification body.
  #[view(get(const = false))]
  body: Utf8Bytes,
  /// Whether the notification has been acknowledged.
  acknowledged: bool,
  /// Creation timestamp in Unix milliseconds.
  created_at: TimestampMs,
}

/// Request payload for `POST /v1/traders/{pubkey}/notifications/ack/{up-to,notifications}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NotificationsAckRequest {
  /// Specific notification IDs to acknowledge (`ack/notifications`).
  #[view(default, get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "ThinVec::is_empty")
  )]
  notification_ids: ThinVec<Utf8Bytes>,
  /// Acknowledge all notifications created at or before this timestamp (`ack/up-to`).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  up_to_timestamp: Option<TimestampMs>,
}
