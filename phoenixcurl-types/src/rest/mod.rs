//! Phoenix Eternal REST API (`/v1/*`) and companion protocol wire models.

/// JWT authentication challenge, login, refresh, logout, and JWKS models (`/v1/auth/*`).
pub mod auth;

/// Companion Solana program data models (Flight builder codes, Ember vaults, Hawkeye views,
/// Flicker TWAP).
pub mod companion;

/// Exchange status, keys, markets, Spline liquidity, multi-collateral assets, and RWA calendars.
pub mod exchange;

/// Server-assisted unsigned transaction builders (`/v1/ix/*`), onboarding, invites, and referrals.
pub mod ix;

/// L2 orderbooks, market statistics, mark prices, candles, fills, and funding data.
pub mod market;

/// Trader state, subaccounts, positions, PnL, order/trade/collateral history, conditionals,
/// TWAP, and notifications.
pub mod trader;

pub use auth::{
  AuthNonce, AuthSession, JwkKey, JwksResponse, PrivyLoginRequest, RefreshTokenRequest,
  ServiceChallengeRequest, ServiceChallengeResponse, ServiceLoginRequest, WalletLoginRequest,
  WalletTransactionChallengeRequest, WalletTransactionChallengeResponse,
  WalletTransactionLoginRequest,
};
pub use companion::{
  EmberVaultDepositRequest, EmberVaultPosition, EmberVaultSummary, EmberVaultWithdrawRequest,
  FlickerTwapConfig, FlickerTwapStatus, FlightBuilderConfig, FlightBuilderStateSummary,
  FlightEscrowSummary, FlightFeeSchedule, HawkeyeBboView, HawkeyeLiquidationView,
  HawkeyeMarginView, HawkeyeOrderQuote,
};
pub use exchange::{
  CollateralAsset, CollateralAssetsResponse, CommodityMetadata, EarningsDate, ExchangeKeys,
  ExchangeSnapshot, ExchangeStatus, LeverageTier, MarketCalendar, MarketCalendarTransition,
  MarketInfo, MarketMetadata, RiskFactors, SplineLiquidityConfig,
};
pub use ix::{
  ActivateReferralTxRequest, AttachedConditionalSpec, BuildRegisterIxsRequest, BuildTxResponse,
  CancelConditionalOrderRequest, CancelStopLossOrderRequest, CollateralSwapRequest,
  EncodedInstruction, InviteCheckResponse, PlaceAttachedConditionalOrderRequest,
  PlaceIsolatedLimitOrderEnhancedRequest, PlaceIsolatedLimitOrderRequest,
  PlaceIsolatedLimitOrderWithConditionalsRequest, PlaceIsolatedMarketOrderEnhancedRequest,
  PlaceIsolatedMarketOrderRequest, PlacePositionConditionalOrderRequest, PlaceStopLossOrderRequest,
  ReferralActivationPermission, SendRegisterIxsRequest,
};
pub use market::{
  Candle, FundingOverview, FundingRatePoint, MarkPriceSnapshot, MarketStatsLatest, OrderbookLevel,
  OrderbookSnapshot, PriceHistoryPoint, TradeFill,
};
pub use trader::{
  CollateralHistoryEntry, CollateralTotals, ConditionalOrderRecord, FundingHistoryEntry,
  LiquidationRecord, MarketPnl, Notification, NotificationsAckRequest, OrderHistoryV2, OrderRecord,
  PnlSummary, PortfolioValuePoint, Position, PositionEvent, PositionSeriesPoint, StopLossRecord,
  TradeRecord, TraderCapabilities, TraderState, TraderSubaccount, TwapOrderRecord,
};
