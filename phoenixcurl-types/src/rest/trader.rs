//! Trader views, state snapshots/deltas, capabilities, subaccounts, positions, PnL, portfolio
//! values, order/trade/collateral/funding/liquidation history, TWAP snapshots, and notifications.

// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::collections::BTreeMap;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Decimal, SlotU64, TimestampMs, TimestampSec, UiValue},
  enums::{
    CollateralEventKind, ConditionalOrderKind, LiquidationKind, LiquidationRole, LiquidationType,
    LiquidityRole, OrderStatus, PositionCloseReason, PositionEventKind, PositionSeriesResolution,
    PositionSide, PositionStatus, PositionTradeAction, RiskState, RiskTier, Side, TradeType,
    TraderActivityState, TraderStateRowChangeKind, TriggerPriceKind,
  },
  ids::{
    AssetId, AssetSymbol, ClientOrderId, CollateralAssetIndex, MarketSymbol, OrderSequenceNumber,
    PositionId, SubaccountIndex, TraderPdaIndex,
  },
  solana::{Pubkey, Signature},
};

// ============================================================================
// Capabilities
// ============================================================================

/// Access level for a single trader capability action.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CapabilityAccess {
  /// Whether the action can execute immediately without cold activation.
  #[cfg_attr(feature = "serde", serde(default))]
  immediate: bool,
  /// Whether the action is permitted via cold-account activation.
  #[cfg_attr(feature = "serde", serde(default))]
  via_cold_activation: bool,
}

/// Derived action-level trader capability matrix.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderCapabilitiesView {
  /// Capability to place resting limit orders.
  place_limit_order: CapabilityAccess,
  /// Capability to submit market / IOC / FOK orders.
  place_market_order: CapabilityAccess,
  /// Capability to execute risk-increasing trades.
  risk_increasing_trade: CapabilityAccess,
  /// Capability to execute risk-reducing trades.
  risk_reducing_trade: CapabilityAccess,
  /// Capability to deposit collateral.
  deposit_collateral: CapabilityAccess,
  /// Capability to withdraw collateral.
  withdraw_collateral: CapabilityAccess,
}

/// Trader capability bitmask paired with derived activity state and action access levels.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateCapabilities {
  /// Raw capability bitmask integer.
  flags: u16,
  /// Derived high-level trader activity state (`"active"`, `"cold"`, `"reduceOnly"`, etc.).
  state: TraderActivityState,
  /// Derived per-action access levels.
  capabilities: TraderCapabilitiesView,
}

/// Static capability descriptor entry returned inside [`TraderCapabilities`]
/// (`GET /v1/view/trader-capabilities`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderCapabilityDescriptor {
  /// Stable camelCase capability key.
  #[view(get(const = false))]
  key: Utf8Bytes,
  /// Human-readable display label.
  #[view(get(const = false))]
  display_name: Utf8Bytes,
  /// Human-readable explanation of the capability.
  #[view(get(const = false))]
  description: Utf8Bytes,
  /// Whether this capability key is deprecated.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  deprecated: Option<bool>,
}

/// Capability metadata catalog returned by `GET /v1/view/trader-capabilities`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderCapabilities {
  /// Supported trader capability descriptors.
  #[view(get(const = false))]
  capabilities: ThinVec<TraderCapabilityDescriptor>,
}

// ============================================================================
// Trader View (`GET /v1/view/trader/{pubkey}`)
// ============================================================================

/// Open position entry inside [`TraderView`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderPositionView {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Signed position size in base units (negative for short).
  position_size: UiValue,
  /// Virtual quote position value.
  virtual_quote_position: UiValue,
  /// Average entry price.
  entry_price: UiValue,
  /// Current unrealized PnL.
  unrealized_pnl: UiValue,
  /// Risk-discounted unrealized PnL.
  discounted_unrealized_pnl: UiValue,
  /// Position-only initial margin requirement.
  position_initial_margin: UiValue,
  /// Total initial margin requirement (position plus resting orders).
  initial_margin: UiValue,
  /// Maintenance margin requirement.
  maintenance_margin: UiValue,
  /// Backstop liquidation margin threshold.
  backstop_margin: UiValue,
  /// Initial margin reserved by resting limit orders.
  limit_order_margin: UiValue,
  /// Signed notional position value.
  position_value: UiValue,
  /// Unsettled funding owed to or by this position.
  unsettled_funding: UiValue,
  /// Cumulative settled funding.
  accumulated_funding: UiValue,
  /// Estimated liquidation price.
  liquidation_price: UiValue,
  /// Optional nearest take-profit trigger price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  take_profit_price: Option<UiValue>,
  /// Optional nearest stop-loss trigger price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stop_loss_price: Option<UiValue>,
}

/// Resting limit order entry inside [`TraderView::limit_orders`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderLimitOrder {
  /// Limit order price.
  price: UiValue,
  /// Order side (`"bid"` or `"ask"`).
  side: Side,
  /// Exchange-assigned order sequence number string.
  #[view(get(const = false))]
  order_sequence_number: Utf8Bytes,
  /// Original order size.
  initial_trade_size: UiValue,
  /// Remaining resting size.
  trade_size_remaining: UiValue,
  /// Margin requirement reserved by this order.
  margin_requirement: UiValue,
  /// Margin factor applied to this order.
  margin_factor: UiValue,
  /// Whether the order is reduce-only.
  is_reduce_only: bool,
  /// Whether the order originated from a stop-loss trigger.
  #[cfg_attr(feature = "serde", serde(default))]
  is_stop_loss: bool,
  /// Optional client-assigned scale order set identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  scale_set_id: Option<u8>,
}

/// Spot multi-collateral balance valued for margin inside [`TraderView`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotCollateralBalanceView {
  /// On-chain collateral asset index key.
  asset_index: CollateralAssetIndex,
  /// Collateral asset symbol (for example, `"SOL"`).
  symbol: AssetSymbol,
  /// Balance in the asset's own units.
  balance: UiValue,
  /// Undiscounted USD notional value.
  notional: UiValue,
  /// Margin-haircut discounted collateral contribution.
  discounted: UiValue,
  /// Maximum currently withdrawable balance in the asset's own units.
  withdrawable: UiValue,
}

/// Complete trader account margin view returned by `GET /v1/view/trader/{pubkey}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderView {
  /// Raw trader capability flags bitmask.
  flags: u16,
  /// Derived high-level trader activity state.
  state: TraderActivityState,
  /// Derived per-action capability matrix.
  capabilities: TraderCapabilitiesView,
  /// Solana slot of the state snapshot.
  #[cfg_attr(feature = "serde", serde(default))]
  slot: SlotU64,
  /// Intra-slot sequence index.
  #[cfg_attr(feature = "serde", serde(default))]
  slot_index: u32,
  /// On-chain `Trader` PDA account public key.
  trader_key: Pubkey,
  /// Trader PDA derivation index.
  trader_pda_index: TraderPdaIndex,
  /// Subaccount index (`0` for cross-margin).
  trader_subaccount_index: SubaccountIndex,
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Quote collateral balance.
  collateral_balance: UiValue,
  /// Spot multi-collateral balances valued for margin.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  spot_collaterals: ThinVec<SpotCollateralBalanceView>,
  /// Effective collateral used for margin risk checks.
  effective_collateral: UiValue,
  /// Effective quote collateral used for withdrawal checks.
  effective_collateral_for_withdrawals: UiValue,
  /// Maximum quote collateral currently withdrawable.
  #[cfg_attr(feature = "serde", serde(default))]
  withdrawable_quote_collateral: UiValue,
  /// Remaining locked-deposit reserve in quote units.
  #[cfg_attr(feature = "serde", serde(default))]
  locked_deposit_remaining: UiValue,
  /// Total unrealized PnL.
  unrealized_pnl: UiValue,
  /// Discounted unrealized PnL used in risk checks.
  discounted_unrealized_pnl: UiValue,
  /// Unsettled funding owed to or by the trader.
  unsettled_funding_owed: UiValue,
  /// Cumulative settled funding.
  accumulated_funding: UiValue,
  /// Current total portfolio value.
  portfolio_value: UiValue,
  /// Required maintenance margin.
  maintenance_margin: UiValue,
  /// Cancel-order margin threshold.
  cancel_margin: UiValue,
  /// Required initial margin.
  initial_margin: UiValue,
  /// Initial margin used for withdrawal checks.
  initial_margin_for_withdrawals: UiValue,
  /// Current margin health state.
  risk_state: RiskState,
  /// Current liquidation risk tier.
  risk_tier: RiskTier,
  /// Open perpetual positions.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  positions: ThinVec<TraderPositionView>,
  /// Open resting limit orders grouped by market symbol.
  #[cfg_attr(feature = "serde", serde(default))]
  limit_orders: BTreeMap<MarketSymbol, ThinVec<TraderLimitOrder>>,
  /// Maker fee override multiplier (`1.0` = default).
  maker_fee_override_multiplier: Decimal,
  /// Taker fee override multiplier (`1.0` = default).
  taker_fee_override_multiplier: Decimal,
  /// Maximum simultaneous positions supported by the account allocation.
  max_positions: u64,
  /// Solana slot of the most recent collateral deposit.
  last_deposit_slot: SlotU64,
  /// Whether this trader currently resides in the active-trader buffer.
  is_in_active_traders: bool,
  /// Number of markets in which this trader has registered Spline liquidity.
  #[cfg_attr(feature = "serde", serde(default))]
  num_markets_with_splines: u16,
}

// ============================================================================
// Trader State Snapshot & Deltas (`GET /v1/trader/state/{authority}`, WS `traderState`)
// ============================================================================

/// Raw spot collateral balance row inside [`TraderSubaccount`] and [`TraderStateSubaccountDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateSpotCollateral {
  /// On-chain collateral asset index.
  asset_index: CollateralAssetIndex,
  /// Collateral asset symbol.
  symbol: AssetSymbol,
  /// Native-unit balance as a decimal integer string.
  #[view(get(const = false))]
  balance: Utf8Bytes,
  /// Native-unit decimals of the asset.
  decimals: u8,
  /// Optional effective per-trader cap in native units.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_balance: Option<Utf8Bytes>,
}

/// Active locked-deposit reserve entry in quote lots.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateLockedDeposit {
  /// Original locked grant amount in quote lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  locked_quote_lots: u64,
  /// Consumed portion in quote lots.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  consumed_quote_lots: u64,
}

/// Quote-lot amount payload carried by [`TraderStateEscrowAction::Cash`] and
/// [`TraderStateEscrowAction::LockedDeposit`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateEscrowAmount {
  /// Raw quote-lot amount.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  amount: u64,
}

/// Single action carried by a pending [`TraderStateEscrowRequest`], discriminated by `"kind"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum TraderStateEscrowAction {
  /// No-op action (`kind: "noop"`).
  Noop,
  /// Direct quote-collateral credit (`kind: "cash"`).
  Cash(TraderStateEscrowAmount),
  /// Locked-deposit credit (`kind: "lockedDeposit"`).
  LockedDeposit(TraderStateEscrowAmount),
  /// Unrecognized escrow action kind (rejected under `strict-serde`).
  Other(Utf8Bytes),
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use std::vec::Vec;

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor, value::MapAccessDeserializer},
    ser::SerializeMap,
  };

  use crate::{error::Empty, utils::serde::BufferedValue};

  #[cfg(feature = "strict-serde")]
  const ESCROW_ACTION_KINDS: &[&str] = &["noop", "cash", "lockedDeposit"];

  struct U64AsStr(u64);

  impl Serialize for U64AsStr {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      crate::utils::serde::serialize_display_str::<24, _, _>(&self.0, serializer)
    }
  }

  impl Serialize for TraderStateEscrowAction {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(None)?;
      match self {
        Self::Noop => {
          map.serialize_entry("kind", "noop")?;
        }
        Self::Cash(v) => {
          map.serialize_entry("kind", "cash")?;
          map.serialize_entry("amount", &U64AsStr(v.amount()))?;
        }
        Self::LockedDeposit(v) => {
          map.serialize_entry("kind", "lockedDeposit")?;
          map.serialize_entry("amount", &U64AsStr(v.amount()))?;
        }
        Self::Other(k) => {
          map.serialize_entry("kind", k)?;
        }
      }
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for TraderStateEscrowAction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct ActionVisitor;

      impl<'de> Visitor<'de> for ActionVisitor {
        type Value = TraderStateEscrowAction;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a trader escrow action tagged by `kind`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("kind"));
          };
          if first_key.as_str() == "kind" {
            let kind: Utf8Bytes = map.next_value()?;
            let de = MapAccessDeserializer::new(map);
            return match kind.as_str() {
              "noop" => {
                let _: Empty = Empty::deserialize(de)?;
                Ok(TraderStateEscrowAction::Noop)
              }
              "cash" => TraderStateEscrowAmount::deserialize(de).map(TraderStateEscrowAction::Cash),
              "lockedDeposit" => {
                TraderStateEscrowAmount::deserialize(de).map(TraderStateEscrowAction::LockedDeposit)
              }
              _ => {
                #[cfg(feature = "strict-serde")]
                {
                  let _ = de;
                  Err(A::Error::unknown_variant(
                    kind.as_str(),
                    ESCROW_ACTION_KINDS,
                  ))
                }
                #[cfg(not(feature = "strict-serde"))]
                {
                  let _ = IgnoredAny::deserialize(de)?;
                  Ok(TraderStateEscrowAction::Other(kind))
                }
              }
            };
          }

          let mut kind: Option<Utf8Bytes> = None;
          let mut rest = Vec::with_capacity(4);
          let first_val: BufferedValue = map.next_value()?;
          rest.push((BufferedValue::Str(first_key.into_string()), first_val));
          while let Some(k) = map.next_key::<Utf8Bytes>()? {
            if k.as_str() == "kind" {
              if kind.is_some() {
                return Err(A::Error::duplicate_field("kind"));
              }
              kind = Some(map.next_value()?);
            } else {
              let v: BufferedValue = map.next_value()?;
              rest.push((BufferedValue::Str(k.into_string()), v));
            }
          }
          let kind = kind.ok_or_else(|| A::Error::missing_field("kind"))?;
          let buffered = BufferedValue::Map(rest);
          match kind.as_str() {
            "noop" => {
              let _: Empty = buffered.deserialize_into()?;
              Ok(TraderStateEscrowAction::Noop)
            }
            "cash" => Ok(TraderStateEscrowAction::Cash(buffered.deserialize_into()?)),
            "lockedDeposit" => Ok(TraderStateEscrowAction::LockedDeposit(
              buffered.deserialize_into()?,
            )),
            _ => {
              #[cfg(feature = "strict-serde")]
              {
                let _ = buffered;
                Err(A::Error::unknown_variant(
                  kind.as_str(),
                  ESCROW_ACTION_KINDS,
                ))
              }
              #[cfg(not(feature = "strict-serde"))]
              {
                let _ = buffered;
                Ok(TraderStateEscrowAction::Other(kind))
              }
            }
          }
        }
      }

      deserializer.deserialize_map(ActionVisitor)
    }
  }
};

/// Pending escrow transfer request addressed to a trader subaccount.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateEscrowRequest {
  /// Escrow request sequence number.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  sequence_number: u64,
  /// Sender authority public key.
  sender_authority: Pubkey,
  /// Sender trader PDA index.
  sender_pda_index: TraderPdaIndex,
  /// Sender subaccount index.
  sender_subaccount_index: SubaccountIndex,
  /// Optional expiration offset in slots after `initial_slot`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  expiration_offset: Option<u32>,
  /// Slot at which the escrow request was created.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::u64_str_or_num"))]
  initial_slot: u64,
  /// Optional final slot at which the request can be accepted.
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::opt_u64_str_or_num"
    )
  )]
  expiration_slot: Option<u64>,
  /// Ordered actions applied upon acceptance.
  #[view(get(const = false))]
  actions: ThinVec<TraderStateEscrowAction>,
}

/// Withdrawal cooldown window for a trader subaccount.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CooldownStatus {
  /// Solana slot of the most recent collateral deposit.
  last_deposit_slot: SlotU64,
  /// Cooldown duration in Solana slots.
  cooldown_period_in_slots: u64,
}

/// HTTP-only per-position margin valuation inside [`TraderStateMargin`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStatePositionMargin {
  /// Signed notional position value.
  position_value: UiValue,
  /// Position-only initial margin requirement.
  position_initial_margin: UiValue,
  /// Total initial margin requirement.
  initial_margin: UiValue,
  /// Maintenance margin requirement.
  maintenance_margin: UiValue,
  /// Backstop liquidation margin threshold.
  backstop_margin: UiValue,
  /// Resting limit-order margin requirement.
  limit_order_margin: UiValue,
  /// Estimated liquidation price.
  liquidation_price: UiValue,
}

/// HTTP-only margin and risk valuation attached to [`TraderSubaccount`] on
/// `GET /v1/trader/state/{authority}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateMargin {
  /// Effective collateral used for margin checks.
  effective_collateral: UiValue,
  /// Quote-side effective collateral used for withdrawal checks.
  effective_collateral_for_withdrawals: UiValue,
  /// Maximum quote collateral currently withdrawable.
  withdrawable_quote_collateral: UiValue,
  /// Remaining locked-deposit reserve.
  locked_deposit_remaining: UiValue,
  /// Total unrealized PnL.
  unrealized_pnl: UiValue,
  /// Risk-discounted unrealized PnL.
  discounted_unrealized_pnl: UiValue,
  /// Unsettled funding owed.
  unsettled_funding_owed: UiValue,
  /// Cumulative settled funding.
  accumulated_funding: UiValue,
  /// Total subaccount portfolio value.
  portfolio_value: UiValue,
  /// Maintenance margin requirement.
  maintenance_margin: UiValue,
  /// Cancel-order margin threshold.
  cancel_margin: UiValue,
  /// Initial margin requirement.
  initial_margin: UiValue,
  /// Initial margin requirement for withdrawal checks.
  initial_margin_for_withdrawals: UiValue,
  /// Margin health classification.
  risk_state: RiskState,
  /// Liquidation risk tier.
  risk_tier: RiskTier,
  /// Per-market position margin valuations keyed by symbol.
  positions: BTreeMap<MarketSymbol, TraderStatePositionMargin>,
}

/// Base trigger specification inside trader-state snapshots and deltas.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateTrigger {
  /// Trigger price in ticks (decimal string).
  #[view(get(const = false))]
  trigger_price_ticks: Utf8Bytes,
  /// Execution price in ticks (decimal string).
  #[view(get(const = false))]
  execution_price_ticks: Utf8Bytes,
  /// Trigger execution side (`"bid"` or `"ask"`).
  side: Side,
  /// Trigger order kind label.
  #[view(get(const = false))]
  kind: Utf8Bytes,
}

/// Stop-loss trigger row scoped to a trader position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateStopLossTrigger {
  /// Stop-loss trigger identifier.
  #[view(get(const = false))]
  stop_loss_id: Utf8Bytes,
  /// Trigger parameters.
  trigger: TraderStateTrigger,
  /// Trigger status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
}

/// Take-profit trigger row scoped to a trader position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateTakeProfitTrigger {
  /// Take-profit trigger identifier.
  #[view(get(const = false))]
  take_profit_id: Utf8Bytes,
  /// Trigger parameters.
  trigger: TraderStateTrigger,
  /// Trigger status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
}

/// Conditional TP/SL trigger parameters (flat wire shape without `serde(flatten)`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateConditionalTrigger {
  /// Trigger price in ticks.
  #[view(get(const = false))]
  trigger_price_ticks: Utf8Bytes,
  /// Execution price in ticks.
  #[view(get(const = false))]
  execution_price_ticks: Utf8Bytes,
  /// Trigger execution side (`"bid"` or `"ask"`).
  side: Side,
  /// Trigger order kind label.
  #[view(get(const = false))]
  kind: Utf8Bytes,
  /// Optional parent resting order sequence number when attached.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  attached_order_sequence_number: Option<Utf8Bytes>,
  /// Maximum trigger size in base lots.
  #[view(get(const = false))]
  max_size_lots: Utf8Bytes,
  /// Remaining fillable trigger size in base lots.
  #[view(get(const = false))]
  fillable_size_lots: Utf8Bytes,
  /// Filled trigger size in base lots.
  #[view(get(const = false))]
  filled_size_lots: Utf8Bytes,
  /// Whether trigger sizing uses a percentage of position/margin.
  use_percent: bool,
  /// Percentage value when `use_percent` is `true`.
  percent: u8,
}

/// Conditional stop-loss trigger entry inside trader-state snapshots and deltas.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateConditionalStopLossTrigger {
  /// Conditional stop-loss trigger identifier.
  #[view(get(const = false))]
  conditional_stop_loss_id: Utf8Bytes,
  /// Trigger parameters and sizing metadata.
  trigger: TraderStateConditionalTrigger,
  /// Trigger status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
}

/// Conditional take-profit trigger entry inside trader-state snapshots and deltas.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateConditionalTakeProfitTrigger {
  /// Conditional take-profit trigger identifier.
  #[view(get(const = false))]
  conditional_take_profit_id: Utf8Bytes,
  /// Trigger parameters and sizing metadata.
  trigger: TraderStateConditionalTrigger,
  /// Trigger status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
}

/// Position snapshot entry inside [`TraderSubaccount::positions`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStatePositionSnapshot {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Position sequence number string.
  #[view(get(const = false))]
  position_sequence_number: Utf8Bytes,
  /// Signed base position lots string.
  #[view(get(const = false))]
  base_position_lots: Utf8Bytes,
  /// Entry price in ticks string.
  #[view(get(const = false))]
  entry_price_ticks: Utf8Bytes,
  /// Entry price in USD string.
  #[view(get(const = false))]
  entry_price_usd: Utf8Bytes,
  /// Virtual quote position lots string.
  #[view(get(const = false))]
  virtual_quote_position_lots: Utf8Bytes,
  /// Unsettled funding in quote lots string.
  #[view(get(const = false))]
  unsettled_funding_quote_lots: Utf8Bytes,
  /// Accumulated funding in quote lots string.
  #[view(get(const = false))]
  accumulated_funding_quote_lots: Utf8Bytes,
  /// Position-scoped take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  take_profit_triggers: ThinVec<TraderStateTakeProfitTrigger>,
  /// Position-scoped stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  stop_loss_triggers: ThinVec<TraderStateStopLossTrigger>,
  /// Position-scoped conditional take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_take_profit_triggers: ThinVec<TraderStateConditionalTakeProfitTrigger>,
  /// Position-scoped conditional stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_stop_loss_triggers: ThinVec<TraderStateConditionalStopLossTrigger>,
}

/// Position row payload inside [`TraderStatePositionDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStatePositionRow {
  /// Position sequence number string.
  #[view(get(const = false))]
  position_sequence_number: Utf8Bytes,
  /// Signed base position lots string.
  #[view(get(const = false))]
  base_position_lots: Utf8Bytes,
  /// Entry price in ticks string.
  #[view(get(const = false))]
  entry_price_ticks: Utf8Bytes,
  /// Entry price in USD string.
  #[view(get(const = false))]
  entry_price_usd: Utf8Bytes,
  /// Virtual quote position lots string.
  #[view(get(const = false))]
  virtual_quote_position_lots: Utf8Bytes,
  /// Unsettled funding in quote lots string.
  #[view(get(const = false))]
  unsettled_funding_quote_lots: Utf8Bytes,
  /// Accumulated funding in quote lots string.
  #[view(get(const = false))]
  accumulated_funding_quote_lots: Utf8Bytes,
  /// Position-scoped take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  take_profit_triggers: ThinVec<TraderStateTakeProfitTrigger>,
  /// Position-scoped stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  stop_loss_triggers: ThinVec<TraderStateStopLossTrigger>,
  /// Position-scoped conditional take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_take_profit_triggers: ThinVec<TraderStateConditionalTakeProfitTrigger>,
  /// Position-scoped conditional stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_stop_loss_triggers: ThinVec<TraderStateConditionalStopLossTrigger>,
}

/// Position delta entry inside [`TraderStateSubaccountDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStatePositionDelta {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Row change kind (`"updated"` or `"closed"`).
  change: TraderStateRowChangeKind,
  /// Updated position row (`None` when closed).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  position: Option<TraderStatePositionRow>,
}

/// Detailed resting order entry inside [`TraderStateLimitOrderGroup`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateMarketLimitOrderEvent {
  /// Optional row change kind on delta frames.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  change: Option<TraderStateRowChangeKind>,
  /// Exchange-assigned order sequence number string.
  #[view(get(const = false))]
  order_sequence_number: Utf8Bytes,
  /// Order side (`"bid"` or `"ask"`).
  side: Side,
  /// Order execution type label.
  #[view(get(const = false))]
  order_type: Utf8Bytes,
  /// Optional conditional order kind label.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  conditional_kind: Option<Utf8Bytes>,
  /// Limit price in ticks string.
  #[view(get(const = false))]
  price_ticks: Utf8Bytes,
  /// Limit price in USD string.
  #[view(get(const = false))]
  price_usd: Utf8Bytes,
  /// Remaining resting size in base lots string.
  #[view(get(const = false))]
  size_remaining_lots: Utf8Bytes,
  /// Original order size in base lots string.
  #[view(get(const = false))]
  initial_size_lots: Utf8Bytes,
  /// Whether the order is reduce-only.
  reduce_only: bool,
  /// Whether the order originated from a stop-loss trigger.
  #[cfg_attr(feature = "serde", serde(default))]
  is_stop_loss: bool,
  /// Optional scale-order set identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  scale_set_id: Option<u8>,
  /// Order status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
}

/// Market-grouped limit order entries inside [`TraderSubaccount`] and
/// [`TraderStateSubaccountDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateLimitOrderGroup {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Resting limit orders for `symbol`.
  #[view(get(const = false))]
  orders: ThinVec<TraderStateMarketLimitOrderEvent>,
}

/// Spline tick region inside [`TraderStateSplineSnapshot`] and [`TraderStateSplineRow`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateTickRegion {
  /// Region start price in ticks string.
  #[view(get(const = false))]
  start_price_ticks: Utf8Bytes,
  /// Region end price in ticks string.
  #[view(get(const = false))]
  end_price_ticks: Utf8Bytes,
  /// Density in base lots per tick string.
  #[view(get(const = false))]
  density_lots_per_tick: Utf8Bytes,
  /// Total size in base lots string.
  #[view(get(const = false))]
  total_size_lots: Utf8Bytes,
  /// Filled size in base lots string.
  #[view(get(const = false))]
  filled_size_lots: Utf8Bytes,
}

/// Spline snapshot entry inside [`TraderSubaccount::splines`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateSplineSnapshot {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Spline reference midpoint in ticks string.
  #[view(get(const = false))]
  mid_price_ticks: Utf8Bytes,
  /// Cumulative filled bid lots string.
  #[view(get(const = false))]
  bid_filled_amount_lots: Utf8Bytes,
  /// Cumulative filled ask lots string.
  #[view(get(const = false))]
  ask_filled_amount_lots: Utf8Bytes,
  /// Bid-side liquidity tick regions.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  bid_regions: ThinVec<TraderStateTickRegion>,
  /// Ask-side liquidity tick regions.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  ask_regions: ThinVec<TraderStateTickRegion>,
}

/// Spline row payload inside [`TraderStateSplineDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateSplineRow {
  /// Spline reference midpoint in ticks string.
  #[view(get(const = false))]
  mid_price_ticks: Utf8Bytes,
  /// Cumulative filled bid lots string.
  #[view(get(const = false))]
  bid_filled_amount_lots: Utf8Bytes,
  /// Cumulative filled ask lots string.
  #[view(get(const = false))]
  ask_filled_amount_lots: Utf8Bytes,
  /// Bid-side liquidity tick regions.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  bid_regions: ThinVec<TraderStateTickRegion>,
  /// Ask-side liquidity tick regions.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  ask_regions: ThinVec<TraderStateTickRegion>,
}

/// Spline delta entry inside [`TraderStateSubaccountDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateSplineDelta {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Row change kind (`"updated"` or `"closed"`).
  change: TraderStateRowChangeKind,
  /// Updated spline row (`None` when closed).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spline: Option<TraderStateSplineRow>,
}

/// Trigger snapshot group inside [`TraderSubaccount::triggers`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateTriggerSnapshot {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  take_profit_triggers: ThinVec<TraderStateTakeProfitTrigger>,
  /// Stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  stop_loss_triggers: ThinVec<TraderStateStopLossTrigger>,
  /// Conditional take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_take_profit_triggers: ThinVec<TraderStateConditionalTakeProfitTrigger>,
  /// Conditional stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_stop_loss_triggers: ThinVec<TraderStateConditionalStopLossTrigger>,
}

/// Trigger row payload inside [`TraderStateTriggerDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateTriggerRow {
  /// Take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  take_profit_triggers: ThinVec<TraderStateTakeProfitTrigger>,
  /// Stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  stop_loss_triggers: ThinVec<TraderStateStopLossTrigger>,
  /// Conditional take-profit triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_take_profit_triggers: ThinVec<TraderStateConditionalTakeProfitTrigger>,
  /// Conditional stop-loss triggers.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  conditional_stop_loss_triggers: ThinVec<TraderStateConditionalStopLossTrigger>,
}

/// Trigger delta entry inside [`TraderStateSubaccountDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateTriggerDelta {
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Row change kind (`"updated"` or `"closed"`).
  change: TraderStateRowChangeKind,
  /// Updated trigger row (`None` when closed).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  triggers: Option<TraderStateTriggerRow>,
}

/// Real-time trade history delta row embedded on WebSocket `traderState` deltas.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeHistoryDelta {
  /// Solana transaction signature.
  signature: Signature,
  /// Optional deterministic UUID v3 fill identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fill_id: Option<Utf8Bytes>,
  /// Optional parent TWAP identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  parent_twap_id: Option<Utf8Bytes>,
  /// Execution timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Solana slot.
  slot: i64,
  /// Intra-slot index.
  slot_index: i32,
  /// Instruction index within the transaction.
  instruction_index: i32,
  /// Event index within the instruction.
  event_index: i32,
  /// Market ticker symbol.
  market: MarketSymbol,
  /// Emitting instruction name.
  #[view(get(const = false))]
  instruction_type: Utf8Bytes,
  /// Trade execution type string.
  #[view(get(const = false))]
  trade_type: Utf8Bytes,
  /// Signed base quantity before the trade.
  base_qty_before: Decimal,
  /// Signed base quantity after the trade.
  base_qty_after: Decimal,
  /// Signed or unsigned fill size.
  size: Decimal,
  /// Liquidity role string (`"maker"` or `"taker"`).
  #[view(get(const = false))]
  liquidity: Utf8Bytes,
  /// Execution price.
  price: Decimal,
  /// Trading fee paid.
  fee: Decimal,
  /// Realized PnL from this fill.
  realized_pnl: Decimal,
}

/// Real-time order history delta row embedded on WebSocket `traderState` deltas.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderHistoryDelta {
  /// Optional parent order identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  parent_order_id: Option<Utf8Bytes>,
  /// Optional parent order type.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  parent_order_type: Option<Utf8Bytes>,
  /// Timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Solana slot.
  slot: SlotU64,
  /// Intra-slot index.
  slot_index: u32,
  /// Instruction index.
  instruction_index: u32,
  /// Event index.
  event_index: u32,
  /// Market ticker symbol.
  market: MarketSymbol,
  /// Emitting instruction name.
  #[view(get(const = false))]
  instruction_type: Utf8Bytes,
  /// Order execution type string.
  #[view(get(const = false))]
  order_type: Utf8Bytes,
  /// Order status string.
  #[view(get(const = false))]
  status: Utf8Bytes,
  /// Order size.
  size: Decimal,
  /// Order price.
  price: Decimal,
  /// Filled size.
  filled_size: Decimal,
}

/// Subaccount snapshot inside [`TraderState`] (`GET /v1/trader/state/{authority}` and WS
/// `traderState` snapshots).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderSubaccount {
  /// Subaccount index (`0` for cross-margin; non-zero for isolated subaccounts).
  subaccount_index: SubaccountIndex,
  /// Monotonic per-subaccount sequence number.
  sequence: u64,
  /// Raw quote collateral balance in quote lots (decimal string).
  #[view(get(const = false))]
  collateral: Utf8Bytes,
  /// Raw spot multi-collateral balances.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  spot_collaterals: ThinVec<TraderStateSpotCollateral>,
  /// Optional locked-deposit reserve entry.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  locked_deposit: Option<TraderStateLockedDeposit>,
  /// Pending escrow requests addressed to this subaccount.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  escrow_requests: ThinVec<TraderStateEscrowRequest>,
  /// Optional subaccount-specific capabilities.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  capabilities: Option<TraderStateCapabilities>,
  /// Optional withdrawal cooldown status.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cooldown_status: Option<CooldownStatus>,
  /// Active perpetual positions held in this subaccount.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  positions: ThinVec<TraderStatePositionSnapshot>,
  /// Resting limit orders grouped by market symbol.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  orders: ThinVec<TraderStateLimitOrderGroup>,
  /// Active Spline liquidity allocations.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  splines: ThinVec<TraderStateSplineSnapshot>,
  /// Active TP/SL triggers grouped by market symbol.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  triggers: ThinVec<TraderStateTriggerSnapshot>,
  /// HTTP-only margin and risk valuation (`None` on WebSocket snapshots).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  margin: Option<TraderStateMargin>,
  /// HTTP-only stable error code (for example, `"margin_unavailable"`) if margin failed.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  margin_error: Option<Utf8Bytes>,
}

/// Complete trader-state snapshot payload covering all subaccounts of one trader PDA.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderState {
  /// Snapshot schema version.
  version: u32,
  /// Trader capability flags and derived action access.
  capabilities: TraderStateCapabilities,
  /// Maker fee override multiplier.
  maker_fee_override_multiplier: Decimal,
  /// Taker fee override multiplier.
  taker_fee_override_multiplier: Decimal,
  /// Cross and isolated subaccount snapshots.
  #[view(get(const = false))]
  subaccounts: ThinVec<TraderSubaccount>,
}

/// REST response envelope returned by `GET /v1/trader/state/{authority_pubkey}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateSnapshotResponse {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Trader PDA derivation index.
  trader_pda_index: TraderPdaIndex,
  /// Solana slot of the snapshot.
  slot: SlotU64,
  /// Intra-slot sequence index.
  slot_index: u32,
  /// Full trader-state snapshot across all subaccounts.
  snapshot: TraderState,
}

/// Row-level delta batch for one subaccount inside [`TraderStateDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateSubaccountDelta {
  /// Subaccount index.
  subaccount_index: SubaccountIndex,
  /// Monotonic subaccount sequence number.
  sequence: u64,
  /// Full current quote collateral balance in quote lots.
  #[view(get(const = false))]
  collateral: Utf8Bytes,
  /// Full current spot multi-collateral balances.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  spot_collaterals: ThinVec<TraderStateSpotCollateral>,
  /// Optional current locked-deposit entry.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  locked_deposit: Option<TraderStateLockedDeposit>,
  /// Optional updated set of pending escrow requests.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  escrow_requests: Option<ThinVec<TraderStateEscrowRequest>>,
  /// Optional updated capability flags.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  capabilities: Option<TraderStateCapabilities>,
  /// Optional updated withdrawal cooldown status.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cooldown_status: Option<CooldownStatus>,
  /// Updated or closed positions.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  positions: ThinVec<TraderStatePositionDelta>,
  /// Updated or closed limit order groups.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  orders: ThinVec<TraderStateLimitOrderGroup>,
  /// Updated or closed Spline allocations.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  splines: ThinVec<TraderStateSplineDelta>,
  /// Updated or closed trigger groups.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  triggers: ThinVec<TraderStateTriggerDelta>,
  /// Newly emitted trade history rows.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  trade_history: ThinVec<TradeHistoryDelta>,
  /// Newly emitted order history rows.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  order_history: ThinVec<OrderHistoryDelta>,
}

/// Delta payload inside WebSocket `traderState` delta frames (`messageType: "delta"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TraderStateDelta {
  /// Subaccount delta entries.
  #[view(get(const = false))]
  deltas: ThinVec<TraderStateSubaccountDelta>,
}

// ============================================================================
// Position History (`GET /v1/users/{pubkey}/positions`, `/v1/positions/{id}`, ...)
// ============================================================================

/// Coordinates uniquely locating a trade (`slot`, `slotIndex`, `eventIndex`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeKey {
  /// Solana slot.
  slot: i64,
  /// Intra-slot index.
  slot_index: i32,
  /// Event index within the slot.
  event_index: i32,
}

/// Historical or currently open perpetual position summary returned by
/// `GET /v1/positions/{position_id}` and inside [`PositionListResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Position {
  /// Stable position identifier.
  position_id: PositionId,
  /// User wallet authority public key.
  user_pubkey: Pubkey,
  /// Trader PDA derivation index.
  trader_pda_index: i32,
  /// Subaccount index (`0` for cross-margin).
  subaccount_index: i32,
  /// Market ticker symbol.
  market_symbol: MarketSymbol,
  /// Position direction (`"long"` or `"short"`).
  side: PositionSide,
  /// Lifecycle status (`"open"` or `"closed"`).
  status: PositionStatus,
  /// RFC 3339 timestamp when the position opened.
  #[view(get(const = false))]
  opened_at: Utf8Bytes,
  /// Optional RFC 3339 timestamp when the position closed.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  closed_at: Option<Utf8Bytes>,
  /// Coordinates of the trade that opened this position.
  open_key: TradeKey,
  /// Optional coordinates of the trade that closed this position.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  close_key: Option<TradeKey>,
  /// Optional trade history cursor starting at `close_key`.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trades_cursor: Option<Utf8Bytes>,
  /// Optional close reason (`"closed"`, `"reversed"`, `"liquidated"`, `"adl"`, etc.).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  close_reason: Option<PositionCloseReason>,
  /// Optional identifier of the preceding position this one reversed from.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reversed_from: Option<PositionId>,
  /// Optional identifier of the subsequent position this one reversed into.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reversed_into: Option<PositionId>,
  /// Cumulative base size traded into this position.
  entry_size: Decimal,
  /// Average entry price.
  avg_entry_price: Decimal,
  /// Cumulative base size traded out of this position.
  exit_size: Decimal,
  /// Optional average exit price (`None` until reduced).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  avg_exit_price: Option<Decimal>,
  /// Largest base size held at any point.
  peak_size: Decimal,
  /// Cumulative realized PnL in USD.
  realized_pnl: Decimal,
  /// Cumulative funding payment in USD.
  funding_payment: Decimal,
  /// Cumulative fees paid in USD (negative indicates net rebates).
  fees: Decimal,
  /// Net PnL (`realized_pnl + funding_payment - fees`).
  net_pnl: Decimal,
  /// Whether recorded history accounts for the full lifetime of the position.
  complete: bool,
}

/// Paginated response returned by `GET /v1/users/{user_pubkey}/positions`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionListResponse {
  /// Position summaries for this page.
  #[view(get(const = false))]
  data: ThinVec<Position>,
  /// Optional cursor for newer positions.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for older positions.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

/// Position lifecycle event returned inside [`PositionEventsResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionEvent {
  /// Unique event identifier.
  #[view(get(const = false))]
  event_id: Utf8Bytes,
  /// Event kind (`"open"`, `"increase"`, `"reduce"`, `"close"`, `"funding"`).
  kind: PositionEventKind,
  /// RFC 3339 event timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Solana slot of the event.
  slot: i64,
  /// Emitting program instruction name.
  #[view(get(const = false))]
  instruction_type: Utf8Bytes,
  /// Signed position size before this event.
  size_before: Decimal,
  /// Signed position size after this event.
  size_after: Decimal,
  /// Unsigned base size traded for this event (`0` for funding).
  trade_size: Decimal,
  /// Optional average execution price (`None` for funding).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price: Option<Decimal>,
  /// Realized PnL delta in USD.
  realized_pnl: Decimal,
  /// Funding payment delta in USD.
  funding_payment: Decimal,
  /// Whether this event liquidated the trader.
  liquidated: bool,
  /// Optional TP/SL trigger kind if executed by a conditional trigger.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  tpsl: Option<ConditionalOrderKind>,
}

/// Paginated response returned by
/// `GET /v1/users/{user_pubkey}/positions/{position_id}/events`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionEventsResponse {
  /// Position lifecycle events for this page.
  #[view(get(const = false))]
  data: ThinVec<PositionEvent>,
  /// Optional cursor for newer events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for older events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

/// Single trade scoped to a position returned inside [`PositionTradesResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionTrade {
  /// Solana slot.
  slot: i64,
  /// Intra-slot index.
  slot_index: i32,
  /// Event index.
  event_index: i32,
  /// RFC 3339 trade timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Emitting program instruction name.
  #[view(get(const = false))]
  instruction_type: Utf8Bytes,
  /// Lifecycle action (`"open"`, `"increase"`, `"reduce"`, `"close"`).
  action: PositionTradeAction,
  /// Execution trade type (`"limit"`, `"market"`, `"liquidation"`, `"adl"`).
  trade_type: TradeType,
  /// Liquidity role (`"maker"` or `"taker"`).
  liquidity: LiquidityRole,
  /// Optional TP/SL trigger kind.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  tpsl: Option<ConditionalOrderKind>,
  /// Unsigned base size traded for this position.
  size: Decimal,
  /// Execution price.
  price: Decimal,
  /// USD notional value traded.
  value: Decimal,
  /// Realized PnL in USD.
  realized_pnl: Decimal,
  /// Fees paid in USD (negative for net rebates).
  fees: Decimal,
  /// Signed position size held after this trade.
  size_after: Decimal,
  /// Funding accrued while holding `size_after`.
  funding: Decimal,
}

/// Paginated response returned by
/// `GET /v1/users/{user_pubkey}/positions/{position_id}/trades`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionTradesResponse {
  /// Position trade records for this page.
  #[view(get(const = false))]
  data: ThinVec<PositionTrade>,
  /// Optional cursor for newer trades.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for older trades.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

/// Single sampled time-series point inside [`PositionSeries`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionSeriesPoint {
  /// RFC 3339 sample timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Signed base size (negative for short).
  size: Decimal,
  /// Average entry price.
  avg_entry_price: Decimal,
  /// Optional mark price at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  /// Optional unrealized PnL at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  unrealized_pnl: Option<Decimal>,
  /// Optional cumulative realized PnL at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  realized_pnl: Option<Decimal>,
  /// Optional cumulative funding payment at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding_payment: Option<Decimal>,
  /// Optional cumulative fees at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fees: Option<Decimal>,
  /// Optional estimated liquidation price at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_price: Option<Decimal>,
  /// Optional nearest take-profit trigger price at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  take_profit_price: Option<Decimal>,
  /// Optional nearest stop-loss trigger price at `timestamp`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stop_loss_price: Option<Decimal>,
}

/// Time-series snapshot returned by
/// `GET /v1/users/{user_pubkey}/positions/{position_id}/series`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PositionSeries {
  /// Target position identifier.
  position_id: PositionId,
  /// Sampling resolution used by the server.
  resolution: PositionSeriesResolution,
  /// Ordered position samples.
  #[view(get(const = false))]
  points: ThinVec<PositionSeriesPoint>,
}

// ============================================================================
// Order History V2 (`GET /v1/{users,traders}/{pubkey}/orders_v2`)
// ============================================================================

/// Intended order parameters captured at instruction submission inside [`OrderRecord`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IntendedOrder {
  /// Instruction order kind (for example, `"ImmediateOrCancel"`, `"Limit"`).
  #[view(get(const = false))]
  order_kind: Utf8Bytes,
  /// Side string (for example, `"buy"` or `"sell"`).
  #[view(get(const = false))]
  side: Utf8Bytes,
  /// Optional limit price in ticks.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_in_ticks: Option<i64>,
  /// Optional limit price in USD.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_usd: Option<Decimal>,
  /// Whether a price limit was specified.
  has_price_limit: bool,
  /// Intended base lots.
  base_lots: i64,
  /// Intended base quantity.
  base_qty: Decimal,
  /// Optional quote-lot budget.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quote_lot_budget: Option<i64>,
  /// Optional match limit.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  match_limit: Option<i64>,
  /// Optional last valid Solana slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_valid_slot: Option<i64>,
  /// Optional client order identifier string (hex or decimal).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<Utf8Bytes>,
  /// Raw order flags bitmask.
  order_flags: i16,
  /// Whether marked reduce-only.
  is_reduce_only: bool,
  /// Whether marked as stop-loss.
  is_stop_loss: bool,
  /// Whether stop-loss direction flag is set.
  #[cfg_attr(feature = "serde", serde(default))]
  is_stop_loss_direction: bool,
  /// Whether marked as a conditional order.
  #[cfg_attr(feature = "serde", serde(default))]
  is_conditional_order: bool,
  /// Whether marked post-only.
  is_post_only: bool,
  /// Whether marked take-only.
  is_take_only: bool,
  /// Whether existing resting orders are cancelled first.
  cancel_existing: bool,
}

/// Immediate crossing fills executed prior to resting placement inside [`OrderRecord`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AggregatedTrades {
  /// Total filled base quantity.
  total_base_qty_filled: Decimal,
  /// Total filled quote quantity.
  total_quote_qty_filled: Decimal,
  /// Total taker fees paid.
  total_taker_fee: Decimal,
  /// Number of individual fills.
  total_num_fills: i32,
  /// Number of trade events.
  num_trades: i32,
}

/// Resting order placement details inside [`OrderRecord`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlacedOrder {
  /// Exchange-assigned order sequence number.
  order_sequence_number: i64,
  /// Event index.
  event_index: i32,
  /// Order side string.
  #[view(get(const = false))]
  side: Utf8Bytes,
  /// Resting limit price.
  price: Decimal,
  /// Resting base quantity.
  base_qty: Decimal,
  /// Optional expiration slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_valid_slot: Option<i64>,
  /// Optional initial placement slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  initial_slot: Option<i64>,
  /// Optional order flags bitmask.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  order_flags: Option<i16>,
  /// Optional scale-order set identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  scale_set_id: Option<i16>,
  /// RFC 3339 transaction timestamp.
  #[view(get(const = false))]
  transaction_timestamp: Utf8Bytes,
}

/// Live or final resting state of a placed order inside [`OrderRecord`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CurrentOrderState {
  /// Exchange-assigned order sequence number.
  order_sequence_number: i64,
  /// Order side string.
  #[view(get(const = false))]
  side: Utf8Bytes,
  /// Order price.
  price: Decimal,
  /// Initial base quantity.
  base_qty: Decimal,
  /// Remaining base quantity.
  remaining_base_qty: Decimal,
  /// Filled base quantity.
  filled_base_qty: Decimal,
  /// Released/cancelled base quantity.
  released_base_qty: Decimal,
  /// Order lifecycle status string.
  #[view(get(const = false))]
  order_status: Utf8Bytes,
  /// Optional RFC 3339 placement timestamp.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  placed_at: Option<Utf8Bytes>,
  /// Optional RFC 3339 cancellation timestamp.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cancelled_at: Option<Utf8Bytes>,
  /// Optional RFC 3339 timestamp of the last fill.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_fill_at: Option<Utf8Bytes>,
  /// Optional scale-order set identifier.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  scale_set_id: Option<i16>,
}

/// Order history v2 packet returned inside [`OrderHistoryV2`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderRecord {
  /// Optional parent order identifier (for example, TWAP parent).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  parent_order_id: Option<Utf8Bytes>,
  /// Optional parent order type.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  parent_order_type: Option<Utf8Bytes>,
  /// Optional opaque sort key.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  sort_key: Option<Utf8Bytes>,
  /// Internal user identifier.
  user_id: i64,
  /// Internal trader identifier.
  trader_id: i64,
  /// Trader PDA index.
  trader_pda_index: i32,
  /// Subaccount index.
  trader_subaccount_index: i32,
  /// Solana slot.
  slot: i64,
  /// Intra-slot index.
  slot_index: i32,
  /// Instruction index within the transaction.
  instruction_index: i32,
  /// Event index within the instruction.
  event_index: i32,
  /// Market ticker symbol.
  market_symbol: MarketSymbol,
  /// Emitting instruction name (for example, `"PlaceMarketOrder"`).
  #[view(get(const = false))]
  instruction_type: Utf8Bytes,
  /// Order execution type label (for example, `"market"`, `"limit"`).
  #[view(get(const = false))]
  order_type: Utf8Bytes,
  /// RFC 3339 creation timestamp.
  #[view(get(const = false))]
  created_at: Utf8Bytes,
  /// Execution or limit price.
  price: Decimal,
  /// Intended order parameters submitted in the instruction.
  intended: IntendedOrder,
  /// Optional immediate taker fills executed before resting placement.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fill_before_placement: Option<AggregatedTrades>,
  /// Optional resting order placement record.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  placed_order: Option<PlacedOrder>,
  /// Optional current or terminal resting order state.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  current_order_state: Option<CurrentOrderState>,
  /// Whether the order was marked reduce-only.
  is_reduce_only: bool,
  /// Whether the order was a stop-loss order.
  is_stop_loss: bool,
  /// Whether the stop-loss direction flag was set.
  #[cfg_attr(feature = "serde", serde(default))]
  is_stop_loss_direction: bool,
  /// Whether the order was a conditional order.
  #[cfg_attr(feature = "serde", serde(default))]
  is_conditional_order: bool,
  /// Final or current lifecycle status label (for example, `"filled"`, `"cancelled"`).
  #[view(get(const = false))]
  status: Utf8Bytes,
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
  data: ThinVec<OrderRecord>,
  /// Optional cursor for polling newer orders.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for fetching older orders.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

// ============================================================================
// Trade History V2 (`GET /v1/{users,traders}/{pubkey}/trades_v2`)
// ============================================================================

/// Account trade fill record returned inside [`TradeHistoryResponse`]
/// (`GET /v1/{users,traders}/{pubkey}/trades_v2`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeRecord {
  /// Internal user identifier.
  user_id: i64,
  /// Internal trader identifier.
  trader_id: i64,
  /// Trader PDA index.
  trader_pda_index: i32,
  /// Subaccount index.
  subaccount_index: i32,
  /// Market ticker symbol.
  market_symbol: MarketSymbol,
  /// Optional Solana transaction signature.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
  /// Optional deterministic UUID v3 fill identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fill_id: Option<Utf8Bytes>,
  /// Optional parent TWAP order identifier.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  parent_twap_id: Option<Utf8Bytes>,
  /// RFC 3339 trade timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Solana slot.
  slot: i64,
  /// Intra-slot index.
  slot_index: i32,
  /// Event index.
  event_index: i32,
  /// Instruction index.
  instruction_index: i32,
  /// Emitting program instruction name.
  #[view(get(const = false))]
  instruction_type: Utf8Bytes,
  /// Signed base position before the trade.
  base_lots_before: Decimal,
  /// Signed base position after the trade.
  base_lots_after: Decimal,
  /// Signed base position delta.
  base_lots_delta: Decimal,
  /// Virtual quote position before the trade.
  virtual_quote_lots_before: Decimal,
  /// Virtual quote position after the trade.
  virtual_quote_lots_after: Decimal,
  /// Virtual quote position delta.
  virtual_quote_lots_delta: Decimal,
  /// Execution price.
  price: Decimal,
  /// Realized PnL in USD.
  realized_pnl: Decimal,
  /// Fees paid in USD.
  fees: Decimal,
  /// Liquidity role (`"maker"` or `"taker"`).
  liquidity: LiquidityRole,
  /// Optional resting order sequence number.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  order_sequence_number: Option<i64>,
  /// Optional Spline sequence number when matched against Spline liquidity.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spline_sequence_number: Option<i64>,
  /// Execution trade type (`"limit"`, `"market"`, `"liquidation"`, `"adl"`).
  trade_type: TradeType,
}

/// Paginated response returned by `GET /v1/users/{pubkey}/trades_v2` and
/// `GET /v1/traders/{pubkey}/trades_v2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradeHistoryResponse {
  /// Trade records for this page.
  #[view(get(const = false))]
  data: ThinVec<TradeRecord>,
  /// Optional cursor for newer trades.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for older trades.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

// ============================================================================
// Collateral History V2 & Totals
// ============================================================================

/// Collateral ledger entry returned inside [`CollateralHistoryV2Response`]
/// (`GET /v1/trader/{authority}/collateral-history-v2`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralHistoryEntry {
  /// Solana slot.
  slot: i64,
  /// Intra-slot index.
  slot_index: i32,
  /// Event index.
  event_index: i32,
  /// Trader PDA index.
  trader_pda_index: i32,
  /// Subaccount index.
  trader_subaccount_index: i32,
  /// On-chain collateral asset index.
  asset_index: CollateralAssetIndex,
  /// Collateral asset symbol (for example, `"USDC"`, `"SOL"`).
  symbol: AssetSymbol,
  /// Event category (`"deposit"`, `"withdrawal"`, `"transfer"`, `"swap"`, `"liquidation"`).
  category: CollateralEventKind,
  /// Signed amount delta in native units (outflows negative).
  amount: i64,
  /// Optional signed event-time USD valuation.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  value_usd: Option<Decimal>,
  /// Resulting balance in native units after this event.
  balance_after: i64,
  /// Uncounted native units beyond `amount` (spot collateral only).
  excess: i64,
  /// Optional Solana transaction signature.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
  /// RFC 3339 event timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
}

/// Paginated response returned by `GET /v1/trader/{authority}/collateral-history-v2`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralHistoryV2Response {
  /// Collateral events for this page.
  #[view(get(const = false))]
  data: ThinVec<CollateralHistoryEntry>,
  /// Optional cursor for older events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Optional cursor for newer events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

/// Single-direction collateral flow magnitude and USD valuation inside [`CollateralAssetTotals`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralFlowTotal {
  /// Aggregate native units moved in this direction.
  amount: i64,
  /// Aggregate USD value valued at each event's timestamp.
  value: Decimal,
}

/// Per-asset deposit/withdrawal totals inside [`CollateralTotals`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralAssetTotals {
  /// On-chain collateral asset index.
  asset_index: CollateralAssetIndex,
  /// Collateral asset ticker symbol.
  symbol: AssetSymbol,
  /// Native-unit decimals.
  decimals: i32,
  /// Cumulative deposits for this asset.
  deposited: CollateralFlowTotal,
  /// Cumulative withdrawals for this asset.
  withdrawn: CollateralFlowTotal,
  /// Count of events lacking an event-time price.
  #[cfg_attr(feature = "serde", serde(default))]
  unpriced_events: u64,
}

/// Lifetime deposit/withdrawal totals returned by `GET /v1/users/{pubkey}/collateral-totals`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralTotals {
  /// Aggregate USD value deposited across all assets.
  total_deposited: Decimal,
  /// Aggregate USD value withdrawn across all assets.
  total_withdrawn: Decimal,
  /// Per-asset deposit and withdrawal breakdown.
  #[view(get(const = false))]
  assets: ThinVec<CollateralAssetTotals>,
}

// ============================================================================
// Liquidation History (`GET /v1/users/{pubkey}/liquidation-history`)
// ============================================================================

/// Forced liquidation, backstop, or ADL record returned inside [`LiquidationHistoryResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationRecord {
  /// Detailed liquidation event kind (`"market_order"`, `"adl"`, `"backstop"`).
  kind: LiquidationKind,
  /// High-level liquidation event type (`"market"`, `"adl"`, `"backstop"`).
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  event_type: LiquidationType,
  /// Program instruction name (for example, `"LiquidateViaMarketOrder"`).
  #[view(get(const = false))]
  ix_name: Utf8Bytes,
  /// Role played by the queried user.
  role: LiquidationRole,
  /// Solana slot.
  slot: i64,
  /// Intra-slot index.
  slot_index: i32,
  /// Event index.
  event_index: i32,
  /// Liquidation timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Optional Solana transaction signature.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
  /// Liquidated market ticker symbol.
  symbol: MarketSymbol,
  /// Market identifier string.
  #[view(get(const = false))]
  market: Utf8Bytes,
  /// Optional subaccount index.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subaccount_index: Option<i32>,
  /// Optional liquidatee trader account public key.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidatee: Option<Utf8Bytes>,
  /// Optional liquidator account public key.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidator: Option<Utf8Bytes>,
  /// Optional liquidated position side label (for example, `"LONG"`, `"SHORT"`).
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  side: Option<Utf8Bytes>,
  /// Optional liquidated base size.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size: Option<Decimal>,
  /// Optional execution price.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price: Option<Decimal>,
  /// Optional indicator of whether the position was fully closed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  position_closed: Option<bool>,
  /// Optional base lots filled.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  base_lots_filled: Option<Decimal>,
  /// Optional quote lots filled.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quote_lots_filled: Option<Decimal>,
  /// Optional quote notional size.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quote_size: Option<Decimal>,
  /// Optional haircut rate in basis points.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  haircut_rate_bps: Option<i16>,
  /// Optional haircut amount.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  haircut: Option<Decimal>,
  /// Optional liquidatee collateral change.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidatee_collateral_change: Option<Decimal>,
  /// Optional liquidator collateral change.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidator_collateral_change: Option<Decimal>,
  /// Optional ADL caller account.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  caller: Option<Utf8Bytes>,
  /// Optional closed-short account in ADL.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  closed_short: Option<Utf8Bytes>,
  /// Optional closed-long account in ADL.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  closed_long: Option<Utf8Bytes>,
  /// Optional in-profit counterparty account in ADL.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  in_profit_account: Option<Utf8Bytes>,
  /// Optional at-loss close value in ADL.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  at_loss_close_value: Option<Decimal>,
  /// Optional in-profit close value in ADL.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  in_profit_close_value: Option<Decimal>,
  /// Optional at-loss collateral change in ADL.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  at_loss_collateral_change: Option<Decimal>,
  /// Optional in-profit collateral change in ADL.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  in_profit_collateral_change: Option<Decimal>,
}

/// Paginated response returned by `GET /v1/users/{pubkey}/liquidation-history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationHistoryResponse {
  /// Liquidation records for this page.
  #[view(get(const = false))]
  data: ThinVec<LiquidationRecord>,
  /// Optional cursor for newer records.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for older records.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

// ============================================================================
// Funding History (`GET /v1/trader/{authority}/funding-history`, `/users/{pk}/funding-hourly`)
// ============================================================================

/// Funding payment history entry returned inside [`FundingHistoryResponse`]
/// (`GET /v1/trader/{authority}/funding-history`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingHistoryEntry {
  /// RFC 3339 settlement timestamp.
  #[view(get(const = false))]
  timestamp: Utf8Bytes,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Subaccount index that held the position.
  subaccount_index: SubaccountIndex,
  /// Signed funding payment in USDC (negative = paid, positive = received).
  funding_payment: Decimal,
  /// Applied funding rate percentage.
  funding_rate_percentage: Decimal,
  /// Signed position size at the funding snapshot.
  position_size: Decimal,
  /// Position side label (`"Long"` or `"Short"`).
  #[view(get(const = false))]
  position_side: Utf8Bytes,
}

/// Paginated response returned by `GET /v1/trader/{authority}/funding-history`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingHistoryResponse {
  /// Funding settlement events for this page.
  #[view(get(const = false))]
  events: ThinVec<FundingHistoryEntry>,
  /// Optional cursor for newer events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for older events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

/// Hourly funding accrual entry returned inside [`FundingHourlyHistoryResponse`]
/// (`GET /v1/users/{user_pubkey}/funding-hourly`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingHourlyEntry {
  /// Funding settlement timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Signed funding payment in USDC.
  funding_payment: Decimal,
  /// Applied funding rate percentage.
  funding_rate_percentage: Decimal,
  /// Signed position size at settlement.
  position_size: Decimal,
  /// Position side label (`"Long"` or `"Short"`).
  #[view(get(const = false))]
  position_side: Utf8Bytes,
}

/// Paginated response returned by `GET /v1/users/{user_pubkey}/funding-hourly`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingHourlyHistoryResponse {
  /// Hourly funding accrual events for this page.
  #[view(get(const = false))]
  events: ThinVec<FundingHourlyEntry>,
  /// Optional cursor for newer events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_cursor: Option<Utf8Bytes>,
  /// Optional cursor for older events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  next_cursor: Option<Utf8Bytes>,
  /// Whether additional pages exist.
  has_more: bool,
}

// ============================================================================
// PnL & Portfolio Time Series
// ============================================================================

/// Single aggregate PnL bucket returned by `GET /v1/traders/{pubkey}/pnl`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PnlSummary {
  /// Bucket timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Inclusive bucket start timestamp in Unix seconds.
  start_time: TimestampSec,
  /// Inclusive bucket end timestamp in Unix seconds.
  end_time: TimestampSec,
  /// Cumulative realized PnL up to `end_time`.
  cumulative_pnl: Decimal,
  /// Unrealized PnL at `end_time`.
  unrealized_pnl: Decimal,
  /// Cumulative funding payments up to `end_time`.
  cumulative_funding_payment: Decimal,
  /// Cumulative taker fees paid up to `end_time`.
  cumulative_taker_fee: Decimal,
  /// Cumulative maker fees paid up to `end_time`.
  cumulative_maker_fee: Decimal,
}

/// Single per-market PnL bucket inside [`MarketPnl`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketPnlPoint {
  /// Bucket timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Bucket start timestamp in Unix seconds.
  start_time: TimestampSec,
  /// Bucket end timestamp in Unix seconds.
  end_time: TimestampSec,
  /// Realized PnL accrued inside this bucket.
  realized_pnl: Decimal,
  /// Cumulative realized PnL up to `end_time`.
  cumulative_pnl: Decimal,
  /// Cumulative funding payments up to `end_time`.
  cumulative_funding_payment: Decimal,
  /// Taker fees paid inside this bucket.
  total_taker_fee: Decimal,
  /// Cumulative taker fees paid up to `end_time`.
  cumulative_taker_fee: Decimal,
  /// Unrealized PnL at `end_time`.
  unrealized_pnl: Decimal,
  /// Base lots held at `end_time`.
  base_lots: i64,
  /// Virtual quote lots at `end_time`.
  virtual_quote_lots: i64,
  /// Mark price in ticks at `end_time`.
  mark_price: i64,
}

/// Per-market PnL time-series returned by `GET /v1/traders/{pubkey}/pnl/markets`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketPnl {
  /// Internal numeric market identifier.
  market_id: i64,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Tick size in quote lots per base lot per tick.
  tick_size: i32,
  /// Base decimal precision.
  base_decimals: i32,
  /// Per-bucket PnL samples for this market.
  #[view(get(const = false))]
  points: ThinVec<MarketPnlPoint>,
}

/// Per-market position snapshot embedded inside [`PortfolioValuePoint::positions`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PortfolioValuePosition {
  /// Base lots snapshot.
  base_lots: Decimal,
  /// Virtual quote lots snapshot.
  quote_lots: Decimal,
  /// Position notional value.
  position_value: Decimal,
  /// Initial margin requirement.
  initial_margin: Decimal,
}

/// Per-asset spot collateral aggregate embedded inside [`PortfolioValuePoint::spot_collaterals`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PortfolioValueSpotCollateral {
  /// On-chain collateral asset index.
  asset_index: CollateralAssetIndex,
  /// Total balance in native asset units.
  balance: Decimal,
  /// Undiscounted USD notional value.
  notional: Decimal,
  /// Margin-discounted collateral contribution.
  discounted: Decimal,
}

/// Historical portfolio equity point returned by `GET /v1/traders/{pubkey}/portfolio-values`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PortfolioValuePoint {
  /// Sample timestamp in Unix seconds.
  timestamp: TimestampSec,
  /// Bucket start timestamp in Unix seconds.
  start_time: TimestampSec,
  /// Bucket end timestamp in Unix seconds.
  end_time: TimestampSec,
  /// Total portfolio equity value in USD.
  value: Decimal,
  /// Optional per-market position breakdown at this point in time.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  positions: Option<BTreeMap<MarketSymbol, PortfolioValuePosition>>,
  /// Optional per-asset spot collateral breakdown at this point in time.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spot_collaterals: Option<BTreeMap<AssetSymbol, PortfolioValueSpotCollateral>>,
}

// ============================================================================
// Flicker TWAP Snapshots (`GET /v1/trader/{authority}/twap` & WS `twap`)
// ============================================================================

/// Terminal cancellation or expiry event inside [`TwapSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapTerminalEvent {
  /// Unique terminal event identifier.
  #[view(get(const = false))]
  event_id: Utf8Bytes,
  /// Flicker TWAP account public key.
  twap_account: Pubkey,
  /// TWAP order sequence number.
  order_sequence_number: u64,
  /// Terminal error or reason code (for example, `"EXPIRED_INCOMPLETE"`).
  #[view(get(const = false))]
  error_code: Utf8Bytes,
}

/// Live completion event emitted when a TWAP finishes its final child slice.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapCompletionEvent {
  /// Unique completion event identifier.
  #[view(get(const = false))]
  event_id: Utf8Bytes,
  /// Flicker TWAP account public key.
  twap_account: Pubkey,
  /// TWAP order sequence number.
  order_sequence_number: u64,
  /// Cumulative filled base lots as a decimal string.
  #[view(get(const = false))]
  base_lots_filled: Utf8Bytes,
  /// Cumulative quote cash flow lots including taker fees.
  #[view(get(const = false))]
  quote_cash_flow_lots: Utf8Bytes,
}

/// Active Flicker on-chain TWAP order parameters inside [`TwapAccountSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapOrderRecord {
  /// Trader PDA account public key.
  trader_account: Pubkey,
  /// Trader wallet authority public key.
  trader_authority: Pubkey,
  /// Trader PDA index.
  trader_pda_index: TraderPdaIndex,
  /// Subaccount index.
  trader_subaccount_index: SubaccountIndex,
  /// Perpetual market asset ID.
  asset_id: AssetId,
  /// Order sequence number.
  order_sequence_number: u64,
  /// Cooldown between consecutive slices in slots.
  cooldown_slots: u64,
  /// Total scheduled child executions.
  n_child_orders: u64,
  /// Optional additional dust executions.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  n_dust_orders: Option<u64>,
  /// Optional dust execution size in base lots.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  dust_order_size: Option<u64>,
  /// Count of executed child slices.
  child_orders_executed: u64,
  /// Count of remaining child slices.
  child_orders_remaining: u64,
  /// Cumulative quote lots filled.
  quote_lots_filled: u64,
  /// Cumulative base lots filled.
  base_lots_filled: u64,
  /// Optional submission slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slot_submitted: Option<u64>,
  /// Optional start Unix timestamp in seconds.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  start_unix_timestamp: Option<TimestampSec>,
  /// Optional exact decimal string of `last_valid_slot`.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_valid_slot_exact: Option<Utf8Bytes>,
  /// Next scheduled execution slot.
  due_slot: SlotU64,
  /// Most recently executed slot.
  last_executed_slot: SlotU64,
  /// Expiration slot.
  last_valid_slot: SlotU64,
  /// Latest order sequence number.
  latest_sequence_number: u64,
  /// Optional max slippage in basis points per child order.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  child_order_max_slippage_bps: Option<u64>,
  /// Optional minimum price limit in ticks per child order.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  child_order_min_price_in_ticks: Option<u64>,
  /// Optional maximum price limit in ticks per child order.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  child_order_max_price_in_ticks: Option<u64>,
  /// Optional collateral quote lots transferred per child order.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  child_order_collateral_quote_lots_to_transfer: Option<u64>,
  /// Number of collateral transfer accounts.
  transfer_collateral_account_count: u8,
  /// Optional side label.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  side: Option<Utf8Bytes>,
  /// Optional price in ticks.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_in_ticks: Option<u64>,
  /// Optional base lots per order.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  num_base_lots: Option<u64>,
  /// Optional quote lots per order.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  num_quote_lots: Option<u64>,
  /// Optional minimum base lots to fill.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  min_base_lots_to_fill: Option<u64>,
  /// Optional minimum quote lots to fill.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  min_quote_lots_to_fill: Option<u64>,
  /// Optional self-trade prevention policy label.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  self_trade_behavior: Option<Utf8Bytes>,
  /// Optional match limit.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  match_limit: Option<u64>,
  /// Optional client order identifier string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<Utf8Bytes>,
  /// Optional packet last-valid slot.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_valid_slot_from_packet: Option<u64>,
  /// Optional order flags bitmask.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  order_flags: Option<u8>,
  /// Optional cancel-existing flag.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cancel_existing: Option<bool>,
}

/// Single Flicker TWAP account slot inside [`TwapSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapAccountSnapshot {
  /// On-chain Flicker TWAP account public key.
  twap_account: Pubkey,
  /// Subaccount index.
  trader_subaccount_index: SubaccountIndex,
  /// Perpetual market asset ID.
  asset_id: AssetId,
  /// Account sequence number.
  sequence_number: u64,
  /// Active TWAP order state, when occupied.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  order: Option<TwapOrderRecord>,
}

/// Active Flicker TWAP snapshot returned by `GET /v1/trader/{authority}/twap` and WebSocket
/// `twap` frames.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapSnapshot {
  /// Trader wallet authority public key.
  authority: Pubkey,
  /// Trader PDA index.
  trader_pda_index: TraderPdaIndex,
  /// Solana slot of the snapshot.
  slot: SlotU64,
  /// Flicker TWAP account snapshots for this trader PDA.
  #[view(get(const = false))]
  accounts: ThinVec<TwapAccountSnapshot>,
  /// Optional terminal cancellation/expiry events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "ThinVec::is_empty")
  )]
  terminal_events: ThinVec<TwapTerminalEvent>,
  /// Optional live completion events.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "ThinVec::is_empty")
  )]
  completed_events: ThinVec<TwapCompletionEvent>,
}

// ============================================================================
// Conditional / Stop-Loss Records & Notifications
// ============================================================================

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
