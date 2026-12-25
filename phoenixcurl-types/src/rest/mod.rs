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
  AuthoritySet, CalendarDaySchedule, CalendarSchedule, CalendarSessionRange, CollateralAsset,
  CollateralAssetMetadata, CollateralAssetsResponse, CommodityMetadata, EarningsDate,
  ExchangeFeeConfig, ExchangeFundingConfig, ExchangeKeys, ExchangeMarkPriceParameters,
  ExchangeMarketSnapshot, ExchangeSnapshot, ExchangeStateSnapshot, ExchangeStatus, ExchangeView,
  LeverageTier, MarketCalendar, MarketCalendarSummary, MarketCalendarTransition, MarketInfo,
  MarketMetadata, MarketPriceBand, MarketStatsSnapshot, RiskFactors, SplineLiquidityConfig,
  SpotAssetConfig, SpotOraclePriceView,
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
  Candle, CandlesV2Page, CandlesV2Response, FundingOverview, FundingOverviewPoint,
  FundingOverviewResponse, FundingRatePoint, FundingRatesResponse, MarkPriceSnapshot,
  MarketStatsHistoryResponse, MarketStatsLatest, MarketStatsPoint, MarketsStatsLatestResponse,
  OrderbookLevel, OrderbookSnapshot, OrderbookSpline, OrderbookTickRegion, PriceHistoryPoint,
  PriceHistoryResponse, SlotPrice, TradeFill, TradeFillsResponse,
};
pub use trader::{
  AggregatedTrades, CapabilityAccess, CollateralAssetTotals, CollateralFlowTotal,
  CollateralHistoryEntry, CollateralHistoryV2Response, CollateralTotals, ConditionalOrderRecord,
  CooldownStatus, CurrentOrderState, FundingHistoryEntry, FundingHistoryResponse,
  FundingHourlyEntry, FundingHourlyHistoryResponse, IntendedOrder, LiquidationHistoryResponse,
  LiquidationRecord, MarketPnl, MarketPnlPoint, Notification, NotificationsAckRequest,
  OrderHistoryDelta, OrderHistoryV2, OrderRecord, PlacedOrder, PnlSummary, PortfolioValuePoint,
  PortfolioValuePosition, PortfolioValueSpotCollateral, Position, PositionEvent,
  PositionEventsResponse, PositionListResponse, PositionSeries, PositionSeriesPoint, PositionTrade,
  PositionTradesResponse, SpotCollateralBalanceView, StopLossRecord, TradeHistoryDelta,
  TradeHistoryResponse, TradeKey, TradeRecord, TraderCapabilities, TraderCapabilitiesView,
  TraderCapabilityDescriptor, TraderLimitOrder, TraderPositionView, TraderState,
  TraderStateCapabilities, TraderStateConditionalStopLossTrigger,
  TraderStateConditionalTakeProfitTrigger, TraderStateConditionalTrigger, TraderStateDelta,
  TraderStateEscrowAction, TraderStateEscrowAmount, TraderStateEscrowRequest,
  TraderStateLimitOrderGroup, TraderStateLockedDeposit, TraderStateMargin,
  TraderStateMarketLimitOrderEvent, TraderStatePositionDelta, TraderStatePositionMargin,
  TraderStatePositionRow, TraderStatePositionSnapshot, TraderStateSnapshotResponse,
  TraderStateSplineDelta, TraderStateSplineRow, TraderStateSplineSnapshot,
  TraderStateSpotCollateral, TraderStateStopLossTrigger, TraderStateSubaccountDelta,
  TraderStateTakeProfitTrigger, TraderStateTickRegion, TraderStateTrigger, TraderStateTriggerDelta,
  TraderStateTriggerRow, TraderStateTriggerSnapshot, TraderSubaccount, TraderView,
  TwapAccountSnapshot, TwapCompletionEvent, TwapOrderRecord, TwapSnapshot, TwapTerminalEvent,
};
