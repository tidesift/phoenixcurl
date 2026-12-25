#![cfg(all(feature = "std", not(miri)))]

//! Offline CI guard verifying that 100% of `phoenixcurl-proto` HTTP operations are explicitly
//! partitioned into `LIVE_PUBLIC_READ_OPS` / `ACCOUNT_REQUIRED_OPS` / `EXCLUDED_OPS` and that
//! `phoenixcurl/tests/live_wire.rs` exercises every public read operation (and every public
//! WebSocket subscription channel) while calling zero mutating/excluded operations.

use std::{
  collections::BTreeSet,
  fs,
  path::{Path, PathBuf},
};

/// Public read operations executed live under `strict-serde` in `tests/live_wire.rs` (53 ops).
const LIVE_PUBLIC_READ_OPS: &[&str] = &[
  // Auth public reads (2)
  "GetAuthNonce",
  "GetJwks",
  // Exchange & calendar reads (12)
  "GetCollateralAssets",
  "GetCommodityCalendar",
  "GetExchangeKeys",
  "GetExchangeSnapshot",
  "GetExchangeStatus",
  "GetExchangeView",
  "GetMarket",
  "GetMarketCalendar",
  "GetMarketCalendarById",
  "GetNextCommodityTransition",
  "GetNextMarketCalendarTransition",
  "ListMarkets",
  // Market data reads (11)
  "GetCandles",
  "GetCandlesV2",
  "GetFundingOverview",
  "GetFundingRates",
  "GetMarkPrice",
  "GetMarketStats",
  "GetMarketStatsLatest",
  "GetOrderbook",
  "GetTradeFills",
  "ListFundingOverview",
  "ListMarketsStatsLatest",
  // Trader public reads (21)
  "GetPosition",
  "GetPositionEvents",
  "GetPositionSeries",
  "GetPositionTrades",
  "GetTraderCapabilities",
  "GetTraderCollateralHistoryV2",
  "GetTraderFundingHistory",
  "GetTraderMarketPnl",
  "GetTraderOrdersV2",
  "GetTraderPnl",
  "GetTraderPortfolioValues",
  "GetTraderState",
  "GetTraderTradesV2",
  "GetTraderTwap",
  "GetTraderView",
  "GetUserCollateralTotals",
  "GetUserFundingHourly",
  "GetUserLiquidationHistory",
  "GetUserOrdersV2",
  "GetUserTradesV2",
  "ListUserPositions",
  // Invite & referral public reads (2)
  "CheckInvite",
  "GetReferralActivationPermission",
  // Solana Mainnet-Beta JSON-RPC public reads (5)
  "GetAccountInfo",
  "GetLatestBlockhash",
  "GetMultipleAccounts",
  "GetSignatureStatuses",
  "SimulateTransaction",
];

/// Read operations that require a Bearer JWT from an onboarded Phoenix wallet (2 ops).
/// Phoenix Eternal has no public testnet or faucet, so unauthenticated CI cannot execute these.
const ACCOUNT_REQUIRED_OPS: &[(&str, &str)] = &[
  (
    "GetPriceHistory",
    "requires Authorization: Bearer JWT (HTTP 401 missing_bearer_token); no public Phoenix testnet/faucet",
  ),
  (
    "ListNotifications",
    "requires Authorization: Bearer JWT (HTTP 401 missing_bearer_token); no public Phoenix testnet/faucet",
  ),
];

/// Mutating POST operations, signed-session transitions, transaction builders, and on-chain
/// broadcast endpoints intentionally excluded from unauthenticated public read suites (25 ops).
const EXCLUDED_OPS: &[(&str, &str)] = &[
  // Auth session mutations / challenge issuance (8)
  (
    "CreateServiceChallenge",
    "POST mutation issuing a server-side service-account auth challenge",
  ),
  (
    "CreateWalletTransactionChallenge",
    "POST mutation issuing a server-side wallet transaction login challenge",
  ),
  (
    "LoginPrivy",
    "POST authentication mutation requiring a Privy identity token",
  ),
  (
    "LoginService",
    "POST authentication mutation requiring a signed service-account challenge",
  ),
  (
    "LoginWallet",
    "POST authentication mutation requiring an Ed25519 wallet signature",
  ),
  (
    "LoginWalletTransaction",
    "POST authentication mutation requiring a signed memo transaction",
  ),
  (
    "LogoutAuthSession",
    "POST mutation revoking a live refresh token",
  ),
  (
    "RefreshAuthSession",
    "POST mutation rotating a single-use refresh token",
  ),
  // Notification mutations (2)
  (
    "AckNotifications",
    "authenticated POST mutation acknowledging trader notifications",
  ),
  (
    "AckNotificationsUpTo",
    "authenticated POST mutation acknowledging trader notifications up to timestamp",
  ),
  // Transaction builders & signed transaction relays (14)
  (
    "ActivateReferralTx",
    "POST transaction builder for referral activation",
  ),
  (
    "BuildAttachedConditionalOrder",
    "POST transaction builder for attached TP/SL orders",
  ),
  (
    "BuildCancelConditionalOrder",
    "POST transaction builder for cancelling conditional orders",
  ),
  (
    "BuildCancelStopLossOrder",
    "POST transaction builder for cancelling stop-loss orders",
  ),
  (
    "BuildCollateralSwap",
    "authenticated POST transaction builder for spot collateral swaps",
  ),
  (
    "BuildIsolatedLimitOrder",
    "POST transaction builder for isolated limit orders",
  ),
  (
    "BuildIsolatedLimitOrderEnhanced",
    "POST transaction builder for enhanced isolated limit orders",
  ),
  (
    "BuildIsolatedLimitOrderWithConditionals",
    "POST transaction builder for isolated limit orders with attached TP/SL legs",
  ),
  (
    "BuildIsolatedMarketOrder",
    "POST transaction builder for isolated market orders",
  ),
  (
    "BuildIsolatedMarketOrderEnhanced",
    "POST transaction builder for enhanced isolated market orders",
  ),
  (
    "BuildPositionConditionalOrder",
    "POST transaction builder for position-level TP/SL orders",
  ),
  (
    "BuildRegisterIxs",
    "POST transaction builder for trader onboarding registration",
  ),
  (
    "BuildStopLossOrder",
    "POST transaction builder for standalone stop-loss orders",
  ),
  (
    "SendRegisterIxs",
    "POST mutation broadcasting a signed trader registration transaction",
  ),
  // Solana JSON-RPC transaction broadcast (1)
  (
    "SendTransaction",
    "Solana JSON-RPC mutation broadcasting a signed transaction on-chain",
  ),
];

/// Every concrete `WsSubscription` channel variant (excluding `Other`) expected in `live_wire.rs`.
const LIVE_PUBLIC_WS_CHANNELS: &[&str] = &[
  "Exchange",
  "L2Book",
  "Orderbook",
  "AllMids",
  "MarketStatsV2",
  "SpotCollateralStats",
  "MarkPrice",
  "FundingRate",
  "Fills",
  "Trades",
  "Candles",
  "Market",
  "TraderState",
  "Twap",
];

fn strip_comments_and_strings(src: &str) -> String {
  let bytes = src.as_bytes();
  let mut out = String::with_capacity(src.len());
  let mut i = 0;
  while i < bytes.len() {
    if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
      while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
      }
      continue;
    }
    if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
      i += 2;
      let mut depth = 1usize;
      while i + 1 < bytes.len() && depth > 0 {
        if bytes[i] == b'/' && bytes[i + 1] == b'*' {
          depth += 1;
          i += 2;
        } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
          depth -= 1;
          i += 2;
        } else {
          i += 1;
        }
      }
      out.push(' ');
      continue;
    }
    if bytes[i] == b'r' && i + 1 < bytes.len() && (bytes[i + 1] == b'"' || bytes[i + 1] == b'#') {
      let mut hashes = 0usize;
      let mut j = i + 1;
      while j < bytes.len() && bytes[j] == b'#' {
        hashes += 1;
        j += 1;
      }
      if j < bytes.len() && bytes[j] == b'"' {
        j += 1;
        while j < bytes.len() {
          if bytes[j] == b'"' {
            let mut close = 0usize;
            while close < hashes && j + 1 + close < bytes.len() && bytes[j + 1 + close] == b'#' {
              close += 1;
            }
            if close == hashes {
              j += 1 + hashes;
              break;
            }
          }
          j += 1;
        }
        out.push(' ');
        i = j;
        continue;
      }
    }
    if bytes[i] == b'"' {
      i += 1;
      while i < bytes.len() {
        if bytes[i] == b'\\' {
          i += 2;
        } else if bytes[i] == b'"' {
          i += 1;
          break;
        } else {
          i += 1;
        }
      }
      out.push(' ');
      continue;
    }
    out.push(bytes[i] as char);
    i += 1;
  }
  out
}

fn tokenize_idents(clean: &str) -> Vec<String> {
  let mut tokens = Vec::new();
  let mut cur = String::new();
  for ch in clean.chars() {
    if ch.is_ascii_alphanumeric() || ch == '_' || ch == '!' {
      cur.push(ch);
    } else if !cur.is_empty() {
      tokens.push(core::mem::take(&mut cur));
    }
  }
  if !cur.is_empty() {
    tokens.push(cur);
  }
  tokens
}

fn discover_proto_http_ops(http_dir: &Path) -> BTreeSet<String> {
  let mut ops = BTreeSet::new();
  let entries = fs::read_dir(http_dir).expect("read phoenixcurl-proto/src/http directory");
  for entry in entries {
    let path = entry.expect("dir entry").path();
    if path.extension().and_then(|e| e.to_str()) != Some("rs") {
      continue;
    }
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if matches!(
      file_name,
      "mod.rs" | "body.rs" | "codec.rs" | "operation.rs"
    ) {
      continue;
    }
    let src = fs::read_to_string(&path).expect("read proto http source file");
    let clean = strip_comments_and_strings(&src);
    let tokens = tokenize_idents(&clean);

    let mut i = 0;
    while i < tokens.len() {
      // Direct `impl HttpOperation for <Name>`
      if i + 3 < tokens.len()
        && tokens[i] == "impl"
        && tokens[i + 1] == "HttpOperation"
        && tokens[i + 2] == "for"
      {
        let name = &tokens[i + 3];
        if name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
          ops.insert(name.clone());
        }
        i += 4;
        continue;
      }
      // Macro-generated operations (`simple_get_op!`, `auth_post_op!`, `json_post_op!`, `pubkey_get_op!`)
      if matches!(
        tokens[i].as_str(),
        "simple_get_op!" | "auth_post_op!" | "json_post_op!" | "pubkey_get_op!"
      ) && i + 1 < tokens.len()
      {
        // Skip any `#[...]` attributes before the op identifier (they tokenize as identifiers inside `#[]`).
        // Macro invocations only carry doc comments (already stripped) before the PascalCase op name.
        let name = &tokens[i + 1];
        if name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
          ops.insert(name.clone());
        }
        i += 2;
        continue;
      }
      i += 1;
    }
  }
  ops
}

fn workspace_paths() -> (PathBuf, PathBuf) {
  let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
  let proto_http_dir = manifest_dir
    .parent()
    .expect("workspace root")
    .join("phoenixcurl-proto/src/http");
  let live_wire_path = manifest_dir.join("tests/live_wire.rs");
  (proto_http_dir, live_wire_path)
}

#[test]
fn http_operation_partition_is_exhaustive_and_disjoint() {
  let (proto_http_dir, _) = workspace_paths();
  let discovered = discover_proto_http_ops(&proto_http_dir);
  assert!(
    !discovered.is_empty(),
    "failed to discover any HttpOperation types under {}",
    proto_http_dir.display()
  );

  let mut live = BTreeSet::new();
  for &op in LIVE_PUBLIC_READ_OPS {
    assert!(
      live.insert(op.to_owned()),
      "duplicate op in LIVE_PUBLIC_READ_OPS: {op}"
    );
  }

  let mut account = BTreeSet::new();
  for &(op, reason) in ACCOUNT_REQUIRED_OPS {
    assert!(
      !reason.trim().is_empty(),
      "empty reason in ACCOUNT_REQUIRED_OPS for {op}"
    );
    assert!(
      account.insert(op.to_owned()),
      "duplicate op in ACCOUNT_REQUIRED_OPS: {op}"
    );
  }

  let mut excluded = BTreeSet::new();
  for &(op, reason) in EXCLUDED_OPS {
    assert!(
      !reason.trim().is_empty(),
      "empty reason in EXCLUDED_OPS for {op}"
    );
    assert!(
      excluded.insert(op.to_owned()),
      "duplicate op in EXCLUDED_OPS: {op}"
    );
  }

  let overlap_live_account: Vec<_> = live.intersection(&account).cloned().collect();
  let overlap_live_excluded: Vec<_> = live.intersection(&excluded).cloned().collect();
  let overlap_account_excluded: Vec<_> = account.intersection(&excluded).cloned().collect();
  assert!(
    overlap_live_account.is_empty(),
    "overlap between LIVE_PUBLIC_READ_OPS and ACCOUNT_REQUIRED_OPS: {overlap_live_account:?}"
  );
  assert!(
    overlap_live_excluded.is_empty(),
    "overlap between LIVE_PUBLIC_READ_OPS and EXCLUDED_OPS: {overlap_live_excluded:?}"
  );
  assert!(
    overlap_account_excluded.is_empty(),
    "overlap between ACCOUNT_REQUIRED_OPS and EXCLUDED_OPS: {overlap_account_excluded:?}"
  );

  let mut partitioned = BTreeSet::new();
  partitioned.extend(live.iter().cloned());
  partitioned.extend(account.iter().cloned());
  partitioned.extend(excluded.iter().cloned());

  let missed: Vec<_> = discovered.difference(&partitioned).cloned().collect();
  let stale: Vec<_> = partitioned.difference(&discovered).cloned().collect();
  assert!(
    missed.is_empty(),
    "unclassified HttpOperation(s) in phoenixcurl-proto/src/http: {missed:?}"
  );
  assert!(
    stale.is_empty(),
    "stale operation name(s) in live_coverage_guard partition: {stale:?}"
  );
}

#[test]
fn live_wire_exercises_every_public_read_and_zero_excluded_ops() {
  let (_, live_wire_path) = workspace_paths();
  let src = fs::read_to_string(&live_wire_path).expect("read phoenixcurl/tests/live_wire.rs");
  let body_start = src
    .find("fn tier0_")
    .expect("live_wire.rs must define tier0_* tests");
  let clean_body = strip_comments_and_strings(&src[body_start..]);
  let idents: BTreeSet<String> = tokenize_idents(&clean_body).into_iter().collect();

  let missing_reads: Vec<_> = LIVE_PUBLIC_READ_OPS
    .iter()
    .copied()
    .filter(|op| !idents.contains(*op))
    .collect();
  assert!(
    missing_reads.is_empty(),
    "LIVE_PUBLIC_READ_OPS missing from tests/live_wire.rs tier0_* bodies: {missing_reads:?}"
  );

  let called_excluded: Vec<_> = EXCLUDED_OPS
    .iter()
    .map(|(op, _)| *op)
    .filter(|op| idents.contains(*op))
    .collect();
  assert!(
    called_excluded.is_empty(),
    "EXCLUDED_OPS referenced inside tests/live_wire.rs tier0_* bodies: {called_excluded:?}"
  );

  let missing_ws: Vec<_> = LIVE_PUBLIC_WS_CHANNELS
    .iter()
    .copied()
    .filter(|ch| !clean_body.contains(&format!("WsSubscription::{ch}")))
    .collect();
  assert!(
    missing_ws.is_empty(),
    "WsSubscription channel variant(s) missing from tests/live_wire.rs: {missing_ws:?}"
  );
}
