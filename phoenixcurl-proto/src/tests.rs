use phoenixcurl_types::{Bps, ProgramIds, Pubkey, QuoteAtoms};

use crate::{
  AccountDecodeError, BinaryCursor, GLOBAL_CONFIGURATION_DISCRIMINANT, HttpMethod,
  JWT_REFRESH_GRACE_WINDOW_SECS, MAINNET_REST_URL, MAINNET_WS_URL, Network, RateLimitConfig,
  SOLANA_DEVNET_RPC_URL, SOLANA_MAINNET_RPC_URL, VERSION, decode_flight_builder_state,
  decode_flight_global_state, decode_global_configuration, read_compact_u16,
};

#[test]
fn version_network_and_program_constants() {
  assert!(!VERSION.is_empty());
  assert_eq!(Network::Mainnet.as_str(), "mainnet");
  assert_eq!(Network::Beta.as_str(), "beta");
  assert_eq!(Network::Mainnet.program_ids(), ProgramIds::PROD);
  assert_eq!(Network::Beta.program_ids(), ProgramIds::BETA);
  assert_eq!(Network::Mainnet.rest_base_url(), MAINNET_REST_URL);
  assert_eq!(Network::Mainnet.ws_url(), MAINNET_WS_URL);
  assert_eq!(Network::Mainnet.solana_rpc_url(), SOLANA_MAINNET_RPC_URL);
  assert_eq!(Network::Beta.solana_rpc_url(), SOLANA_DEVNET_RPC_URL);
  assert_eq!(HttpMethod::Get.as_str(), "GET");
  assert_eq!(HttpMethod::Post.as_str(), "POST");
  assert_eq!(JWT_REFRESH_GRACE_WINDOW_SECS, 30);
  assert_eq!(RateLimitConfig::default().max_weight(), 600);
}

#[test]
fn safe_binary_account_decoders_and_compact_u16() {
  let mut buf = [0_u8; 8 + 32 * 5 + 4 * 3 + 1];
  buf[..8].copy_from_slice(&GLOBAL_CONFIGURATION_DISCRIMINANT);
  buf[8..40].copy_from_slice(ProgramIds::PROD_PHOENIX.as_bytes());
  buf[40..72].copy_from_slice(ProgramIds::CANONICAL_USDC_MINT.as_bytes());
  buf[72..104].copy_from_slice(ProgramIds::PROD_GLOBAL_CONFIG.as_bytes());
  buf[104..136].copy_from_slice(ProgramIds::FLIGHT.as_bytes());
  buf[136..168].copy_from_slice(ProgramIds::EMBER.as_bytes());
  buf[168..172].copy_from_slice(&116_u32.to_le_bytes());
  buf[172..176].copy_from_slice(&5_u32.to_le_bytes());
  buf[176..180].copy_from_slice(&1_u32.to_le_bytes());
  buf[180] = 0;

  let cfg = decode_global_configuration(&buf).unwrap();
  assert_eq!(cfg.authority(), ProgramIds::PROD_PHOENIX);
  assert_eq!(cfg.canonical_mint(), ProgramIds::CANONICAL_USDC_MINT);
  assert_eq!(cfg.num_markets(), 116);
  assert_eq!(cfg.taker_fee_bps(), Bps::new(5));
  assert_eq!(cfg.maker_fee_bps(), Bps::new(1));
  assert!(!cfg.paused());

  let mut bad = buf;
  bad[0] ^= 0xFF;
  assert_eq!(
    decode_global_configuration(&bad),
    Err(AccountDecodeError::DiscriminantMismatch)
  );
  assert_eq!(
    decode_global_configuration(&buf[..10]),
    Err(AccountDecodeError::BufferTooShort)
  );

  let mut invalid_bool = buf;
  invalid_bool[180] = 2;
  assert_eq!(
    decode_global_configuration(&invalid_bool),
    Err(AccountDecodeError::InvalidBool)
  );

  // Flight GlobalState & BuilderState decoders.
  let disc = [1, 2, 3, 4, 5, 6, 7, 8];
  let mut fg = [0_u8; 8 + 64 + 8 + 1];
  fg[..8].copy_from_slice(&disc);
  fg[8..40].copy_from_slice(ProgramIds::FLIGHT.as_bytes());
  fg[40..72].copy_from_slice(ProgramIds::PROD_PHOENIX.as_bytes());
  fg[72..76].copy_from_slice(&50_u32.to_le_bytes());
  fg[76..80].copy_from_slice(&10_u32.to_le_bytes());
  fg[80] = 254;
  let fg_decoded = decode_flight_global_state(&fg, &disc).unwrap();
  assert_eq!(fg_decoded.max_builder_fee_bps(), Bps::new(50));
  assert_eq!(fg_decoded.bump(), 254);

  let mut fb = [0_u8; 8 + 96 + 8 + 8 + 1];
  fb[..8].copy_from_slice(&disc);
  fb[8..40].copy_from_slice(ProgramIds::FLIGHT.as_bytes());
  fb[40..72].copy_from_slice(Pubkey::ZERO.as_bytes());
  fb[72..104].copy_from_slice(ProgramIds::PROD_GLOBAL_CONFIG.as_bytes());
  fb[104..108].copy_from_slice(&10_u32.to_le_bytes());
  fb[108..112].copy_from_slice(&2_u32.to_le_bytes());
  fb[112..120].copy_from_slice(&9_000_000_u64.to_le_bytes());
  fb[120] = 253;
  let fb_decoded = decode_flight_builder_state(&fb, &disc).unwrap();
  assert_eq!(
    fb_decoded.total_fees_quote_atoms(),
    QuoteAtoms::new(9_000_000)
  );
  assert_eq!(fb_decoded.bump(), 253);

  // Compact-u16 decoding checks.
  let mut c1 = BinaryCursor::new(&[0x7F]);
  assert_eq!(read_compact_u16(&mut c1), Ok(127));
  let mut c2 = BinaryCursor::new(&[0x80, 0x01]);
  assert_eq!(read_compact_u16(&mut c2), Ok(128));
  let mut c3 = BinaryCursor::new(&[0xFF, 0xFF, 0x03]);
  assert_eq!(read_compact_u16(&mut c3), Ok(u16::MAX));
  let mut c_non_canon = BinaryCursor::new(&[0x80, 0x00]);
  assert_eq!(
    read_compact_u16(&mut c_non_canon),
    Err(AccountDecodeError::InvalidCompactU16)
  );
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod alloc_tests {
  use core::time::Duration;
  use std::{format, vec::Vec};

  use crate::{
    AccountDecodeError, AuthError, BearerToken, EndpointOptions, EndpointSurface, EndpointUrlError,
    Endpoints, Network, PhoenixResponseHeaders, RateLimitBudget, RateLimitConfig,
    accounts::BinaryCursor, decode_base64, encode_compact_u16, read_compact_u16,
  };

  #[test]
  fn base64_and_compact_u16_roundtrip() {
    assert_eq!(decode_base64("").unwrap(), Vec::<u8>::new());
    assert_eq!(decode_base64("SGVsbG8=").unwrap(), b"Hello");
    assert_eq!(decode_base64("SGVsbG8h").unwrap(), b"Hello!");
    assert_eq!(decode_base64("abc"), Err(AccountDecodeError::InvalidBase64));
    assert_eq!(
      decode_base64("SGV=bG8="),
      Err(AccountDecodeError::InvalidBase64)
    );

    for value in [0_u16, 1, 127, 128, 255, 16_383, 16_384, u16::MAX] {
      let mut out = Vec::new();
      encode_compact_u16(value, &mut out);
      let mut cur = BinaryCursor::new(&out);
      assert_eq!(read_compact_u16(&mut cur), Ok(value));
      assert!(cur.is_empty());
    }
  }

  #[test]
  fn bearer_token_and_endpoints_validation() {
    let tok = BearerToken::new("eyJ.payload.sig").unwrap();
    assert_eq!(tok.authorization_header_value(), "Bearer eyJ.payload.sig");
    assert!(format!("{tok:?}").contains("[REDACTED]"));
    assert_eq!(BearerToken::new("   "), Err(AuthError::InvalidToken));
    assert_eq!(BearerToken::new("bad token"), Err(AuthError::InvalidToken));

    let ep = Endpoints::mainnet();
    assert_eq!(
      ep.resolve_url(EndpointSurface::PhoenixRest, "/v1/view/exchange/status")
        .as_str(),
      "https://perp-api.phoenix.trade/v1/view/exchange/status"
    );
    assert_eq!(
      ep.resolve_url(EndpointSurface::SolanaRpc, "/").as_str(),
      "https://api.mainnet-beta.solana.com"
    );

    let custom = EndpointOptions::official(Network::Beta)
      .with_rest_base_url("https://beta.phoenix.trade/")
      .with_ws_url("wss://beta.phoenix.trade/v1/ws?token=xyz")
      .with_solana_rpc_url("https://rpc.example.com/?api-key=abc")
      .with_solana_ws_url("wss://rpc.example.com/?api-key=abc")
      .resolve()
      .unwrap();
    assert_eq!(custom.network(), Network::Beta);
    assert_eq!(custom.program_ids(), Network::Beta.program_ids());
    assert_eq!(custom.rest_base_url(), "https://beta.phoenix.trade");
    assert_eq!(
      custom.rest_endpoint().as_str(),
      "https://beta.phoenix.trade"
    );
    assert_eq!(custom.ws_url(), "wss://beta.phoenix.trade/v1/ws?token=xyz");
    assert_eq!(
      custom.ws_endpoint().as_str(),
      "wss://beta.phoenix.trade/v1/ws?token=xyz"
    );
    assert_eq!(
      custom.solana_rpc_url(),
      "https://rpc.example.com/?api-key=abc"
    );
    assert_eq!(
      custom.solana_rpc_endpoint().as_str(),
      "https://rpc.example.com/?api-key=abc"
    );
    assert_eq!(custom.solana_ws_url(), "wss://rpc.example.com/?api-key=abc");
    assert_eq!(
      custom.solana_ws_endpoint().as_str(),
      "wss://rpc.example.com/?api-key=abc"
    );
    // ValidatedEndpoint redacts host, path, and query in Debug output.
    assert!(!format!("{custom:?}").contains("api-key=abc"));

    let bad = EndpointOptions::default()
      .with_ws_url("https://not-ws.example.com")
      .resolve()
      .unwrap_err();
    assert_eq!(bad.reason(), EndpointUrlError::UnsupportedScheme);

    let bad_query = EndpointOptions::default()
      .with_rest_base_url("https://perp-api.phoenix.trade/?x=1")
      .resolve()
      .unwrap_err();
    assert_eq!(bad_query.reason(), EndpointUrlError::QueryNotAllowed);

    let bad_fragment = EndpointOptions::default()
      .with_solana_rpc_url("https://rpc.example.com/#frag")
      .resolve()
      .unwrap_err();
    assert_eq!(bad_fragment.reason(), EndpointUrlError::FragmentNotAllowed);
  }

  #[test]
  fn response_headers_and_rate_limit_budget() {
    let hdrs =
      PhoenixResponseHeaders::parse([("X-Phoenix-Ctr-Hash", "abc123def"), ("Retry-After", "4")]);
    assert_eq!(hdrs.ctr_hash(), Some("abc123def"));
    assert_eq!(hdrs.retry_after(), Some(Duration::from_secs(4)));

    let mut budget = RateLimitBudget::new(RateLimitConfig::new(5, 60_000));
    assert_eq!(budget.config(), RateLimitConfig::new(5, 60_000));
    budget.try_acquire(1_000, 3).unwrap();
    assert_eq!(budget.remaining(1_000), 2);
    budget.apply_response_headers(1_000, &hdrs);
    assert_eq!(budget.remaining(1_000), 0);
    assert_eq!(budget.retry_after(1_000, 1), Some(Duration::from_secs(4)));
    budget.prune(5_000);
    assert_eq!(budget.remaining(5_000), 2);
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod serde_tests {
  use core::str::FromStr as _;
  use std::{string::String, vec};

  use phoenixcurl_types::{
    CandleTimeframe, Commitment, Decimal, MarketSymbol, ProgramIds, Signature, SlotU64, ThinVec,
    TimestampSec, TraderPdaIndex, Utf8Bytes,
    rest::{
      auth::{AuthSession, RefreshTokenRequest},
      ix::{CollateralSwapRequest, PlaceIsolatedLimitOrderRequest},
      market::OrderbookSnapshot,
      trader::NotificationsAckRequest,
    },
    rpc::JsonRpcId,
    ws::{WsExchangeSubscription, WsL2BookSubscription, WsSubscription},
  };

  use crate::{
    BearerToken, DecodeError, DefaultJsonCodec, EndpointSurface, HttpMethod, HttpOperation as _,
    JwtSessionTracker,
    http::{
      AckNotifications, BuildCollateralSwap, BuildIsolatedLimitOrder, CheckInvite, GetAccountInfo,
      GetAuthNonce, GetCandlesV2, GetCollateralAssets, GetExchangeKeys, GetExchangeStatus,
      GetFundingOverview, GetJwks, GetLatestBlockhash, GetMarket, GetMarketCalendar,
      GetMarketStatsLatest, GetMultipleAccounts, GetOrderbook, GetPosition, GetPriceHistory,
      GetSignatureStatuses, GetTraderState, ListMarkets, ListNotifications, LogoutAuthSession,
      SendTransaction, SimulateTransaction,
    },
    ws::{L2BookState, WsEvent, WsOutbound, WsSession, WsSessionConfig},
  };

  #[test]
  fn jwt_session_tracker_rotation_grace_window() {
    let codec = DefaultJsonCodec::default();
    let s1: AuthSession = crate::http::JsonCodec::decode_slice(
      &codec,
      br#"{"token_type":"Bearer","access_token":"tok1","expires_in":900,"refresh_token":"ref1","refresh_expires_in":604800}"#,
    )
    .unwrap();
    let s2: AuthSession = crate::http::JsonCodec::decode_slice(
      &codec,
      br#"{"token_type":"Bearer","access_token":"tok2","expires_in":900,"refresh_token":"ref2","refresh_expires_in":604800}"#,
    )
    .unwrap();

    let mut tracker = JwtSessionTracker::with_session(s1, 1_000);
    assert!(!tracker.needs_refresh(1_500, 60));
    assert!(tracker.needs_refresh(1_850, 60));
    assert_eq!(tracker.bearer_token().unwrap().as_str(), "tok1");
    assert_eq!(tracker.refresh_request().unwrap().refresh_token(), "ref1");

    tracker.rotate(1_850, s2);
    assert_eq!(tracker.bearer_token().unwrap().as_str(), "tok2");
    assert_eq!(tracker.grace_bearer_token(1_860).unwrap().as_str(), "tok1");
    assert!(tracker.grace_bearer_token(1_880).is_none());

    tracker.invalidate();
    assert!(!tracker.has_session());
    assert!(tracker.refresh_request().is_err());
  }

  #[test]
  fn encode_and_decode_phoenix_rest_operations() {
    let codec = DefaultJsonCodec::default();

    let status_req = GetExchangeStatus.encode(&codec).unwrap();
    assert_eq!(status_req.method(), HttpMethod::Get);
    assert_eq!(status_req.path_and_query(), "/v1/view/exchange/status");
    let status = GetExchangeStatus
      .decode(
        &codec,
        200,
        br#"{"active":true,"runningState":"active","gated":true,"withdrawalsAvailable":true}"#,
      )
      .unwrap();
    assert!(status.active());

    assert_eq!(
      GetExchangeKeys.encode(&codec).unwrap().path_and_query(),
      "/v1/view/exchange/keys"
    );
    assert_eq!(
      GetCollateralAssets.encode(&codec).unwrap().path_and_query(),
      "/v1/collateral/assets"
    );
    assert_eq!(
      ListMarkets.encode(&codec).unwrap().path_and_query(),
      "/v1/view/exchange/markets"
    );
    assert_eq!(
      GetMarket::new("SOL")
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/view/exchange/market/SOL"
    );
    assert_eq!(
      GetMarketCalendar::new("NVDA")
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/market/NVDA/market-calendar"
    );
    assert_eq!(
      GetOrderbook::new("SOL")
        .with_depth(20)
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/view/orderbook/SOL?depth=20"
    );
    assert_eq!(
      GetCandlesV2::new("SOL", CandleTimeframe::M5)
        .with_from(TimestampSec::new(1_700_000_000))
        .with_limit(100)
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/candles_v2/SOL?timeframe=5m&from=1700000000&limit=100"
    );
    assert_eq!(
      GetFundingOverview::new("SOL")
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/funding/overview/SOL"
    );
    assert_eq!(
      GetMarketStatsLatest::new("SOL")
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/market/SOL/stats/latest"
    );

    let mut hist_req = GetPriceHistory::new("SOL").encode(&codec).unwrap();
    assert!(hist_req.requires_auth());
    let tok = BearerToken::new("jwt-abc").unwrap();
    hist_req.authorize_with(&tok).unwrap();
    assert_eq!(
      hist_req.headers(),
      vec![("authorization", String::from("Bearer jwt-abc"))]
    );

    let trader_req = GetTraderState::new(ProgramIds::PROD_PHOENIX)
      .with_trader_pda_index(TraderPdaIndex::new(0))
      .encode(&codec)
      .unwrap();
    assert!(
      trader_req
        .path_and_query()
        .starts_with("/v1/trader/state/EtrnLzgb")
    );
    assert!(trader_req.path_and_query().ends_with("?traderPdaIndex=0"));

    assert_eq!(
      GetPosition::new("pos-42")
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/positions/pos-42"
    );
    assert!(
      ListNotifications::new(ProgramIds::PROD_PHOENIX)
        .encode(&codec)
        .unwrap()
        .requires_auth()
    );
    let ack = AckNotifications::new(ProgramIds::PROD_PHOENIX, NotificationsAckRequest::default())
      .encode(&codec)
      .unwrap();
    assert_eq!(ack.method(), HttpMethod::Post);
    assert!(ack.requires_auth());

    let ix_req = BuildIsolatedLimitOrder::new(PlaceIsolatedLimitOrderRequest::new(
      ProgramIds::PROD_PHOENIX,
      MarketSymbol::from_static("SOL"),
      phoenixcurl_types::Side::Bid,
      Decimal::from_str("150.5").unwrap(),
      Decimal::from_str("10").unwrap(),
      Decimal::from_str("500").unwrap(),
    ))
    .encode(&codec)
    .unwrap();
    assert_eq!(ix_req.path_and_query(), "/v1/ix/place-isolated-limit-order");
    assert!(!ix_req.requires_auth());

    let swap_req = BuildCollateralSwap::new(CollateralSwapRequest::new(
      ProgramIds::PROD_PHOENIX,
      phoenixcurl_types::AssetSymbol::from_static("SOL"),
      phoenixcurl_types::AssetSymbol::from_static("USDC"),
      Decimal::from_str("2.5").unwrap(),
    ))
    .encode(&codec)
    .unwrap();
    assert_eq!(swap_req.path_and_query(), "/v1/ix/swap");
    assert!(swap_req.requires_auth());

    assert!(
      CheckInvite::new(ProgramIds::PROD_PHOENIX)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .starts_with("/v1/invite/check/")
    );
    assert!(
      GetAuthNonce::new(ProgramIds::PROD_PHOENIX)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .starts_with("/v1/auth/nonce?wallet_pubkey=")
    );
    assert_eq!(
      GetJwks.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/jwks"
    );

    let logout = LogoutAuthSession::new(RefreshTokenRequest::new(Utf8Bytes::from_static("ref")));
    assert_eq!(
      logout.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/logout"
    );
    logout.decode(&codec, 204, b"").unwrap();

    // Terminal refresh error & non-JSON HTTP fallback.
    let term = GetExchangeStatus
      .decode(
        &codec,
        401,
        br#"{"error":"refresh_expired","message":"login again","code":401}"#,
      )
      .unwrap_err();
    assert!(term.is_auth_error());
    assert!(term.is_terminal_auth_refresh_error());

    let html = GetExchangeStatus
      .decode(&codec, 503, b"service unavailable")
      .unwrap_err();
    assert!(matches!(html, DecodeError::HttpStatus(_)));
    assert_eq!(html.http_status(), Some(503));
  }

  #[test]
  fn encode_and_decode_solana_json_rpc_operations() {
    let codec = DefaultJsonCodec::default();

    let acc_req = GetAccountInfo::new(JsonRpcId::new(1), ProgramIds::PROD_GLOBAL_CONFIG)
      .with_commitment(Commitment::Confirmed)
      .encode(&codec)
      .unwrap();
    assert_eq!(acc_req.surface(), EndpointSurface::SolanaRpc);
    assert_eq!(acc_req.method(), HttpMethod::Post);
    assert!(String::from_utf8_lossy(acc_req.body().as_bytes()).contains("\"getAccountInfo\""));

    let acc_resp = GetAccountInfo::new(JsonRpcId::new(1), ProgramIds::PROD_GLOBAL_CONFIG)
      .decode(
        &codec,
        200,
        br#"{"jsonrpc":"2.0","id":1,"result":{"context":{"slot":480290759},"value":{"lamports":1000,"owner":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","data":["SGVsbG8=","base64"],"executable":false,"rentEpoch":0,"space":5}}}"#,
      )
      .unwrap();
    assert_eq!(acc_resp.context().slot(), SlotU64::new(480_290_759));
    assert_eq!(acc_resp.value().as_ref().unwrap().data().data(), "SGVsbG8=");

    let multi = GetMultipleAccounts::new(
      JsonRpcId::new(2),
      ThinVec::from_slice(&[ProgramIds::PROD_GLOBAL_CONFIG]),
    )
    .encode(&codec)
    .unwrap();
    assert!(String::from_utf8_lossy(multi.body().as_bytes()).contains("\"getMultipleAccounts\""));

    let bh = GetLatestBlockhash::new(JsonRpcId::new(3))
      .encode(&codec)
      .unwrap();
    assert!(String::from_utf8_lossy(bh.body().as_bytes()).contains("\"getLatestBlockhash\""));

    let sim = SimulateTransaction::new(JsonRpcId::new(4), Utf8Bytes::from_static("AQID"))
      .encode(&codec)
      .unwrap();
    assert!(String::from_utf8_lossy(sim.body().as_bytes()).contains("\"simulateTransaction\""));

    let send = SendTransaction::new(JsonRpcId::new(5), Utf8Bytes::from_static("AQID"))
      .encode(&codec)
      .unwrap();
    assert!(String::from_utf8_lossy(send.body().as_bytes()).contains("\"sendTransaction\""));

    let statuses =
      GetSignatureStatuses::new(JsonRpcId::new(6), ThinVec::from_slice(&[Signature::ZERO]))
        .encode(&codec)
        .unwrap();
    assert!(
      String::from_utf8_lossy(statuses.body().as_bytes()).contains("\"getSignatureStatuses\"")
    );

    let rpc_err = GetLatestBlockhash::new(JsonRpcId::new(7))
      .decode(
        &codec,
        200,
        br#"{"jsonrpc":"2.0","id":7,"error":{"code":-32005,"message":"Node is behind"}}"#,
      )
      .unwrap_err();
    assert!(rpc_err.is_rpc());
    assert_eq!(rpc_err.rpc_error().unwrap().code(), -32005);
  }

  #[test]
  fn ws_session_lifecycle_ping_pong_sequence_gap_and_l2_book() {
    let codec = DefaultJsonCodec::default();
    let mut session = WsSession::new(WsSessionConfig::default());

    let ex_sub = WsSubscription::Exchange(WsExchangeSubscription::default());
    let l2_sub =
      WsSubscription::L2Book(WsL2BookSubscription::new(MarketSymbol::from_static("SOL")));

    assert!(session.subscribe(&codec, ex_sub.clone()).unwrap());
    assert!(!session.subscribe(&codec, ex_sub.clone()).unwrap());
    assert!(session.subscribe(&codec, l2_sub.clone()).unwrap());
    assert!(session.drain_outbound().is_empty());

    let ev = session.on_connected(&codec, 1_000).unwrap();
    assert!(ev.is_connected());
    let outbound = session.drain_outbound();
    assert_eq!(outbound.len(), 2);

    // Server immediately sends RFC 6455 PING on upgrade -> immediate PONG.
    session.on_ping(vec![1, 2, 3], 1_050);
    assert_eq!(
      session.pop_outbound(),
      Some(WsOutbound::SendPong(vec![1, 2, 3]))
    );

    // Subscription confirmation with clientId.
    let status_events = session
      .on_text_frame(
        &codec,
        br#"{"channel":"subscriptionStatus","status":"subscribed","subscription":{"channel":"l2Book","coin":"SOL"},"clientId":"cid-1"}"#,
        1_100,
      )
      .unwrap();
    assert_eq!(status_events.len(), 1);
    assert!(status_events[0].is_subscription_status());
    assert_eq!(session.client_id().unwrap().as_str(), "cid-1");
    assert_eq!(session.confirmed_subscriptions().len(), 1);

    // Exchange channel snapshot -> contiguous delta -> gap triggers automatic resubscribe!
    let _ = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"encodedSnapshot","encoding":"base64+zstd","payload":"AAAA","sequenceNumber":"100","slot":500}"#,
        1_200,
      )
      .unwrap();
    assert_eq!(session.last_exchange_sequence(), Some(100));

    let ok_delta = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"delta","sequenceNumber":"101","slot":501,"slotIndex":1,"market":"SOL","bids":[[180.5,12.0]],"asks":[[181.0,5.0]]}"#,
        1_250,
      )
      .unwrap();
    assert_eq!(ok_delta.len(), 1);
    assert_eq!(session.last_exchange_sequence(), Some(101));

    let gap_events = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"delta","sequenceNumber":"105","slot":505,"slotIndex":0}"#,
        1_300,
      )
      .unwrap();
    assert_eq!(gap_events.len(), 2);
    assert!(matches!(
      gap_events[0],
      WsEvent::ExchangeSequenceGap(gap) if gap.expected() == 102 && gap.received() == 105
    ));
    let resub_frames = session.drain_outbound();
    assert_eq!(resub_frames.len(), 2);

    // L2BookState snapshot + WS update + delta + top levels.
    let mut book = L2BookState::new("SOL");
    let snap: OrderbookSnapshot = crate::http::JsonCodec::decode_slice(
      &codec,
      br#"{"slot":500,"symbol":"SOL","bids":[[180.0,10.0],[179.5,20.0]],"asks":[[180.5,4.0],[181.0,8.0]]}"#,
    )
    .unwrap();
    assert!(book.apply_rest_snapshot(&snap));
    assert_eq!(book.bid_levels(), 2);
    assert_eq!(book.ask_levels(), 2);
    assert_eq!(book.top_bids(1).len(), 1);
    assert_eq!(book.top_asks(1).len(), 1);
    assert_eq!(
      book.best_bid().unwrap().price(),
      Decimal::from_str("180.0").unwrap()
    );
    assert_eq!(
      book.best_ask().unwrap().price(),
      Decimal::from_str("180.5").unwrap()
    );
    assert_eq!(
      book.mid_price().unwrap(),
      Decimal::from_str("180.25").unwrap()
    );
    assert_eq!(book.spread().unwrap(), Decimal::from_str("0.5").unwrap());

    let l2_events = session
      .on_text_frame(
        &codec,
        br#"{"channel":"l2Book","symbol":"SOL","timestamp":1790000000,"slot":502,"slotIndex":1,"bids":[[180.2,15.0]],"asks":[[180.4,6.0]]}"#,
        1_400,
      )
      .unwrap();
    let WsEvent::Message(msg) = &l2_events[0] else {
      panic!("expected l2Book message");
    };
    let l2 = msg.try_unwrap_l2_book_ref().unwrap();
    assert!(book.apply_l2_book(l2.as_ref()));
    assert_eq!(
      book.best_bid().unwrap().price(),
      Decimal::from_str("180.2").unwrap()
    );
    assert_eq!(
      book.last_timestamp(),
      Some(TimestampSec::new(1_790_000_000))
    );

    let WsEvent::Message(delta_msg) = &ok_delta[0] else {
      panic!("expected exchange delta message");
    };
    let ex = delta_msg.try_unwrap_exchange_ref().unwrap();
    let delta = ex.try_unwrap_delta_ref().unwrap();
    assert!(book.apply_exchange_delta(delta.as_ref()));
    assert_eq!(
      book.best_bid().unwrap().price(),
      Decimal::from_str("180.5").unwrap()
    );
    book.clear();
    assert_eq!(book.bid_levels(), 0);
    assert_eq!(book.ask_levels(), 0);

    // Unsubscribe + heartbeat idle ping/pong/timeout + disconnect replay.
    assert!(session.unsubscribe(&codec, &l2_sub).unwrap());
    assert!(!session.unsubscribe(&codec, &l2_sub).unwrap());
    assert_eq!(session.drain_outbound().len(), 1);
    let _ = session
      .on_text_frame(
        &codec,
        br#"{"channel":"subscriptionStatus","status":"unsubscribed","subscription":{"channel":"l2Book","coin":"SOL"}}"#,
        1_450,
      )
      .unwrap();
    assert!(session.confirmed_subscriptions().is_empty());

    session.tick(1_500);
    assert!(session.pop_outbound().is_none());
    session.tick(21_450);
    assert_eq!(session.pop_outbound(), Some(WsOutbound::SendPing(vec![])));
    session.on_pong(21_500);
    session.tick(41_500);
    assert_eq!(session.pop_outbound(), Some(WsOutbound::SendPing(vec![])));
    session.tick(51_500);
    assert_eq!(session.pop_outbound(), Some(WsOutbound::Reconnect));
    assert!(session.on_disconnected().is_disconnected());
    assert_eq!(session.desired_subscriptions().len(), 1);
  }
}
