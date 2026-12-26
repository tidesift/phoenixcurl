//! Server-assisted unsigned transaction builders (`POST /v1/ix/*`), onboarding, invites, and
//! referral activation models.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::{Bps, Decimal, TimestampSec},
  enums::{ConditionalOrderKind, SelfTradeBehavior, Side, TimeInForce, TriggerPriceKind},
  ids::{
    AssetSymbol, ClientOrderId, MarketSymbol, OrderSequenceNumber, ReferralCode, SubaccountIndex,
    TraderPdaIndex,
  },
  solana::{AccountMeta, Pubkey, Signature},
};

/// Base64/JSON-encoded Solana instruction returned by server-assisted `/v1/ix/*` builders.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EncodedInstruction {
  /// Target Solana program ID.
  program_id: Pubkey,
  /// Ordered Solana account metadata entries.
  #[view(get(const = false))]
  accounts: ThinVec<AccountMeta>,
  /// Base64- or Base58-encoded instruction data payload.
  #[view(get(const = false))]
  data: Utf8Bytes,
}

/// Unsigned transaction or instruction bundle returned by `POST /v1/ix/*`,
/// `POST /v1/exchange/build-register-ixs`, and `POST /v1/referral/activate-tx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BuildTxResponse {
  /// Optional base64-encoded serialized unsigned Solana transaction message.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  transaction: Option<Utf8Bytes>,
  /// Optional individual encoded Solana instructions.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  instructions: ThinVec<EncodedInstruction>,
  /// Optional recent blockhash embedded in the unsigned transaction.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  recent_blockhash: Option<Utf8Bytes>,
  /// Optional Address Lookup Table public keys referenced by a `v0` transaction.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  address_lookup_tables: ThinVec<Pubkey>,
  /// Optional last valid block height for transaction expiry tracking.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_valid_block_height: Option<u64>,
}

/// Attached TP or SL leg specification embedded in
/// [`PlaceIsolatedLimitOrderWithConditionalsRequest`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AttachedConditionalSpec {
  /// Conditional trigger kind (`"takeProfit"` or `"stopLoss"`).
  kind: ConditionalOrderKind,
  /// Trigger activation price.
  trigger_price: Decimal,
  /// Reference price source (`"mark"`, `"index"`, or `"last"`).
  #[view(default(value = TriggerPriceKind::Mark))]
  #[cfg_attr(feature = "serde", serde(default = "default_trigger_price_kind"))]
  trigger_price_kind: TriggerPriceKind,
  /// Optional limit execution price upon trigger (`None` for market execution).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  limit_price: Option<Decimal>,
}

#[cfg(feature = "serde")]
const fn default_trigger_price_kind() -> TriggerPriceKind {
  TriggerPriceKind::Mark
}

/// Request payload for `POST /v1/ix/place-isolated-limit-order`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceIsolatedLimitOrderRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Order side (`"bid"` or `"ask"`).
  side: Side,
  /// Limit price.
  price: Decimal,
  /// Order size in base units.
  size: Decimal,
  /// Margin allocated to the isolated subaccount.
  margin: Decimal,
  /// Optional trader PDA index (`0` default).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional isolated subaccount index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subaccount_index: Option<SubaccountIndex>,
  /// Optional time-in-force policy.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  time_in_force: Option<TimeInForce>,
  /// Optional self-trade prevention policy.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  self_trade_behavior: Option<SelfTradeBehavior>,
  /// Optional 128-bit client order ID.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
  /// Whether the order is reduce-only.
  #[view(default(value = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  reduce_only: bool,
  /// Optional Flight builder authority pubkey.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder: Option<Pubkey>,
  /// Optional Flight builder fee override in basis points.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder_fee_bps: Option<Bps>,
}

/// Request payload for `POST /v1/ix/place-isolated-market-order`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceIsolatedMarketOrderRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Order side (`"bid"` or `"ask"`).
  side: Side,
  /// Order size in base units.
  size: Decimal,
  /// Margin allocated to the isolated subaccount.
  margin: Decimal,
  /// Optional worst acceptable slippage limit price.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price_limit: Option<Decimal>,
  /// Optional maximum slippage tolerance in basis points.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_slippage_bps: Option<Bps>,
  /// Optional trader PDA index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional isolated subaccount index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subaccount_index: Option<SubaccountIndex>,
  /// Optional 128-bit client order ID.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
  /// Whether the order is reduce-only.
  #[view(default(value = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  reduce_only: bool,
  /// Optional Flight builder authority pubkey.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder: Option<Pubkey>,
  /// Optional Flight builder fee override in basis points.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder_fee_bps: Option<Bps>,
}

/// Request payload for `POST /v1/ix/place-isolated-limit-order-enhanced`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceIsolatedLimitOrderEnhancedRequest {
  /// Core isolated limit order parameters.
  order: PlaceIsolatedLimitOrderRequest,
  /// Optional target leverage overriding manual margin calculation.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  target_leverage: Option<Decimal>,
  /// Optional order expiration timestamp in Unix seconds.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  expires_at: Option<TimestampSec>,
  /// Optional compute unit price in micro-lamports.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  priority_fee_micro_lamports: Option<u64>,
}

/// Request payload for `POST /v1/ix/place-isolated-market-order-enhanced`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceIsolatedMarketOrderEnhancedRequest {
  /// Core isolated market order parameters.
  order: PlaceIsolatedMarketOrderRequest,
  /// Optional target leverage overriding manual margin calculation.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  target_leverage: Option<Decimal>,
  /// Optional compute unit price in micro-lamports.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  priority_fee_micro_lamports: Option<u64>,
}

/// Request payload for `POST /v1/ix/place-isolated-limit-order-with-conditionals`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceIsolatedLimitOrderWithConditionalsRequest {
  /// Parent isolated limit order parameters.
  order: PlaceIsolatedLimitOrderRequest,
  /// Optional attached take-profit leg.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  take_profit: Option<AttachedConditionalSpec>,
  /// Optional attached stop-loss leg.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stop_loss: Option<AttachedConditionalSpec>,
}

/// Request payload for `POST /v1/ix/place-stop-loss-order`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceStopLossOrderRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Order side executed upon stop trigger (`"bid"` or `"ask"`).
  side: Side,
  /// Trigger activation price.
  trigger_price: Decimal,
  /// Optional limit execution price.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  limit_price: Option<Decimal>,
  /// Optional base quantity (`None` closes full position).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size: Option<Decimal>,
  /// Optional trader PDA index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional subaccount index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subaccount_index: Option<SubaccountIndex>,
}

/// Request payload for `POST /v1/ix/cancel-stop-loss-order`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelStopLossOrderRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Sequence number of the stop-loss order to cancel.
  order_sequence_number: OrderSequenceNumber,
  /// Optional trader PDA index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
}

/// Request payload for `POST /v1/ix/place-attached-conditional-order`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceAttachedConditionalOrderRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Parent order sequence number to attach to.
  parent_order_sequence_number: OrderSequenceNumber,
  /// Conditional leg specification.
  conditional: AttachedConditionalSpec,
  /// Optional trader PDA index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
}

/// Request payload for `POST /v1/ix/place-position-conditional-order`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlacePositionConditionalOrderRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Conditional leg specification.
  conditional: AttachedConditionalSpec,
  /// Optional base quantity (`None` closes full position).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size: Option<Decimal>,
  /// Optional trader PDA index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional subaccount index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  subaccount_index: Option<SubaccountIndex>,
}

/// Request payload for `POST /v1/ix/cancel-conditional-order`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelConditionalOrderRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Market ticker symbol.
  symbol: MarketSymbol,
  /// Sequence number of the conditional order to cancel.
  order_sequence_number: OrderSequenceNumber,
  /// Optional trader PDA index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
}

/// Authenticated request payload for `POST /v1/ix/swap` (spot multi-collateral swap).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CollateralSwapRequest {
  /// Trader authority wallet public key.
  authority: Pubkey,
  /// Source collateral asset symbol (for example, `"SOL"`).
  input_asset: AssetSymbol,
  /// Destination collateral asset symbol (for example, `"USDC"`).
  output_asset: AssetSymbol,
  /// Input quantity to swap.
  amount: Decimal,
  /// Optional maximum slippage tolerance in basis points.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  slippage_bps: Option<Bps>,
  /// Optional trader PDA index.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
}

/// Request payload for `POST /v1/exchange/build-register-ixs`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BuildRegisterIxsRequest {
  /// Trader authority wallet public key to register.
  authority: Pubkey,
  /// Optional trader PDA index (`0` default).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trader_pda_index: Option<TraderPdaIndex>,
  /// Optional referral or invite code.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  referral_code: Option<ReferralCode>,
  /// Optional Flight builder authority pubkey for `OnboardTrader`.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder: Option<Pubkey>,
}

/// Request payload for `POST /v1/exchange/send-register-ixs`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendRegisterIxsRequest {
  /// Base64-encoded signed Solana registration transaction.
  #[view(new(into), get(const = false))]
  signed_transaction: Utf8Bytes,
}

/// Response payload for `GET /v1/invite/check/{wallet}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct InviteCheckResponse {
  /// Whether this wallet is whitelisted to onboard while the exchange is gated.
  whitelisted: bool,
  /// Optional RFC 3339 timestamp when the wallet was whitelisted.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  whitelisted_at: Option<Utf8Bytes>,
  /// Optional invite or referral code used during onboarding.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  invite_code_used: Option<ReferralCode>,
}

/// Response payload for `GET /v1/referral/activation-permission`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralActivationPermission {
  /// Authorized trader onboarder public key.
  trader_onboarder: Pubkey,
  /// Exchange risk authority public key.
  risk_authority: Pubkey,
  /// On-chain permission account public key authorizing referral activation.
  permission_account: Pubkey,
}

/// Request payload for `POST /v1/referral/activate-tx`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ActivateReferralTxRequest {
  /// Trader wallet public key activating the referral.
  wallet: Pubkey,
  /// Referral code to activate.
  referral_code: ReferralCode,
  /// Optional Ed25519 signature authorizing referral activation.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signature: Option<Signature>,
}
