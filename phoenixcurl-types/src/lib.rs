#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![deny(missing_docs)]

#[cfg(all(not(feature = "std"), not(test), feature = "alloc"))]
extern crate alloc as std;

#[cfg(all(not(feature = "std"), test))]
#[allow(unused_extern_crates, reason = "unit tests use std in no_std builds")]
extern crate std;

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[macro_use]
mod macros;

#[cfg(feature = "serde")]
mod utils;

#[cfg(any(feature = "std", feature = "alloc"))]
#[inline]
pub(crate) fn utf8_from_string(s: std::string::String) -> Utf8Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    Utf8Bytes::from(s)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    Utf8Bytes::copy_from_str(s.as_str())
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[inline]
pub(crate) fn try_utf8_from_string(
  s: std::string::String,
) -> Result<Utf8Bytes, packvec::TryPutError> {
  #[cfg(target_has_atomic = "ptr")]
  {
    Ok(Utf8Bytes::from(s))
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    Utf8Bytes::try_copy_from_str(s.as_str())
  }
}

/// Pure-data decoded on-chain Solana account models for Phoenix Eternal and companion programs.
pub mod accounts;

/// Exact base-10 decimal seam, scaled UI values, fixed-point quantities, slots, and timestamps.
pub mod decimal;

/// Closed and open protocol enumerations for Phoenix Eternal REST, WebSocket, and Solana surfaces.
pub mod enums;

/// Error models, HTTP/JSON-RPC error payloads, empty response markers, and parse/validation errors.
pub mod error;

/// Strongly-typed Phoenix Eternal identifiers, collateral indices, and sequence numbers.
pub mod ids;

/// Phoenix Eternal REST API (`/v1/*`) and companion protocol wire models.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod rest;

/// Minimal Solana JSON-RPC 2.0 request and response envelopes.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod rpc;

/// Pure `no_std` Solana wire primitives, Base58 codecs, and verified Phoenix Eternal program IDs.
pub mod solana;

/// Phoenix Eternal WebSocket (`/v1/ws`) subscription, request, control, and push models.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod ws;

pub use accounts::{
  ConditionalOrderHeader, EmberVaultState, EscrowHeader, FlickerTwapAccount, FlightBuilderState,
  FlightGlobalState, GlobalConfiguration, MarketHeader, OnChainPosition, OrderbookHeader,
  PermissionAccount, PerpAssetMap, PerpAssetMapEntry, RestingOrder, SplineCollectionHeader,
  StopLossesHeader, TraderAccount,
};
pub use decimal::{
  BaseLots, Bps, Decimal, QuoteAtoms, SignedBaseLots, SignedQuoteAtoms, SlotU64, StringSlotU64,
  StringTimestampMs, Ticks, TimestampMs, TimestampSec, UiValue,
};
pub use enums::{
  AccountEncoding, CandleTimeframe, Commitment, CommodityMarketState, ConditionalOrderKind,
  EarningsTime, EmberInstructionKind, ExchangeMessageType, ExchangeSnapshotReason,
  FlickerInstructionKind, FlightAccountKind, FlightInstructionKind, HawkeyeInstructionKind,
  LiquidationKind, LiquidationRole, LiquidationType, LiquidityRole, MarginMode, PhoenixAccountKind,
  PhoenixInstructionKind, PnlResolution, PositionCloseReason, PositionEventKind,
  PositionSeriesResolution, PositionSide, PositionStatus, PositionTradeAction, RiskState, RiskTier,
  SelfTradeBehavior, Side, TimeInForce, TradeType, TraderActivityState, TraderStateMessageType,
  TraderStateRowChangeKind, TriggerPriceKind, ValidationRule, WsClientAction, WsEncoding,
  WsSubscriptionStatusKind,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use enums::{
  AssetClass, CalendarSessionKind, CollateralEventKind, MarketStatus, OrderStatus, OrderType,
  RunningState, WsChannel,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use error::{ApiError, JsonRpcError, Pagination};
pub use error::{
  ApiErrorCode, Base58Error, Empty, InvalidPubkeyError, InvalidSignatureError, ParseDecimalError,
  ParseEnumError,
};
pub use ids::{
  AssetId, ClientOrderId, CollateralAssetIndex, OrderSequenceNumber, StringSequenceNumber,
  SubaccountIndex, TraderPdaIndex,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use ids::{
  AssetSymbol, ClientId, MarketCalendarId, MarketSymbol, NonceId, PositionId, ReferralCode,
};
pub use packvec::{ThinVec, Utf8Bytes};
pub use solana::{
  AccountMeta, CompiledInstruction, Instruction, PROD_REST_URL, PROD_WS_URL, ProgramIds, Pubkey,
  Signature,
};

#[cfg(test)]
mod tests;
