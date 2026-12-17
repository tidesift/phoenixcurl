//! Transport-blind Phoenix Eternal REST `/v1/*` and Solana JSON-RPC 2.0 operations.

/// JWT authentication challenge, login, refresh, logout, and JWKS REST operations (`/v1/auth/*`).
pub mod auth;
/// Request body containers and RFC 3986 path/query formatting helpers.
pub mod body;
/// Pluggable JSON codec seam and Phoenix/Solana response decoders.
pub mod codec;
/// Exchange views, keys, status, markets, collateral assets, and RWA calendars.
pub mod exchange;
/// Server-assisted unsigned Solana transaction builders (`/v1/ix/*`), onboarding, and referrals.
pub mod ix;
/// L2 orderbooks, market statistics, mark/historical prices, candles, fills, and funding routes.
pub mod market;
/// Encoded HTTP requests and the [`HttpOperation`] trait.
pub mod operation;
/// Solana JSON-RPC 2.0 HTTP operations (`getAccountInfo`, `getLatestBlockhash`, `sendTransaction`,
/// etc.).
pub mod rpc;
/// Trader state, positions, PnL, history, TWAP, and authenticated notification routes.
pub mod trader;

pub use auth::{
  CreateServiceChallenge, CreateWalletTransactionChallenge, GetAuthNonce, GetJwks, LoginPrivy,
  LoginService, LoginWallet, LoginWalletTransaction, LogoutAuthSession, RefreshAuthSession,
};
pub use body::EncodedBody;
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use codec::{
  DefaultJsonCodec, JsonCodec, SerdeJson, decode_phoenix_empty, decode_phoenix_response,
  decode_solana_rpc_response,
};
pub use exchange::{
  GetCollateralAssets, GetCommodityCalendar, GetExchangeKeys, GetExchangeSnapshot,
  GetExchangeStatus, GetExchangeView, GetMarket, GetMarketCalendar, GetMarketCalendarById,
  GetNextCommodityTransition, GetNextMarketCalendarTransition, ListMarkets,
};
pub use ix::{
  ActivateReferralTx, BuildAttachedConditionalOrder, BuildCancelConditionalOrder,
  BuildCancelStopLossOrder, BuildCollateralSwap, BuildIsolatedLimitOrder,
  BuildIsolatedLimitOrderEnhanced, BuildIsolatedLimitOrderWithConditionals,
  BuildIsolatedMarketOrder, BuildIsolatedMarketOrderEnhanced, BuildPositionConditionalOrder,
  BuildRegisterIxs, BuildStopLossOrder, CheckInvite, GetReferralActivationPermission,
  SendRegisterIxs,
};
pub use market::{
  GetCandles, GetCandlesV2, GetFundingOverview, GetFundingRates, GetMarkPrice, GetMarketStats,
  GetMarketStatsLatest, GetOrderbook, GetPriceHistory, GetTradeFills, ListFundingOverview,
  ListMarketsStatsLatest,
};
pub use operation::{EncodedRequest, HttpOperation};
pub use rpc::{
  GetAccountInfo, GetLatestBlockhash, GetMultipleAccounts, GetSignatureStatuses, SendTransaction,
  SimulateTransaction,
};
pub use trader::{
  AckNotifications, AckNotificationsUpTo, GetPosition, GetPositionEvents, GetPositionSeries,
  GetPositionTrades, GetTraderCapabilities, GetTraderCollateralHistoryV2, GetTraderFundingHistory,
  GetTraderMarketPnl, GetTraderOrdersV2, GetTraderPnl, GetTraderPortfolioValues, GetTraderState,
  GetTraderTradesV2, GetTraderTwap, GetTraderView, GetUserCollateralTotals, GetUserFundingHourly,
  GetUserLiquidationHistory, GetUserOrdersV2, GetUserTradesV2, ListNotifications,
  ListUserPositions,
};
