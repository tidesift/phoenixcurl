#![cfg(all(
  feature = "std",
  feature = "ureq",
  feature = "tungstenite",
  feature = "serde"
))]

//! Tier 0 live public read wire tests against Phoenix Eternal Mainnet (`https://perp-api.phoenix.trade`,
//! `wss://perp-api.phoenix.trade/v1/ws`) and Solana Mainnet-Beta JSON-RPC
//! (`https://api.mainnet-beta.solana.com`).
//!
//! Run manually or via `.github/workflows/live-public.yml`:
//! `cargo test -p phoenixcurl --features ureq,reqwest,tungstenite,tokio-tungstenite,strict-serde --test live_wire tier0_ -- --ignored --test-threads=1 --nocapture`

use core::time::Duration;
use std::{
  collections::{BTreeMap, BTreeSet},
  str::FromStr as _,
  thread,
  time::{Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(feature = "reqwest")]
use phoenixcurl::ReqwestHttpClient;
#[cfg(feature = "tokio-tungstenite")]
use phoenixcurl::TokioTungsteniteWsClient;
use phoenixcurl::{
  TungsteniteWsClient, UreqHttpClient,
  http::HttpClientError,
  proto::{
    EncodedBody, EncodedRequest, EndpointSurface, HttpMethod, HttpOperation,
    http::{
      CheckInvite, GetAccountInfo, GetAuthNonce, GetCandles, GetCandlesV2, GetCollateralAssets,
      GetCommodityCalendar, GetExchangeKeys, GetExchangeSnapshot, GetExchangeStatus,
      GetExchangeView, GetFundingOverview, GetFundingRates, GetJwks, GetLatestBlockhash,
      GetMarkPrice, GetMarket, GetMarketCalendar, GetMarketCalendarById, GetMarketStats,
      GetMarketStatsLatest, GetMultipleAccounts, GetNextCommodityTransition,
      GetNextMarketCalendarTransition, GetOrderbook, GetPosition, GetPositionEvents,
      GetPositionSeries, GetPositionTrades, GetReferralActivationPermission, GetSignatureStatuses,
      GetTradeFills, GetTraderCapabilities, GetTraderCollateralHistoryV2, GetTraderFundingHistory,
      GetTraderMarketPnl, GetTraderOrdersV2, GetTraderPnl, GetTraderPortfolioValues,
      GetTraderState, GetTraderTradesV2, GetTraderTwap, GetTraderView, GetUserCollateralTotals,
      GetUserFundingHourly, GetUserLiquidationHistory, GetUserOrdersV2, GetUserTradesV2,
      ListFundingOverview, ListMarkets, ListMarketsStatsLatest, ListUserPositions,
      SimulateTransaction,
    },
    ws::{L2BookState, WsEvent},
  },
  types::{
    CandleTimeframe, Commitment, MarketCalendarId, MarketSymbol, PnlResolution, PositionId,
    PositionSeriesResolution, ProgramIds, Pubkey, Signature, ThinVec, TimestampMs, TraderPdaIndex,
    Utf8Bytes, WsEncoding,
    rest::exchange::ExchangeKeys,
    rpc::JsonRpcId,
    ws::{
      WsCandlesSubscription, WsExchangeMessage, WsExchangeSubscription, WsFillsSubscription,
      WsL2BookSubscription, WsMarketStatsV2Subscription, WsOptionalSymbolSubscription,
      WsOrderbookSubscription, WsServerMessage, WsSubscription, WsTraderSubscription,
    },
  },
  ws::WsClientOptions,
};

/// Polite pacing between Phoenix Eternal REST requests.
///
/// Phoenix Eternal does not publish a numeric public REST rate-limit header in its OpenAPI spec
/// (`access-control-expose-headers: x-phoenix-ctr-hash,retry-after`). Live runs on GitHub-hosted
/// runners observed HTTP 429 (`Retry-After: 2`) at 250 ms (~240 req/min) after ~25 sequential
/// requests; pacing at 600 ms (~100 req/min) stays politely below that burst threshold while
/// keeping `Retry-After` backoff for shared runner IPs.
const PHOENIX_PACE: Duration = Duration::from_millis(600);
/// Polite pacing for the public Solana Mainnet-Beta JSON-RPC endpoint.
///
/// Solana's published public RPC limit (`https://solana.com/docs/references/clusters`) is 100
/// requests / 10 s per IP and 40 requests / 10 s per single RPC method; 500 ms (20 req / 10 s)
/// stays at or below 50% of the stricter per-method ceiling.
const RPC_PACE: Duration = Duration::from_millis(500);
/// Pacing between sequential WebSocket subscription frames.
const WS_SUB_PACE: Duration = Duration::from_millis(120);

/// Minimal valid 134-byte unsigned legacy Solana transaction (1 empty signature, header `[1, 0, 0]`,
/// 1 zeroed account key, zeroed blockhash, 0 instructions) used for read-only `simulateTransaction`
/// with `sigVerify: false, replaceRecentBlockhash: true`.
const UNSIGNED_SIMULATE_TX_B64: &str = "AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABAAABAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

fn now_millis() -> i64 {
  i64::try_from(
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap_or(Duration::ZERO)
      .as_millis(),
  )
  .unwrap_or(0)
}

fn execute_paced<Op>(
  client: &UreqHttpClient,
  op: &Op,
  pace: Duration,
) -> Result<Op::Response, String>
where
  Op: HttpOperation,
{
  thread::sleep(pace);
  for attempt in 0..3 {
    match client.execute(op) {
      Ok(resp) => return Ok(resp.into_body()),
      Err(HttpClientError::Decode(failed))
        if failed.response().status_code() == 429 && attempt < 2 =>
      {
        let wait = failed
          .response()
          .retry_after()
          .unwrap_or(Duration::from_secs(3))
          .min(Duration::from_secs(10));
        eprintln!(
          "  [backoff] HTTP 429 (attempt {}), sleeping {wait:?} before retry",
          attempt + 1
        );
        thread::sleep(wait);
      }
      Err(err) => return Err(format!("{err}")),
    }
  }
  unreachable!("retry loop always returns on final attempt")
}

/// Extracts candidate Base58 Solana public keys from a JSON-RPC `getTransaction` response body
/// without pulling in an external JSON crate in integration tests.
fn extract_pubkeys_from_tx_json(body: &str) -> Vec<Pubkey> {
  let mut out = Vec::new();
  let mut seen = BTreeSet::new();
  let bytes = body.as_bytes();
  let mut i = 0;
  while i < bytes.len() {
    if bytes[i] == b'"' {
      let start = i + 1;
      let mut end = start;
      while end < bytes.len() && bytes[end] != b'"' {
        if bytes[end] == b'\\' && end + 1 < bytes.len() {
          end += 2;
        } else {
          end += 1;
        }
      }
      if end < bytes.len() {
        let len = end - start;
        if (32..=44).contains(&len)
          && let Ok(slice) = core::str::from_utf8(&bytes[start..end])
          && let Ok(pk) = Pubkey::from_str(slice)
          && seen.insert(pk)
        {
          out.push(pk);
        }
        i = end + 1;
        continue;
      }
    }
    i += 1;
  }
  out
}

/// Dynamically discovers an active `(trader_pda, authority, pda_index, optional_position_id)`
/// from live mainnet fill transactions via read-only `getTransaction` + `GetTraderView` +
/// `ListUserPositions` (zero hardcoded trader addresses).
struct LiveTraderTarget {
  trader_pda: Pubkey,
  authority: Pubkey,
  pda_index: TraderPdaIndex,
  position_id: Option<PositionId>,
}

fn discover_live_trader(
  client: &UreqHttpClient,
  keys: Option<&ExchangeKeys>,
  fill_signatures: &[Signature],
  known_market_pubkeys: &BTreeSet<Pubkey>,
) -> Option<LiveTraderTarget> {
  let mut skip = known_market_pubkeys.clone();
  skip.insert(ProgramIds::PROD_PHOENIX);
  skip.insert(ProgramIds::PROD_LOG_AUTHORITY);
  skip.insert(ProgramIds::PROD_GLOBAL_CONFIG);
  skip.insert(ProgramIds::SYSTEM);
  skip.insert(ProgramIds::CANONICAL_USDC_MINT);
  skip.insert(ProgramIds::PHOENIX_USDC_MINT);
  skip.insert(ProgramIds::FLIGHT);
  skip.insert(ProgramIds::EMBER);
  skip.insert(ProgramIds::HAWKEYE);
  skip.insert(ProgramIds::FLICKER);
  if let Some(k) = keys {
    skip.insert(k.global_config());
    skip.insert(k.canonical_mint());
    skip.insert(k.global_vault());
    skip.insert(k.perp_asset_map());
    skip.insert(k.withdraw_queue());
    for g in k.global_trader_index() {
      skip.insert(*g);
    }
    for a in k.active_trader_buffer() {
      skip.insert(*a);
    }
  }

  let mut fallback: Option<LiveTraderTarget> = None;
  let mut tried_candidates = BTreeSet::new();

  for sig in fill_signatures.iter().take(4) {
    thread::sleep(RPC_PACE);
    let payload = format!(
      r#"{{"jsonrpc":"2.0","id":900,"method":"getTransaction","params":["{sig}",{{"encoding":"json","maxSupportedTransactionVersion":0}}]}}"#
    );
    let req = EncodedRequest::new(
      EndpointSurface::SolanaRpc,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(payload.into_bytes()),
      false,
      1,
    );
    let raw_resp = match client.send_encoded(&req) {
      Ok(resp) if resp.status_code() == 429 => {
        let wait = resp
          .retry_after()
          .unwrap_or(Duration::from_secs(3))
          .min(Duration::from_secs(10));
        eprintln!("  [backoff] getTransaction HTTP 429, sleeping {wait:?} before single retry");
        thread::sleep(wait);
        match client.send_encoded(&req) {
          Ok(retry) => retry,
          Err(_) => continue,
        }
      }
      Ok(resp) => resp,
      Err(_) => continue,
    };
    if raw_resp.status_code() != 200 {
      continue;
    }
    let body = String::from_utf8_lossy(raw_resp.body());
    for pk in extract_pubkeys_from_tx_json(&body) {
      if skip.contains(&pk) || !tried_candidates.insert(pk) {
        continue;
      }
      if tried_candidates.len() > 24 {
        break;
      }
      let Ok(view) = execute_paced(client, &GetTraderView::new(pk), PHOENIX_PACE) else {
        continue;
      };
      let authority = view.authority();
      let trader_pda = view.trader_key();
      let pda_index = view.trader_pda_index();
      let pos_id = execute_paced(
        client,
        &ListUserPositions::new(authority, pda_index).with_limit(5),
        PHOENIX_PACE,
      )
      .ok()
      .and_then(|resp| resp.data().first().map(|p| p.position_id().clone()));

      if pos_id.is_some() {
        return Some(LiveTraderTarget {
          trader_pda,
          authority,
          pda_index,
          position_id: pos_id,
        });
      }
      if fallback.is_none() {
        fallback = Some(LiveTraderTarget {
          trader_pda,
          authority,
          pda_index,
          position_id: None,
        });
      }
    }
  }

  fallback
}

#[ignore = "live mainnet network test (run via live-public workflow or --ignored)"]
#[test]
fn tier0_public_rest_strict_serde() {
  let client = UreqHttpClient::mainnet();
  let mut errors: Vec<String> = Vec::new();
  let mut ok_count: usize = 0;

  macro_rules! check {
    ($name:expr, $res:expr) => {
      match $res {
        Ok(val) => {
          ok_count += 1;
          eprintln!("  [ok] {}", $name);
          Some(val)
        }
        Err(err) => {
          eprintln!("  [FAIL] {}: {}", $name, err);
          errors.push(format!("{}: {}", $name, err));
          None
        }
      }
    };
  }

  // -------------------------------------------------------------------------
  // 1. Exchange discovery (12 ops)
  // -------------------------------------------------------------------------
  let _status = check!(
    "GetExchangeStatus",
    execute_paced(&client, &GetExchangeStatus, PHOENIX_PACE)
  );
  let exchange_keys = check!(
    "GetExchangeKeys",
    execute_paced(&client, &GetExchangeKeys, PHOENIX_PACE)
  );
  let _exchange_view = check!(
    "GetExchangeView",
    execute_paced(&client, &GetExchangeView, PHOENIX_PACE)
  );
  let _exchange_snapshot = check!(
    "GetExchangeSnapshot",
    execute_paced(&client, &GetExchangeSnapshot, PHOENIX_PACE)
  );
  let _collateral_assets = check!(
    "GetCollateralAssets",
    execute_paced(&client, &GetCollateralAssets, PHOENIX_PACE)
  );
  let markets = check!(
    "ListMarkets",
    execute_paced(&client, &ListMarkets, PHOENIX_PACE)
  );

  let mut active_symbol = MarketSymbol::from_static("SOL");
  let mut calendar_symbol = MarketSymbol::from_static("AAPL");
  let mut calendar_id = MarketCalendarId::from_static("cme_commodities");
  let mut known_market_pubkeys = BTreeSet::new();

  if let Some(ref mkts) = markets {
    for m in mkts.iter() {
      known_market_pubkeys.insert(m.market_pubkey());
      known_market_pubkeys.insert(m.spline_pubkey());
    }
    if let Some(found) = mkts
      .iter()
      .find(|m| m.symbol() == "SOL" && m.market_status().as_str() == "active")
      .or_else(|| mkts.iter().find(|m| m.market_status().as_str() == "active"))
    {
      active_symbol = found.symbol().clone();
    }
    if let Some((sym, cid)) = mkts.iter().find_map(|m| {
      let cal = m.metadata()?.calendar()?;
      Some((m.symbol().clone(), cal.id().clone()))
    }) {
      calendar_symbol = sym;
      calendar_id = cid;
    }
  }
  eprintln!(
    "  [discover] active_symbol={active_symbol} calendar_symbol={calendar_symbol} calendar_id={calendar_id}"
  );

  let _market = check!(
    "GetMarket",
    execute_paced(
      &client,
      &GetMarket::new(active_symbol.clone()),
      PHOENIX_PACE
    )
  );
  let _comm_cal = check!(
    "GetCommodityCalendar",
    execute_paced(&client, &GetCommodityCalendar, PHOENIX_PACE)
  );
  let _comm_next = check!(
    "GetNextCommodityTransition",
    execute_paced(&client, &GetNextCommodityTransition, PHOENIX_PACE)
  );
  let _mkt_cal = check!(
    "GetMarketCalendar",
    execute_paced(
      &client,
      &GetMarketCalendar::new(calendar_symbol.clone()),
      PHOENIX_PACE
    )
  );
  let _mkt_next = check!(
    "GetNextMarketCalendarTransition",
    execute_paced(
      &client,
      &GetNextMarketCalendarTransition::new(calendar_symbol),
      PHOENIX_PACE
    )
  );
  let _cal_by_id = check!(
    "GetMarketCalendarById",
    execute_paced(
      &client,
      &GetMarketCalendarById::new(calendar_id),
      PHOENIX_PACE
    )
  );

  // -------------------------------------------------------------------------
  // 2. Market data reads (11 ops)
  // -------------------------------------------------------------------------
  if let Some(ob) = check!(
    "GetOrderbook",
    execute_paced(
      &client,
      &GetOrderbook::new(active_symbol.clone()).with_include_splines(true),
      PHOENIX_PACE
    )
  ) {
    let mut book = L2BookState::new(active_symbol.clone());
    assert!(
      book.apply_rest_snapshot(&ob),
      "L2BookState should accept REST orderbook snapshot for {active_symbol}"
    );
  }

  let _stats_latest_all = check!(
    "ListMarketsStatsLatest",
    execute_paced(&client, &ListMarketsStatsLatest, PHOENIX_PACE)
  );
  let _stats_hist = check!(
    "GetMarketStats",
    execute_paced(
      &client,
      &GetMarketStats::new(active_symbol.clone()).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _stats_latest = check!(
    "GetMarketStatsLatest",
    execute_paced(
      &client,
      &GetMarketStatsLatest::new(active_symbol.clone()),
      PHOENIX_PACE
    )
  );
  let _mark_price = check!(
    "GetMarkPrice",
    execute_paced(
      &client,
      &GetMarkPrice::new(active_symbol.clone()),
      PHOENIX_PACE
    )
  );
  let fills = check!(
    "GetTradeFills",
    execute_paced(
      &client,
      &GetTradeFills::new(active_symbol.clone()).with_limit(10),
      PHOENIX_PACE
    )
  );

  let now_ms = now_millis();
  let _candles = check!(
    "GetCandles",
    execute_paced(
      &client,
      &GetCandles::new(active_symbol.clone(), CandleTimeframe::H1).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _candles_v2 = check!(
    "GetCandlesV2",
    execute_paced(
      &client,
      &GetCandlesV2::new(active_symbol.clone(), CandleTimeframe::H1)
        .with_from(TimestampMs::new(now_ms.saturating_sub(86_400_000)))
        .with_to(TimestampMs::new(now_ms))
        .with_limit(5),
      PHOENIX_PACE
    )
  );
  let _funding_overview_all = check!(
    "ListFundingOverview",
    execute_paced(
      &client,
      &ListFundingOverview::new().with_per_market_limit(3),
      PHOENIX_PACE
    )
  );
  let _funding_overview_one = check!(
    "GetFundingOverview",
    execute_paced(
      &client,
      &GetFundingOverview::new(active_symbol.clone()).with_per_market_limit(5),
      PHOENIX_PACE
    )
  );
  let _funding_rates = check!(
    "GetFundingRates",
    execute_paced(
      &client,
      &GetFundingRates::new(active_symbol).with_limit(5),
      PHOENIX_PACE
    )
  );

  let fill_signatures: Vec<Signature> = fills
    .as_ref()
    .map(|f| f.data().iter().map(|r| r.transaction_signature()).collect())
    .unwrap_or_default();

  // -------------------------------------------------------------------------
  // 3. Trader reads (21 ops) via dynamic discovery from recent mainnet fills
  // -------------------------------------------------------------------------
  let _caps = check!(
    "GetTraderCapabilities",
    execute_paced(&client, &GetTraderCapabilities, PHOENIX_PACE)
  );

  let discovered = discover_live_trader(
    &client,
    exchange_keys.as_ref(),
    &fill_signatures,
    &known_market_pubkeys,
  );

  let Some(target) = discovered else {
    errors.push(String::from(
      "dynamic trader discovery failed to locate an active Trader PDA from recent mainnet fills",
    ));
    panic!(
      "tier0_public_rest_strict_serde failed ({} ok, {} errors):\n{}",
      ok_count,
      errors.len(),
      errors.join("\n")
    );
  };

  let authority = target.authority;
  let trader_pda = target.trader_pda;
  let pda_index = target.pda_index;
  eprintln!(
    "  [discover] trader_pda={trader_pda} authority={authority} pda_index={pda_index} has_pos={}",
    target.position_id.is_some()
  );

  let _trader_view = check!(
    "GetTraderView",
    execute_paced(&client, &GetTraderView::new(trader_pda), PHOENIX_PACE)
  );
  let _trader_state = check!(
    "GetTraderState",
    execute_paced(
      &client,
      &GetTraderState::new(authority).with_trader_pda_index(pda_index),
      PHOENIX_PACE
    )
  );
  let _trader_twap = check!(
    "GetTraderTwap",
    execute_paced(
      &client,
      &GetTraderTwap::new(authority).with_trader_pda_index(pda_index),
      PHOENIX_PACE
    )
  );
  let user_positions = check!(
    "ListUserPositions",
    execute_paced(
      &client,
      &ListUserPositions::new(authority, pda_index).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _trader_pnl = check!(
    "GetTraderPnl",
    execute_paced(
      &client,
      &GetTraderPnl::new(trader_pda).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _trader_mkt_pnl = check!(
    "GetTraderMarketPnl",
    execute_paced(
      &client,
      &GetTraderMarketPnl::new(trader_pda, PnlResolution::H1).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _trader_portfolio = check!(
    "GetTraderPortfolioValues",
    execute_paced(
      &client,
      &GetTraderPortfolioValues::new(trader_pda, PnlResolution::H1).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _collateral_totals = check!(
    "GetUserCollateralTotals",
    execute_paced(
      &client,
      &GetUserCollateralTotals::new(authority),
      PHOENIX_PACE
    )
  );
  let _liq_hist = check!(
    "GetUserLiquidationHistory",
    execute_paced(
      &client,
      &GetUserLiquidationHistory::new(authority).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _funding_hist = check!(
    "GetTraderFundingHistory",
    execute_paced(
      &client,
      &GetTraderFundingHistory::new(authority).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _funding_hourly = check!(
    "GetUserFundingHourly",
    execute_paced(
      &client,
      &GetUserFundingHourly::new(authority).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _coll_hist_v2 = check!(
    "GetTraderCollateralHistoryV2",
    execute_paced(
      &client,
      &GetTraderCollateralHistoryV2::new(authority, 5),
      PHOENIX_PACE
    )
  );
  let _user_trades_v2 = check!(
    "GetUserTradesV2",
    execute_paced(
      &client,
      &GetUserTradesV2::new(authority, pda_index).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _trader_trades_v2 = check!(
    "GetTraderTradesV2",
    execute_paced(
      &client,
      &GetTraderTradesV2::new(trader_pda).with_limit(5),
      PHOENIX_PACE
    )
  );
  let _user_orders_v2 = check!(
    "GetUserOrdersV2",
    execute_paced(&client, &GetUserOrdersV2::new(authority, 5), PHOENIX_PACE)
  );
  let _trader_orders_v2 = check!(
    "GetTraderOrdersV2",
    execute_paced(
      &client,
      &GetTraderOrdersV2::new(trader_pda, 5),
      PHOENIX_PACE
    )
  );

  let position_id = target.position_id.or_else(|| {
    user_positions
      .as_ref()
      .and_then(|resp| resp.data().first().map(|p| p.position_id().clone()))
  });

  if let Some(pos_id) = position_id {
    let _pos = check!(
      "GetPosition",
      execute_paced(&client, &GetPosition::new(pos_id.clone()), PHOENIX_PACE)
    );
    let _pos_events = check!(
      "GetPositionEvents",
      execute_paced(
        &client,
        &GetPositionEvents::new(authority, pos_id.clone(), pda_index).with_limit(5),
        PHOENIX_PACE
      )
    );
    let _pos_trades = check!(
      "GetPositionTrades",
      execute_paced(
        &client,
        &GetPositionTrades::new(authority, pos_id.clone(), pda_index).with_limit(5),
        PHOENIX_PACE
      )
    );
    let _pos_series = check!(
      "GetPositionSeries",
      execute_paced(
        &client,
        &GetPositionSeries::new(authority, pos_id, pda_index)
          .with_resolution(PositionSeriesResolution::H1),
        PHOENIX_PACE
      )
    );
  } else {
    errors.push(String::from(
      "GetPosition/GetPositionEvents/GetPositionTrades/GetPositionSeries: discovered trader had no positions",
    ));
  }

  // -------------------------------------------------------------------------
  // 4. Public Auth, Invite & Referral reads (4 ops)
  // -------------------------------------------------------------------------
  let _nonce = check!(
    "GetAuthNonce",
    execute_paced(&client, &GetAuthNonce::new(authority), PHOENIX_PACE)
  );
  let _jwks = check!("GetJwks", execute_paced(&client, &GetJwks, PHOENIX_PACE));
  let _invite = check!(
    "CheckInvite",
    execute_paced(&client, &CheckInvite::new(authority), PHOENIX_PACE)
  );
  let _ref_perm = check!(
    "GetReferralActivationPermission",
    execute_paced(&client, &GetReferralActivationPermission, PHOENIX_PACE)
  );

  // -------------------------------------------------------------------------
  // 5. Solana Mainnet-Beta JSON-RPC public reads (5 ops)
  // -------------------------------------------------------------------------
  let global_config = exchange_keys
    .as_ref()
    .map(|k| k.global_config())
    .unwrap_or(ProgramIds::PROD_GLOBAL_CONFIG);
  let perp_asset_map = exchange_keys
    .as_ref()
    .map(|k| k.perp_asset_map())
    .unwrap_or(ProgramIds::PROD_PHOENIX);
  let sample_sig = fill_signatures.first().copied().unwrap_or(Signature::ZERO);

  let _acct_info = check!(
    "GetAccountInfo",
    execute_paced(
      &client,
      &GetAccountInfo::new(JsonRpcId::new(1), global_config).with_commitment(Commitment::Confirmed),
      RPC_PACE
    )
  );
  let _multi_accts = check!(
    "GetMultipleAccounts",
    execute_paced(
      &client,
      &GetMultipleAccounts::new(
        JsonRpcId::new(2),
        ThinVec::from_slice(&[global_config, perp_asset_map]),
      )
      .with_commitment(Commitment::Confirmed),
      RPC_PACE
    )
  );
  let _blockhash = check!(
    "GetLatestBlockhash",
    execute_paced(
      &client,
      &GetLatestBlockhash::new(JsonRpcId::new(3)).with_commitment(Commitment::Confirmed),
      RPC_PACE
    )
  );
  let _sig_statuses = check!(
    "GetSignatureStatuses",
    execute_paced(
      &client,
      &GetSignatureStatuses::new(JsonRpcId::new(4), ThinVec::from_slice(&[sample_sig]))
        .with_search_transaction_history(true),
      RPC_PACE
    )
  );
  let _sim_tx = check!(
    "SimulateTransaction",
    execute_paced(
      &client,
      &SimulateTransaction::new(
        JsonRpcId::new(5),
        Utf8Bytes::from_static(UNSIGNED_SIMULATE_TX_B64),
      )
      .with_sig_verify(false)
      .with_replace_recent_blockhash(true),
      RPC_PACE
    )
  );

  eprintln!(
    "tier0_public_rest_strict_serde summary: {ok_count}/53 succeeded, {} errors",
    errors.len()
  );
  assert!(
    errors.is_empty(),
    "tier0_public_rest_strict_serde failures ({}):\n{}",
    errors.len(),
    errors.join("\n")
  );
  assert_eq!(
    ok_count, 53,
    "expected all 53 public read operations to pass"
  );
}

#[cfg(feature = "reqwest")]
#[ignore = "live mainnet network test (run via live-public workflow or --ignored)"]
#[tokio::test]
async fn tier0_public_rest_strict_serde_async() {
  let client = ReqwestHttpClient::mainnet();
  let mut errors: Vec<String> = Vec::new();
  let mut ok_count: usize = 0;

  async fn run_async<Op: HttpOperation>(
    client: &ReqwestHttpClient,
    op: &Op,
    pace: Duration,
  ) -> Result<Op::Response, String> {
    tokio::time::sleep(pace).await;
    for attempt in 0..3 {
      match client.execute(op).await {
        Ok(resp) => return Ok(resp.into_body()),
        Err(HttpClientError::Decode(failed))
          if failed.response().status_code() == 429 && attempt < 2 =>
        {
          let wait = failed
            .response()
            .retry_after()
            .unwrap_or(Duration::from_secs(3))
            .min(Duration::from_secs(10));
          tokio::time::sleep(wait).await;
        }
        Err(e) => return Err(format!("{e}")),
      }
    }
    unreachable!("retry loop always returns on final attempt")
  }

  macro_rules! check_async {
    ($name:expr, $op:expr, $pace:expr) => {
      match run_async(&client, &$op, $pace).await {
        Ok(val) => {
          ok_count += 1;
          eprintln!("  [async ok] {}", $name);
          Some(val)
        }
        Err(err) => {
          eprintln!("  [async FAIL] {}: {}", $name, err);
          errors.push(format!("async {}: {}", $name, err));
          None
        }
      }
    };
  }

  let _ = check_async!("GetExchangeStatus", GetExchangeStatus, PHOENIX_PACE);
  let keys = check_async!("GetExchangeKeys", GetExchangeKeys, PHOENIX_PACE);
  let _ = check_async!("GetExchangeView", GetExchangeView, PHOENIX_PACE);
  let _ = check_async!("GetCollateralAssets", GetCollateralAssets, PHOENIX_PACE);
  let markets = check_async!("ListMarkets", ListMarkets, PHOENIX_PACE);
  let symbol = markets
    .as_ref()
    .and_then(|mkts| {
      mkts
        .iter()
        .find(|m| m.symbol() == "SOL" && m.market_status().as_str() == "active")
        .or_else(|| mkts.iter().find(|m| m.market_status().as_str() == "active"))
        .map(|m| m.symbol().clone())
    })
    .unwrap_or_else(|| MarketSymbol::from_static("SOL"));

  let _ = check_async!(
    "GetOrderbook",
    GetOrderbook::new(symbol.clone()),
    PHOENIX_PACE
  );
  let _ = check_async!(
    "GetMarketStatsLatest",
    GetMarketStatsLatest::new(symbol.clone()),
    PHOENIX_PACE
  );
  let _ = check_async!("GetMarkPrice", GetMarkPrice::new(symbol), PHOENIX_PACE);
  let _ = check_async!("GetTraderCapabilities", GetTraderCapabilities, PHOENIX_PACE);
  let _ = check_async!("GetJwks", GetJwks, PHOENIX_PACE);
  let _ = check_async!(
    "GetReferralActivationPermission",
    GetReferralActivationPermission,
    PHOENIX_PACE
  );

  let global_config = keys
    .as_ref()
    .map(|k| k.global_config())
    .unwrap_or(ProgramIds::PROD_GLOBAL_CONFIG);
  let _ = check_async!(
    "GetLatestBlockhash",
    GetLatestBlockhash::new(JsonRpcId::new(10)).with_commitment(Commitment::Confirmed),
    RPC_PACE
  );
  let _ = check_async!(
    "GetAccountInfo",
    GetAccountInfo::new(JsonRpcId::new(11), global_config).with_commitment(Commitment::Confirmed),
    RPC_PACE
  );

  eprintln!(
    "tier0_public_rest_strict_serde_async summary: {ok_count} succeeded, {} errors",
    errors.len()
  );
  assert!(
    errors.is_empty(),
    "tier0_public_rest_strict_serde_async failures:\n{}",
    errors.join("\n")
  );
}

#[ignore = "live mainnet network test (run via live-public workflow or --ignored)"]
#[test]
fn tier0_public_ws_sync_strict_serde() {
  // Dynamically discover active market symbol and active trader authority.
  let http = UreqHttpClient::mainnet();
  let keys = execute_paced(&http, &GetExchangeKeys, PHOENIX_PACE).ok();
  let markets = execute_paced(&http, &ListMarkets, PHOENIX_PACE).ok();
  let mut known_market_pubkeys = BTreeSet::new();
  let mut symbol = MarketSymbol::from_static("SOL");
  if let Some(ref mkts) = markets {
    for m in mkts.iter() {
      known_market_pubkeys.insert(m.market_pubkey());
      known_market_pubkeys.insert(m.spline_pubkey());
    }
    if let Some(found) = mkts
      .iter()
      .find(|m| m.symbol() == "SOL" && m.market_status().as_str() == "active")
      .or_else(|| mkts.iter().find(|m| m.market_status().as_str() == "active"))
    {
      symbol = found.symbol().clone();
    }
  }
  let fill_sigs: Vec<Signature> = execute_paced(
    &http,
    &GetTradeFills::new(symbol.clone()).with_limit(5),
    PHOENIX_PACE,
  )
  .map(|r| r.data().iter().map(|f| f.transaction_signature()).collect())
  .unwrap_or_default();

  let (authority, pda_index) =
    discover_live_trader(&http, keys.as_ref(), &fill_sigs, &known_market_pubkeys)
      .map(|t| (t.authority, t.pda_index))
      .unwrap_or((ProgramIds::PROD_LOG_AUTHORITY, TraderPdaIndex::new(0)));

  let mut ws = TungsteniteWsClient::connect_default(&WsClientOptions::mainnet())
    .expect("connect Phoenix mainnet WS (sync)");

  let l2_sub = WsSubscription::L2Book(WsL2BookSubscription::new(symbol.clone()));
  let subs = [
    WsSubscription::Exchange(WsExchangeSubscription::default()),
    l2_sub.clone(),
    WsSubscription::Orderbook(WsOrderbookSubscription::new(symbol.clone())),
    WsSubscription::AllMids,
    WsSubscription::MarketStatsV2(
      WsMarketStatsV2Subscription::new().with_symbols(ThinVec::from_slice(&[symbol.clone()])),
    ),
    WsSubscription::SpotCollateralStats,
    WsSubscription::MarkPrice(WsOptionalSymbolSubscription::new().with_symbol(symbol.clone())),
    WsSubscription::FundingRate(WsOptionalSymbolSubscription::new().with_symbol(symbol.clone())),
    WsSubscription::Fills(WsFillsSubscription::new()),
    WsSubscription::Trades(WsOptionalSymbolSubscription::new()),
    WsSubscription::Candles(WsCandlesSubscription::new(
      symbol.clone(),
      CandleTimeframe::M1,
    )),
    WsSubscription::Market(WsOptionalSymbolSubscription::new().with_symbol(symbol.clone())),
    WsSubscription::TraderState(WsTraderSubscription::new(authority, pda_index)),
    WsSubscription::Twap(WsTraderSubscription::new(authority, pda_index)),
  ];

  for sub in &subs {
    ws.subscribe(sub.clone())
      .unwrap_or_else(|e| panic!("subscribe {}: {e}", sub.channel_name()));
    thread::sleep(WS_SUB_PACE);
  }

  let mut acked = BTreeSet::<String>::new();
  let mut data_counts = BTreeMap::<String, usize>::new();
  let mut book = L2BookState::new(symbol.clone());
  let mut l2_applied = false;
  let mut ob_applied = false;
  let mut saw_encoded_exchange = false;
  let mut errors: Vec<String> = Vec::new();

  let required_push = [
    "exchange",
    "l2Book",
    "orderbook",
    "allMids",
    "marketStatsV2",
    "spotCollateralStats",
    "markPrice",
    "candle",
    "traderState",
    "twap",
  ];

  let deadline = Instant::now() + Duration::from_secs(20);
  while Instant::now() < deadline {
    let all_acked = acked.len() >= subs.len();
    let all_required_pushed = required_push
      .iter()
      .all(|ch| data_counts.get(*ch).copied().unwrap_or(0) > 0);
    if all_acked && all_required_pushed {
      break;
    }

    match ws.next_event(Some(Duration::from_millis(500))) {
      Ok(None) | Ok(Some(WsEvent::Connected)) => {}
      Ok(Some(WsEvent::SubscriptionStatus(st))) => {
        if st.status().as_str() == "subscribed" {
          acked.insert(st.subscription().channel_name().to_owned());
        }
      }
      Ok(Some(WsEvent::ServerError(err))) => {
        errors.push(format!("server error frame: {}", err.error()));
      }
      Ok(Some(WsEvent::Message(msg))) => {
        let ch = msg.channel_name().to_owned();
        *data_counts.entry(ch).or_insert(0) += 1;
        match msg.as_ref() {
          WsServerMessage::L2Book(l2) => {
            if book.apply_l2_book(l2) {
              l2_applied = true;
            }
          }
          WsServerMessage::Orderbook(ob) => {
            if book.apply_orderbook(ob) {
              ob_applied = true;
            }
          }
          WsServerMessage::Exchange(ex) => {
            if matches!(ex.as_ref(), WsExchangeMessage::EncodedSnapshot(_)) {
              saw_encoded_exchange = true;
            }
          }
          _ => {}
        }
      }
      Ok(Some(WsEvent::ExchangeSequenceGap(_))) | Ok(Some(WsEvent::Disconnected)) => {}
      Ok(Some(_)) => {}
      Err(err) => {
        errors.push(format!("sync WS decode/transport error: {err}"));
        break;
      }
    }
  }

  // Verify unsubscribe lifecycle ack.
  ws.unsubscribe(&l2_sub).expect("unsubscribe l2Book");
  let mut saw_unsub = false;
  let unsub_deadline = Instant::now() + Duration::from_secs(5);
  while Instant::now() < unsub_deadline && !saw_unsub {
    match ws.next_event(Some(Duration::from_millis(400))) {
      Ok(Some(WsEvent::SubscriptionStatus(st)))
        if st.status().as_str() == "unsubscribed" && st.subscription() == &l2_sub =>
      {
        saw_unsub = true;
      }
      Ok(_) => {}
      Err(err) => {
        errors.push(format!("sync WS unsubscribe read error: {err}"));
        break;
      }
    }
  }
  let _ = ws.close();

  eprintln!(
    "tier0_public_ws_sync_strict_serde: acked={}/{} l2_applied={l2_applied} ob_applied={ob_applied} encoded_exchange={saw_encoded_exchange} unsub_ack={saw_unsub} counts={data_counts:?}",
    acked.len(),
    subs.len()
  );

  for ch in required_push {
    if data_counts.get(ch).copied().unwrap_or(0) == 0 {
      errors.push(format!("missing live push frame for channel `{ch}`"));
    }
  }
  if acked.len() < subs.len() {
    errors.push(format!(
      "expected {} subscription acks, got {} ({:?})",
      subs.len(),
      acked.len(),
      acked
    ));
  }
  if !l2_applied {
    errors.push(String::from(
      "L2BookState::apply_l2_book never accepted a live frame",
    ));
  }
  if !ob_applied {
    errors.push(String::from(
      "L2BookState::apply_orderbook never accepted a live frame",
    ));
  }
  if !saw_encoded_exchange {
    errors.push(String::from(
      "expected WsExchangeMessage::EncodedSnapshot on default exchange subscription",
    ));
  }
  if !saw_unsub {
    errors.push(String::from(
      "missing SubscriptionStatus(unsubscribed) acknowledgement for l2Book",
    ));
  }
  assert!(
    errors.is_empty(),
    "tier0_public_ws_sync_strict_serde failures:\n{}",
    errors.join("\n")
  );
}

#[cfg(feature = "tokio-tungstenite")]
#[ignore = "live mainnet network test (run via live-public workflow or --ignored)"]
#[tokio::test]
async fn tier0_public_ws_async_strict_serde() {
  #[cfg(feature = "reqwest")]
  let discovered_markets = ReqwestHttpClient::mainnet()
    .execute(&ListMarkets)
    .await
    .ok()
    .map(|resp| resp.into_body());
  #[cfg(not(feature = "reqwest"))]
  let discovered_markets =
    execute_paced(&UreqHttpClient::mainnet(), &ListMarkets, PHOENIX_PACE).ok();
  let symbol = discovered_markets
    .as_ref()
    .and_then(|mkts| {
      mkts
        .iter()
        .find(|m| m.symbol() == "SOL" && m.market_status().as_str() == "active")
        .or_else(|| mkts.iter().find(|m| m.market_status().as_str() == "active"))
        .map(|m| m.symbol().clone())
    })
    .unwrap_or_else(|| MarketSymbol::from_static("SOL"));
  let mut ws = TokioTungsteniteWsClient::connect_default(&WsClientOptions::mainnet())
    .await
    .expect("connect Phoenix mainnet WS (async)");

  let exchange_json_sub =
    WsSubscription::Exchange(WsExchangeSubscription::new().with_encoding(WsEncoding::Json));
  let l2_sub = WsSubscription::L2Book(WsL2BookSubscription::new(symbol.clone()));
  let mids_sub = WsSubscription::AllMids;
  let mark_sub =
    WsSubscription::MarkPrice(WsOptionalSymbolSubscription::new().with_symbol(symbol.clone()));

  for sub in [&exchange_json_sub, &l2_sub, &mids_sub, &mark_sub] {
    ws.subscribe(sub.clone())
      .await
      .unwrap_or_else(|e| panic!("async subscribe {}: {e}", sub.channel_name()));
    tokio::time::sleep(WS_SUB_PACE).await;
  }

  let mut saw_json_exchange = false;
  let mut saw_l2 = false;
  let mut saw_mids = false;
  let mut saw_mark = false;
  let mut acked = BTreeSet::<String>::new();
  let mut errors = Vec::<String>::new();

  let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
  while tokio::time::Instant::now() < deadline {
    if acked.len() >= 4 && saw_json_exchange && saw_l2 && saw_mids && saw_mark {
      break;
    }
    match tokio::time::timeout(Duration::from_secs(3), ws.next_event()).await {
      Ok(Ok(WsEvent::Connected)) => {}
      Ok(Ok(WsEvent::SubscriptionStatus(st))) => {
        if st.status().as_str() == "subscribed" {
          acked.insert(st.subscription().channel_name().to_owned());
        }
      }
      Ok(Ok(WsEvent::ServerError(err))) => {
        errors.push(format!("async server error: {}", err.error()));
      }
      Ok(Ok(WsEvent::Message(msg))) => match msg.as_ref() {
        WsServerMessage::Exchange(ex) => {
          if matches!(ex.as_ref(), WsExchangeMessage::Snapshot(_)) {
            saw_json_exchange = true;
          }
        }
        WsServerMessage::L2Book(_) => saw_l2 = true,
        WsServerMessage::AllMids(_) => saw_mids = true,
        WsServerMessage::MarkPrice(_) => saw_mark = true,
        _ => {}
      },
      Ok(Ok(_)) => {}
      Ok(Err(err)) => {
        errors.push(format!("async WS error: {err}"));
        break;
      }
      Err(_) => {}
    }
  }

  ws.unsubscribe(&mids_sub)
    .await
    .expect("async unsubscribe allMids");
  let mut saw_unsub = false;
  let unsub_deadline = tokio::time::Instant::now() + Duration::from_secs(5);
  while tokio::time::Instant::now() < unsub_deadline && !saw_unsub {
    match tokio::time::timeout(Duration::from_secs(2), ws.next_event()).await {
      Ok(Ok(WsEvent::SubscriptionStatus(st)))
        if st.status().as_str() == "unsubscribed" && st.subscription() == &mids_sub =>
      {
        saw_unsub = true;
      }
      Ok(Ok(_)) => {}
      Ok(Err(err)) => {
        errors.push(format!("async unsubscribe read error: {err}"));
        break;
      }
      Err(_) => {}
    }
  }
  let _ = ws.close().await;

  eprintln!(
    "tier0_public_ws_async_strict_serde: acked={}/4 json_exchange={saw_json_exchange} l2={saw_l2} mids={saw_mids} mark={saw_mark} unsub_ack={saw_unsub}",
    acked.len()
  );

  if !saw_json_exchange {
    errors.push(String::from(
      "missing decoded WsExchangeMessage::Snapshot on async WS exchange (json) subscription",
    ));
  }
  if !saw_l2 {
    errors.push(String::from("missing l2Book frame on async WS"));
  }
  if !saw_mids {
    errors.push(String::from("missing allMids frame on async WS"));
  }
  if !saw_mark {
    errors.push(String::from("missing markPrice frame on async WS"));
  }
  if !saw_unsub {
    errors.push(String::from(
      "missing unsubscribe ack for allMids on async WS",
    ));
  }
  assert!(
    errors.is_empty(),
    "tier0_public_ws_async_strict_serde failures:\n{}",
    errors.join("\n")
  );
}
