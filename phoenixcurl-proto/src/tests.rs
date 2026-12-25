use phoenixcurl_types::{
  AssetId, Bps, OrderSequenceNumber, ProgramIds, Pubkey, QuoteAtoms, Side, SlotU64, TimestampSec,
};

use crate::{
  AccountDecodeError, BinaryCursor, GLOBAL_CONFIGURATION_DISCRIMINANT, HttpMethod,
  JWT_REFRESH_GRACE_WINDOW_SECS, MAINNET_REST_URL, MAINNET_WS_URL, Network, RateLimitConfig,
  SOLANA_DEVNET_RPC_URL, SOLANA_MAINNET_RPC_URL, VERSION, decode_conditional_order_header,
  decode_ember_vault_state, decode_escrow_header, decode_flight_builder_state,
  decode_flight_global_state, decode_global_configuration, decode_market_header,
  decode_orderbook_header, decode_permission_account, decode_spline_collection_header,
  decode_stop_losses_header, read_compact_u16,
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

#[test]
fn binary_cursor_compact_u16_and_all_account_decoders() {
  // BinaryCursor helper methods, integer/bool/side reads, and bounds checks.
  let mut raw = [0_u8; 48];
  raw[0] = 1; // bool true
  raw[1] = 0; // Side::Bid
  raw[2] = 1; // Side::Ask
  raw[3] = 2; // invalid Side
  raw[4..6].copy_from_slice(&0x1234_u16.to_le_bytes());
  raw[6..14].copy_from_slice(&(-999_i64).to_le_bytes());
  raw[14..30].copy_from_slice(&0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10_u128.to_le_bytes());
  raw[30..46].copy_from_slice(&(-123_456_789_i128).to_le_bytes());
  raw[46] = 0xAA;
  raw[47] = 0xBB;

  let mut cur = BinaryCursor::new(&raw);
  assert_eq!(cur.offset(), 0);
  assert_eq!(cur.remaining(), 48);
  assert!(!cur.is_empty());
  assert_eq!(cur.read_bool(), Ok(true));
  assert_eq!(cur.read_side(), Ok(Side::Bid));
  assert_eq!(cur.read_side(), Ok(Side::Ask));
  assert_eq!(cur.read_side(), Err(AccountDecodeError::InvalidSide));
  assert_eq!(cur.read_u16_le(), Ok(0x1234));
  assert_eq!(cur.read_i64_le(), Ok(-999));
  assert_eq!(
    cur.read_u128_le(),
    Ok(0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10)
  );
  assert_eq!(cur.read_i128_le(), Ok(-123_456_789));
  assert_eq!(cur.offset(), 46);
  assert_eq!(cur.remaining(), 2);
  assert_eq!(cur.remaining_slice(), &[0xAA, 0xBB]);
  assert_eq!(cur.skip(3), Err(AccountDecodeError::BufferTooShort));
  assert_eq!(
    cur.skip(usize::MAX),
    Err(AccountDecodeError::BufferTooShort)
  );
  cur.skip(2).unwrap();
  assert!(cur.is_empty());
  assert!(cur.remaining_slice().is_empty());

  // Compact-u16 error branches.
  let bad_cases: [&[u8]; 5] = [
    &[],
    &[0x80],
    &[0x80, 0x80],
    &[0x80, 0x80, 0x00],
    &[0x80, 0x80, 0x04],
  ];
  for bad in bad_cases {
    let mut c = BinaryCursor::new(bad);
    assert_eq!(
      read_compact_u16(&mut c),
      Err(AccountDecodeError::InvalidCompactU16)
    );
  }

  let disc = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];

  // MarketHeader (150 bytes)
  let mut market = [0_u8; 150];
  market[..8].copy_from_slice(&disc);
  market[8..12].copy_from_slice(&7_u32.to_le_bytes());
  market[12..44].copy_from_slice(ProgramIds::PROD_PHOENIX.as_bytes());
  market[44..76].copy_from_slice(ProgramIds::FLIGHT.as_bytes());
  market[76..108].copy_from_slice(ProgramIds::HAWKEYE.as_bytes());
  market[108..116].copy_from_slice(&1_000_u64.to_le_bytes());
  market[116] = 3;
  market[117..121].copy_from_slice(&500_u32.to_le_bytes());
  market[121..125].copy_from_slice(&250_u32.to_le_bytes());
  market[125..141].copy_from_slice(&(-42_i128).to_le_bytes());
  market[141..149].copy_from_slice(&1_797_000_000_i64.to_le_bytes());
  market[149] = 1;
  let m = decode_market_header(&market, &disc).unwrap();
  assert_eq!(m.asset_id(), AssetId::new(7));
  assert_eq!(m.quote_atoms_per_tick(), QuoteAtoms::new(1_000));
  assert_eq!(m.base_lots_decimals(), 3);
  assert_eq!(m.initial_margin_bps(), Bps::new(500));
  assert_eq!(m.maintenance_margin_bps(), Bps::new(250));
  assert_eq!(m.cumulative_funding_index(), -42);
  assert_eq!(m.last_funding_timestamp(), TimestampSec::new(1_797_000_000));
  assert!(m.active());

  // OrderbookHeader (64 bytes)
  let mut book = [0_u8; 64];
  book[..8].copy_from_slice(&disc);
  book[8..40].copy_from_slice(ProgramIds::PROD_PHOENIX.as_bytes());
  book[40..48].copy_from_slice(&99_u64.to_le_bytes());
  book[48..52].copy_from_slice(&12_u32.to_le_bytes());
  book[52..56].copy_from_slice(&15_u32.to_le_bytes());
  book[56..64].copy_from_slice(&500_000_u64.to_le_bytes());
  let ob = decode_orderbook_header(&book, &disc).unwrap();
  assert_eq!(
    ob.next_order_sequence_number(),
    OrderSequenceNumber::new(99)
  );
  assert_eq!(ob.num_bids(), 12);
  assert_eq!(ob.num_asks(), 15);
  assert_eq!(ob.last_updated_slot(), SlotU64::new(500_000));

  // SplineCollectionHeader (52 bytes)
  let mut spline = [0_u8; 52];
  spline[..8].copy_from_slice(&disc);
  spline[8..40].copy_from_slice(ProgramIds::PROD_PHOENIX.as_bytes());
  spline[40..44].copy_from_slice(&4_u32.to_le_bytes());
  spline[44..52].copy_from_slice(&500_001_u64.to_le_bytes());
  let sp = decode_spline_collection_header(&spline, &disc).unwrap();
  assert_eq!(sp.num_splines(), 4);
  assert_eq!(sp.last_updated_slot(), SlotU64::new(500_001));

  // ConditionalOrderHeader (52 bytes)
  let mut cond = [0_u8; 52];
  cond[..8].copy_from_slice(&disc);
  cond[8..40].copy_from_slice(ProgramIds::PROD_LOG_AUTHORITY.as_bytes());
  cond[40..44].copy_from_slice(&2_u32.to_le_bytes());
  cond[44..52].copy_from_slice(&10_u64.to_le_bytes());
  let ch = decode_conditional_order_header(&cond, &disc).unwrap();
  assert_eq!(ch.active_count(), 2);
  assert_eq!(ch.next_sequence_number(), OrderSequenceNumber::new(10));

  // StopLossesHeader (44 bytes)
  let mut sl = [0_u8; 44];
  sl[..8].copy_from_slice(&disc);
  sl[8..40].copy_from_slice(ProgramIds::PROD_LOG_AUTHORITY.as_bytes());
  sl[40..44].copy_from_slice(&3_u32.to_le_bytes());
  let slh = decode_stop_losses_header(&sl, &disc).unwrap();
  assert_eq!(slh.active_count(), 3);

  // EscrowHeader (52 bytes)
  let mut esc = [0_u8; 52];
  esc[..8].copy_from_slice(&disc);
  esc[8..40].copy_from_slice(ProgramIds::FLIGHT.as_bytes());
  esc[40..48].copy_from_slice(&250_000_u64.to_le_bytes());
  esc[48..52].copy_from_slice(&5_u32.to_le_bytes());
  let eh = decode_escrow_header(&esc, &disc).unwrap();
  assert_eq!(eh.pending_quote_atoms(), QuoteAtoms::new(250_000));
  assert_eq!(eh.pending_requests(), 5);

  // PermissionAccount (88 bytes)
  let mut perm = [0_u8; 88];
  perm[..8].copy_from_slice(&disc);
  perm[8..40].copy_from_slice(ProgramIds::PROD_LOG_AUTHORITY.as_bytes());
  perm[40..72].copy_from_slice(ProgramIds::FLIGHT.as_bytes());
  perm[72..80].copy_from_slice(&0b101_u64.to_le_bytes());
  perm[80..88].copy_from_slice(&1_800_000_000_i64.to_le_bytes());
  let pa = decode_permission_account(&perm, &disc).unwrap();
  assert_eq!(pa.permissions(), 0b101);
  assert_eq!(pa.expires_at(), TimestampSec::new(1_800_000_000));

  // EmberVaultState (101 bytes)
  let mut ember = [0_u8; 101];
  ember[..8].copy_from_slice(&disc);
  ember[8..40].copy_from_slice(ProgramIds::EMBER.as_bytes());
  ember[40..72].copy_from_slice(ProgramIds::PROD_GLOBAL_CONFIG.as_bytes());
  ember[72..88].copy_from_slice(&1_000_000_u128.to_le_bytes());
  ember[88..96].copy_from_slice(&2_000_000_u64.to_le_bytes());
  ember[96..100].copy_from_slice(&1_000_u32.to_le_bytes());
  ember[100] = 252;
  let ev = decode_ember_vault_state(&ember, &disc).unwrap();
  assert_eq!(ev.total_shares(), 1_000_000);
  assert_eq!(ev.total_quote_atoms(), QuoteAtoms::new(2_000_000));
  assert_eq!(ev.performance_fee_bps(), Bps::new(1_000));
  assert_eq!(ev.bump(), 252);
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod alloc_tests {
  use core::time::Duration;
  use std::{format, string::String, vec, vec::Vec};

  use phoenixcurl_types::{ApiError, ApiErrorCode, SlotU64};

  use crate::{
    AccessTokenSource, AccountDecodeError, ApiErrorResponse, AuthError, BearerToken, DecodeError,
    EncodedBody, EncodedRequest, EndpointOptions, EndpointSurface, EndpointUrlError, Endpoints,
    HttpMethod, HttpStatusError, JwtSessionTracker, Network, PhoenixResponseHeaders,
    RateLimitBudget, RateLimitConfig,
    accounts::BinaryCursor,
    decode_base64, encode_compact_u16, read_compact_u16,
    ws::{L2BookState, WsSession},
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

  #[test]
  fn endpoints_default_errors_rate_limit_request_and_ws_alloc_paths() {
    assert_eq!(Endpoints::default(), Endpoints::mainnet());
    assert_eq!(Endpoints::beta().network(), Network::Beta);

    // ApiErrorResponse::into_api_error and DecodeError helper branches.
    let api_rate = ApiErrorResponse::new(
      400,
      ApiError::new("rate_limited").with_code(ApiErrorCode::RATE_LIMITED),
    );
    assert_eq!(api_rate.clone().into_api_error().error(), "rate_limited");
    let dec_api_rate = DecodeError::Api(api_rate);
    assert!(dec_api_rate.is_rate_limited());
    assert!(!dec_api_rate.is_auth_error());

    let dec_http_429 = DecodeError::HttpStatus(HttpStatusError::from_bytes(429, b"slow down"));
    assert!(dec_http_429.is_rate_limited());
    assert!(!dec_http_429.is_auth_error());

    let dec_api_auth = DecodeError::Api(ApiErrorResponse::new(
      400,
      ApiError::new("bad_auth").with_code(ApiErrorCode::UNAUTHORIZED),
    ));
    assert!(dec_api_auth.is_auth_error());
    assert!(!dec_api_auth.is_rate_limited());

    let dec_acct = DecodeError::Account(AccountDecodeError::InvalidBase64);
    assert_eq!(dec_acct.http_status(), None);
    assert!(dec_acct.api_error().is_none());
    assert!(dec_acct.rpc_error().is_none());
    assert!(!dec_acct.is_rate_limited());
    assert!(!dec_acct.is_auth_error());
    assert!(!dec_acct.is_terminal_auth_refresh_error());

    // RateLimitBudget::default and PhoenixResponseHeaders ignored/blank headers.
    let empty_hdrs =
      PhoenixResponseHeaders::parse([("x-unrelated", "value"), ("x-phoenix-ctr-hash", "   ")]);
    assert!(empty_hdrs.ctr_hash().is_none());
    assert!(empty_hdrs.retry_after().is_none());
    let mut default_budget = RateLimitBudget::default();
    default_budget.apply_response_headers(1_000, &empty_hdrs);
    assert_eq!(default_budget.remaining(1_000), 600);

    // Empty JwtSessionTracker accessors, AccessTokenSource, and EncodedRequest helpers.
    let empty_tracker = JwtSessionTracker::new();
    assert!(empty_tracker.session().is_none());
    assert!(empty_tracker.is_access_expired(0));
    assert!(!empty_tracker.needs_refresh(0, 60));
    assert!(empty_tracker.is_refresh_expired(0));
    assert!(AccessTokenSource::bearer_token(&empty_tracker).is_none());
    assert!(format!("{empty_tracker:?}").contains("has_session"));

    let tok = BearerToken::new("jwt-tok").unwrap();
    let mut auth_req = EncodedRequest::new(
      EndpointSurface::PhoenixRest,
      HttpMethod::Post,
      "/v1/test",
      EncodedBody::Json(b"{}".to_vec()),
      true,
      1,
    );
    assert_eq!(
      auth_req.authorize_with(&empty_tracker),
      Err(AuthError::NoActiveSession)
    );
    auth_req.set_bearer_token(tok.clone());
    assert_eq!(
      auth_req.headers(),
      vec![
        ("content-type", String::from("application/json")),
        ("authorization", String::from("Bearer jwt-tok")),
      ]
    );

    let mut pub_req = EncodedRequest::new(
      EndpointSurface::PhoenixRest,
      HttpMethod::Get,
      "/v1/public",
      EncodedBody::Empty,
      false,
      1,
    );
    pub_req.authorize_with(&empty_tracker).unwrap();
    assert!(pub_req.headers().is_empty());
    let with_tok = pub_req.with_bearer_token(tok);
    assert_eq!(with_tok.headers().len(), 1);

    // WsSession::default + disconnected tick, and L2BookState initial accessors.
    let mut ws = WsSession::default();
    assert!(!ws.is_connected());
    ws.tick(10_000);
    assert!(ws.pop_outbound().is_none());

    let book = L2BookState::new("SOL");
    assert_eq!(book.symbol().as_str(), "SOL");
    assert!(!book.has_snapshot());
    assert_eq!(book.last_slot(), SlotU64::ZERO);
    assert_eq!(book.last_slot_index(), 0);
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod serde_tests {
  use core::str::FromStr as _;
  use std::{format, string::String, vec, vec::Vec};

  use phoenixcurl_types::{
    AssetSymbol, CandleTimeframe, Commitment, ConditionalOrderKind, Decimal, Empty, MarketSymbol,
    NonceId, OrderSequenceNumber, PnlResolution, ProgramIds, ReferralCode, Side, Signature,
    SlotU64, ThinVec, TimestampMs, TimestampSec, TraderPdaIndex, Utf8Bytes,
    rest::{
      auth::{
        AuthSession, PrivyLoginRequest, RefreshTokenRequest, ServiceChallengeRequest,
        ServiceLoginRequest, WalletLoginRequest, WalletTransactionChallengeRequest,
        WalletTransactionLoginRequest,
      },
      ix::{
        ActivateReferralTxRequest, AttachedConditionalSpec, BuildRegisterIxsRequest,
        CancelConditionalOrderRequest, CancelStopLossOrderRequest, CollateralSwapRequest,
        PlaceAttachedConditionalOrderRequest, PlaceIsolatedLimitOrderEnhancedRequest,
        PlaceIsolatedLimitOrderRequest, PlaceIsolatedLimitOrderWithConditionalsRequest,
        PlaceIsolatedMarketOrderEnhancedRequest, PlaceIsolatedMarketOrderRequest,
        PlacePositionConditionalOrderRequest, PlaceStopLossOrderRequest, SendRegisterIxsRequest,
      },
      market::OrderbookSnapshot,
      trader::NotificationsAckRequest,
    },
    rpc::JsonRpcId,
    ws::{WsExchangeSubscription, WsL2BookSubscription, WsOrderbookMessage, WsSubscription},
  };

  use crate::{
    AccessTokenSource, BearerToken, DecodeError, DefaultJsonCodec, EndpointSurface, HttpMethod,
    HttpOperation as _, JsonCodec, JsonError, JwtSessionTracker,
    http::{
      AckNotifications, AckNotificationsUpTo, ActivateReferralTx, BuildAttachedConditionalOrder,
      BuildCancelConditionalOrder, BuildCancelStopLossOrder, BuildCollateralSwap,
      BuildIsolatedLimitOrder, BuildIsolatedLimitOrderEnhanced,
      BuildIsolatedLimitOrderWithConditionals, BuildIsolatedMarketOrder,
      BuildIsolatedMarketOrderEnhanced, BuildPositionConditionalOrder, BuildRegisterIxs,
      BuildStopLossOrder, CheckInvite, CreateServiceChallenge, CreateWalletTransactionChallenge,
      GetAccountInfo, GetAuthNonce, GetCandles, GetCandlesV2, GetCollateralAssets,
      GetCommodityCalendar, GetExchangeKeys, GetExchangeSnapshot, GetExchangeStatus,
      GetExchangeView, GetFundingOverview, GetFundingRates, GetJwks, GetLatestBlockhash,
      GetMarkPrice, GetMarket, GetMarketCalendar, GetMarketCalendarById, GetMarketStats,
      GetMarketStatsLatest, GetMultipleAccounts, GetNextCommodityTransition,
      GetNextMarketCalendarTransition, GetOrderbook, GetPosition, GetPositionEvents,
      GetPositionSeries, GetPositionTrades, GetPriceHistory, GetReferralActivationPermission,
      GetSignatureStatuses, GetTradeFills, GetTraderCapabilities, GetTraderCollateralHistoryV2,
      GetTraderFundingHistory, GetTraderMarketPnl, GetTraderOrdersV2, GetTraderPnl,
      GetTraderPortfolioValues, GetTraderState, GetTraderTradesV2, GetTraderTwap, GetTraderView,
      GetUserCollateralTotals, GetUserFundingHourly, GetUserLiquidationHistory, GetUserOrdersV2,
      GetUserTradesV2, ListFundingOverview, ListMarkets, ListMarketsStatsLatest, ListNotifications,
      ListUserPositions, LoginPrivy, LoginService, LoginWallet, LoginWalletTransaction,
      LogoutAuthSession, RefreshAuthSession, SendRegisterIxs, SendTransaction, SimulateTransaction,
      decode_phoenix_empty, decode_solana_rpc_response,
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
        .with_include_splines(true)
        .with_bypass_execution_band(false)
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/view/orderbook/SOL?include_splines=true&bypass_execution_band=false"
    );
    assert_eq!(
      GetCandlesV2::new("SOL", CandleTimeframe::M5)
        .with_from(TimestampMs::new(1_700_000_000_000))
        .with_limit(100)
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/candles_v2/SOL?timeframe=5m&from=1700000000000&limit=100"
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
        br#"{"channel":"exchange","messageType":"delta","version":1,"sequenceNumber":"101","slot":501,"slotIndex":1,"ops":[]}"#,
        1_250,
      )
      .unwrap();
    assert_eq!(ok_delta.len(), 1);
    assert_eq!(session.last_exchange_sequence(), Some(101));

    let gap_events = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"delta","version":1,"sequenceNumber":"105","slot":505,"slotIndex":0,"ops":[]}"#,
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

    // L2BookState snapshot + WS update + top levels.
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
        br#"{"channel":"l2Book","coin":"SOL","timestamp":1790000000,"slot":502,"slotIndex":1,"bids":[[180.2,15.0]],"asks":[[180.4,6.0]]}"#,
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

  #[test]
  fn jwt_tracker_codec_and_all_rest_and_rpc_operations() {
    let codec = DefaultJsonCodec::default();
    let pk = ProgramIds::PROD_LOG_AUTHORITY;
    let sig_json = format!(r#""{}""#, Signature::ZERO);
    let session_json = br#"{"token_type":"Bearer","access_token":"tok1","expires_in":900,"refresh_token":"ref1","refresh_expires_in":604800}"#;

    // JwtSessionTracker session(), is_access_expired(), AccessTokenSource::bearer_token.
    let s1: AuthSession = codec.decode_slice(session_json).unwrap();
    let tracker = JwtSessionTracker::with_session(s1, 1_000);
    assert!(tracker.session().is_some());
    assert!(!tracker.is_access_expired(1_500));
    assert!(tracker.is_access_expired(1_900));
    assert_eq!(
      AccessTokenSource::bearer_token(&tracker).unwrap().as_str(),
      "tok1"
    );

    // decode_phoenix_empty & decode_solana_rpc_response edge cases.
    assert_eq!(decode_phoenix_empty(&codec, 200, b"{}").unwrap(), Empty);
    assert!(
      decode_phoenix_empty(&codec, 401, br#"{"error":"unauthorized"}"#)
        .unwrap_err()
        .is_api()
    );
    assert!(
      decode_solana_rpc_response::<_, Empty>(
        &codec,
        429,
        br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32005,"message":"rate limited"}}"#,
      )
      .unwrap_err()
      .is_rpc()
    );
    assert!(
      decode_solana_rpc_response::<_, Empty>(&codec, 502, b"bad gateway")
        .unwrap_err()
        .is_http_status()
    );

    // Auth REST operations.
    let nonce_op = GetAuthNonce::new(pk);
    assert_eq!(
      nonce_op
        .decode(&codec, 200, br#"{"nonce_id":"n1","message":"sign me"}"#)
        .unwrap()
        .message(),
      "sign me"
    );
    let jwks = GetJwks
      .decode(&codec, 200, br#"{"keys":[{"kty":"OKP"}]}"#)
      .unwrap();
    assert_eq!(jwks.keys().len(), 1);

    let login_w = LoginWallet::new(WalletLoginRequest::new(
      pk,
      Signature::ZERO,
      NonceId::from_static("n1"),
    ));
    assert_eq!(
      login_w.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/login/wallet"
    );
    assert_eq!(
      login_w
        .decode(&codec, 200, session_json)
        .unwrap()
        .expires_in(),
      900
    );

    let tx_chal = CreateWalletTransactionChallenge::new(WalletTransactionChallengeRequest::new(pk));
    assert_eq!(
      tx_chal.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/wallet/transaction-challenge"
    );
    assert_eq!(
      tx_chal
        .decode(&codec, 200, br#"{"nonce_id":"n1","transaction":"AQ=="}"#)
        .unwrap()
        .transaction(),
      "AQ=="
    );

    let tx_login = LoginWalletTransaction::new(WalletTransactionLoginRequest::new(
      pk,
      NonceId::from_static("n1"),
      "AQ==",
    ));
    assert_eq!(
      tx_login.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/login/wallet/transaction"
    );
    assert_eq!(
      tx_login
        .decode(&codec, 200, session_json)
        .unwrap()
        .expires_in(),
      900
    );

    let svc_chal = CreateServiceChallenge::new(ServiceChallengeRequest::new("svc-1"));
    assert_eq!(
      svc_chal.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/login/service/challenge"
    );
    assert_eq!(
      svc_chal
        .decode(&codec, 200, br#"{"nonce_id":"n1","message":"svc"}"#)
        .unwrap()
        .message(),
      "svc"
    );

    let svc_login = LoginService::new(ServiceLoginRequest::new(
      "svc-1",
      Signature::ZERO,
      NonceId::from_static("n1"),
    ));
    assert_eq!(
      svc_login.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/login/service"
    );
    assert_eq!(
      svc_login
        .decode(&codec, 200, session_json)
        .unwrap()
        .expires_in(),
      900
    );

    let privy = LoginPrivy::new(PrivyLoginRequest::new("privy-tok"));
    assert_eq!(
      privy.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/login/privy"
    );
    assert_eq!(
      privy
        .decode(&codec, 200, session_json)
        .unwrap()
        .expires_in(),
      900
    );

    let refresh = RefreshAuthSession::new(RefreshTokenRequest::new("ref1"));
    assert_eq!(
      refresh.encode(&codec).unwrap().path_and_query(),
      "/v1/auth/refresh"
    );
    assert_eq!(
      refresh
        .decode(&codec, 200, session_json)
        .unwrap()
        .expires_in(),
      900
    );

    // Exchange REST operations.
    let auth_set_json = r#"{"rootAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","riskAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","marketAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","oracleAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ"}"#;
    let keys_json_str = format!(
      r#"{{"globalConfig":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","currentAuthorities":{auth_set_json},"pendingAuthorities":{auth_set_json},"canonicalMint":"EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v","globalVault":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","perpAssetMap":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalTraderIndex":[],"activeTraderBuffer":[],"withdrawQueue":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy"}}"#
    );
    let view_json_str = format!(r#"{{"keys":{keys_json_str},"markets":[]}}"#);
    let snap_json_str = format!(
      r#"{{"version":1,"slot":100,"slotIndex":0,"exchange":{{"programId":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalConfig":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","currentAuthorities":{auth_set_json},"canonicalMint":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","usdcMint":"EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v","globalVault":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","perpAssetMap":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalTraderIndex":[],"activeTraderBuffer":[],"withdrawQueue":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy","pendingWithdrawThrottleReplenishment":"0","exchangeStatusBits":131,"exchangeStatusFeatures":["initialized","active"],"runningState":"active","active":true,"gated":false,"withdrawalsAvailable":true}},"markets":[],"spotCollaterals":[]}}"#
    );
    let market_json = br#"{"symbol":"SOL","assetId":0,"marketStatus":"active","marketPubkey":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","splinePubkey":"RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj","tickSize":100,"baseLotsDecimals":2,"takerFee":0.00035,"makerFee":0.00005,"leverageTiers":[],"riskFactors":{"maintenance":50.0,"backstop":20.0,"highRisk":10.0,"upnl":100.0,"upnlForWithdrawals":70.0,"cancelOrder":75.0},"fundingIntervalSeconds":3600,"fundingPeriodSeconds":28800,"maxFundingRatePerInterval":1305,"openInterestCapBaseLots":"1000","maxLiquidationSizeBaseLots":"100","isolatedOnly":false}"#;
    let cal_json = br#"{"market":"us_equities","loadedAt":"2026-12-25T14:56:37Z","rawJson":"{}"}"#;
    let trans_json = br#"{"market":"us_equities","loadedAt":"2026-12-25T14:56:37Z","utcNextTransition":"2026-12-27T23:00:00Z","nextMarketState":"open","currentState":"afterHours"}"#;

    assert_eq!(
      GetExchangeView.encode(&codec).unwrap().path_and_query(),
      "/v1/view/exchange"
    );
    assert_eq!(
      GetExchangeView
        .decode(&codec, 200, view_json_str.as_bytes())
        .unwrap()
        .keys()
        .canonical_mint(),
      ProgramIds::CANONICAL_USDC_MINT
    );
    assert_eq!(
      GetExchangeSnapshot.encode(&codec).unwrap().path_and_query(),
      "/v1/exchange/snapshot"
    );
    assert_eq!(
      GetExchangeSnapshot
        .decode(&codec, 200, snap_json_str.as_bytes())
        .unwrap()
        .slot(),
      SlotU64::new(100)
    );
    assert_eq!(
      GetExchangeKeys
        .decode(&codec, 200, keys_json_str.as_bytes())
        .unwrap()
        .canonical_mint(),
      ProgramIds::CANONICAL_USDC_MINT
    );
    assert_eq!(
      GetCollateralAssets
        .decode(&codec, 200, br#"{"slot":"100","assets":[]}"#)
        .unwrap()
        .slot()
        .unwrap()
        .get(),
      100
    );
    assert!(ListMarkets.decode(&codec, 200, b"[]").unwrap().is_empty());
    assert_eq!(
      GetCommodityCalendar
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/market/commodity-calendar"
    );
    assert_eq!(
      GetCommodityCalendar
        .decode(&codec, 200, cal_json)
        .unwrap()
        .market(),
      Some("us_equities")
    );
    assert_eq!(
      GetNextCommodityTransition
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/market/next-commodity-market-transition"
    );
    assert_eq!(
      GetNextCommodityTransition
        .decode(&codec, 200, trans_json)
        .unwrap()
        .utc_next_transition(),
      Some("2026-12-27T23:00:00Z")
    );

    assert!(
      GetMarket::new("   ")
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert_eq!(
      GetMarket::new("SOL")
        .decode(&codec, 200, market_json)
        .unwrap()
        .symbol(),
      "SOL"
    );
    assert_eq!(
      GetMarketCalendar::new("NVDA")
        .decode(&codec, 200, cal_json)
        .unwrap()
        .loaded_at(),
      "2026-12-25T14:56:37Z"
    );
    let next_cal = GetNextMarketCalendarTransition::new("NVDA");
    assert_eq!(
      next_cal.encode(&codec).unwrap().path_and_query(),
      "/v1/market/NVDA/next-market-calendar-transition"
    );
    assert_eq!(
      next_cal
        .decode(&codec, 200, trans_json)
        .unwrap()
        .utc_next_transition(),
      Some("2026-12-27T23:00:00Z")
    );
    let cal_by_id = GetMarketCalendarById::new("us_equities");
    assert_eq!(
      cal_by_id.encode(&codec).unwrap().path_and_query(),
      "/v1/market-calendar/us_equities"
    );
    assert_eq!(
      cal_by_id.decode(&codec, 200, cal_json).unwrap().loaded_at(),
      "2026-12-25T14:56:37Z"
    );

    // Market REST operations.
    let stats_json = br#"{"symbol":"SOL","timestamp_ms":"1797011106000","mark_price":180.0,"oracle_price":179.9,"prev_day_mark_price":175.0,"open_interest":1000.0,"day_volume_usd":50000.0,"day_volume_base":280.0,"current_funding_rate":0.001,"eight_hour_funding_rate":0.008,"annualized_funding_rate":8.76}"#;
    let stats_list_json = br#"{"markets":[{"symbol":"SOL","timestamp_ms":"1797011106000","mark_price":180.0,"oracle_price":179.9,"prev_day_mark_price":175.0,"open_interest":1000.0,"day_volume_usd":50000.0,"day_volume_base":280.0,"current_funding_rate":0.001,"eight_hour_funding_rate":0.008,"annualized_funding_rate":8.76}]}"#;
    let stats_hist_json = br#"{"market_id":1,"symbol":"SOL","timeframe":null,"stats":[{"open_interest":1000.0,"total_maker_fees":10.0,"total_taker_fees":20.0,"mark_price":180.0,"spot_price":179.9,"timestamp":"2026-12-25T14:00:00Z","slot":100}]}"#;
    let ob_op = GetOrderbook::new("SOL");
    assert_eq!(
      ob_op.encode(&codec).unwrap().path_and_query(),
      "/v1/view/orderbook/SOL"
    );
    assert_eq!(
      ob_op
        .decode(
          &codec,
          200,
          br#"{"slot":100,"symbol":"SOL","bids":[],"asks":[]}"#
        )
        .unwrap()
        .slot(),
      SlotU64::new(100)
    );
    assert_eq!(
      ListMarketsStatsLatest
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/markets/stats/latest"
    );
    assert_eq!(
      ListMarketsStatsLatest
        .decode(&codec, 200, stats_list_json)
        .unwrap()
        .markets()
        .len(),
      1
    );
    let mstats = GetMarketStats::new("SOL");
    assert_eq!(
      mstats.encode(&codec).unwrap().path_and_query(),
      "/v1/market/SOL/stats"
    );
    assert_eq!(
      mstats
        .decode(&codec, 200, stats_hist_json)
        .unwrap()
        .symbol(),
      "SOL"
    );
    assert_eq!(
      GetMarketStatsLatest::new("SOL")
        .decode(&codec, 200, stats_json)
        .unwrap()
        .symbol(),
      "SOL"
    );
    let mark_op = GetMarkPrice::new("SOL");
    assert_eq!(
      mark_op.encode(&codec).unwrap().path_and_query(),
      "/v1/market/SOL/mark-price"
    );
    assert_eq!(
      mark_op
        .decode(
          &codec,
          200,
          br#"{"slot":100,"slotIndex":1,"symbol":"SOL","markPrice":{"price":180.0,"slot":100}}"#
        )
        .unwrap()
        .symbol(),
      "SOL"
    );
    let ph_op = GetPriceHistory::new("SOL")
      .with_start_time(Utf8Bytes::from_static("2026-12-25T13:00:00Z"))
      .with_end_time(Utf8Bytes::from_static("2026-12-25T14:00:00Z"))
      .with_limit(50)
      .with_timeframe(CandleTimeframe::M5);
    assert!(
      ph_op
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .starts_with("/v1/prices/SOL/history?start_time=")
    );
    assert_eq!(
      ph_op
        .decode(
          &codec,
          200,
          br#"{"market_id":1,"symbol":"SOL","prices":[{"timestamp":"2026-12-25T14:00:00Z","mark_price":180.0,"sequence_number":1}]}"#
        )
        .unwrap()
        .prices()
        .len(),
      1
    );
    let fills_op = GetTradeFills::new("SOL").with_limit(25);
    assert_eq!(
      fills_op.encode(&codec).unwrap().path_and_query(),
      "/v1/trades/SOL/fills?limit=25"
    );
    let fills_json = format!(
      r#"{{"data":[{{"marketSymbol":"SOL","baseQty":"1.0","quoteQty":"180.0","price":"180.0","timestamp":"2026-12-25T14:00:00Z","transactionSignature":{sig_json},"instructionType":"PlaceMarketOrder"}}],"hasMore":false}}"#
    );
    assert_eq!(
      fills_op
        .decode(&codec, 200, fills_json.as_bytes())
        .unwrap()
        .data()
        .len(),
      1
    );
    let candles_op = GetCandles::new("SOL", CandleTimeframe::H1)
      .with_start_time(TimestampMs::new(1_000))
      .with_end_time(TimestampMs::new(2_000))
      .with_limit(50);
    assert_eq!(
      candles_op.encode(&codec).unwrap().path_and_query(),
      "/v1/candles/SOL?timeframe=1h&startTime=1000&endTime=2000&limit=50"
    );
    let candle_json =
      br#"[{"time":1797011100000,"open":179.0,"high":180.0,"low":178.5,"close":179.5,"volume":50.0}]"#;
    assert_eq!(
      candles_op.decode(&codec, 200, candle_json).unwrap().len(),
      1
    );

    let candles_v2_op = GetCandlesV2::new("SOL", CandleTimeframe::M5)
      .with_from(TimestampMs::new(1_000))
      .with_to(TimestampMs::new(2_000))
      .with_limit(50);
    assert_eq!(
      candles_v2_op.encode(&codec).unwrap().path_and_query(),
      "/v1/candles_v2/SOL?timeframe=5m&from=1000&to=2000&limit=50"
    );
    assert_eq!(
      candles_v2_op
        .decode(
          &codec,
          200,
          br#"{"symbol":"SOL","timeframe":"5m","from":1000,"to":2000,"bars":[{"time":1797011100000,"open":179.0,"high":180.0,"low":178.5,"close":179.5}],"page":{"hasMore":false,"nextCursor":null}}"#
        )
        .unwrap()
        .bars()
        .len(),
      1
    );

    let lfo = ListFundingOverview::new().with_per_market_limit(5);
    assert_eq!(
      lfo.encode(&codec).unwrap().path_and_query(),
      "/v1/funding/overview?perMarketLimit=5"
    );
    assert_eq!(
      lfo
        .decode(
          &codec,
          200,
          br#"{"series":[{"marketId":1,"symbol":"SOL","points":[]}]}"#
        )
        .unwrap()
        .series()
        .len(),
      1
    );
    assert_eq!(
      GetFundingOverview::new("SOL")
        .decode(&codec, 200, br#"{"marketId":1,"symbol":"SOL","points":[]}"#)
        .unwrap()
        .symbol(),
      "SOL"
    );
    let fr_op = GetFundingRates::new("SOL")
      .with_start_time(TimestampMs::new(1_000))
      .with_end_time(TimestampMs::new(2_000))
      .with_limit(50);
    assert_eq!(
      fr_op.encode(&codec).unwrap().path_and_query(),
      "/v1/funding/SOL/rates?startTime=1000&endTime=2000&limit=50"
    );
    assert_eq!(
      fr_op
        .decode(
          &codec,
          200,
          br#"{"marketId":1,"symbol":"SOL","rates":[{"timestamp":1797010800,"fundingRatePercentage":"0.001"}]}"#
        )
        .unwrap()
        .rates()
        .len(),
      1
    );

    // Trader REST operations.
    let caps_view = r#"{"placeLimitOrder":{"immediate":true},"placeMarketOrder":{"immediate":true},"riskIncreasingTrade":{"immediate":true},"riskReducingTrade":{"immediate":true},"depositCollateral":{"immediate":true},"withdrawCollateral":{"immediate":true}}"#;
    let ui_zero = r#"{"value":"0","decimals":6,"ui":0.0}"#;
    let trader_view_json = format!(
      r#"{{"flags":63,"state":"active","capabilities":{caps_view},"slot":100,"slotIndex":0,"traderKey":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","traderPdaIndex":0,"traderSubaccountIndex":0,"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","collateralBalance":{ui_zero},"effectiveCollateral":{ui_zero},"effectiveCollateralForWithdrawals":{ui_zero},"unrealizedPnl":{ui_zero},"discountedUnrealizedPnl":{ui_zero},"unsettledFundingOwed":{ui_zero},"accumulatedFunding":{ui_zero},"portfolioValue":{ui_zero},"maintenanceMargin":{ui_zero},"cancelMargin":{ui_zero},"initialMargin":{ui_zero},"initialMarginForWithdrawals":{ui_zero},"riskState":"healthy","riskTier":"safe","makerFeeOverrideMultiplier":1.0,"takerFeeOverrideMultiplier":1.0,"maxPositions":16,"lastDepositSlot":100,"isInActiveTraders":false}}"#
    );
    let trader_state_resp_json = format!(
      r#"{{"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"slot":100,"slotIndex":0,"snapshot":{{"version":1,"capabilities":{{"flags":63,"state":"active","capabilities":{caps_view}}},"makerFeeOverrideMultiplier":1.0,"takerFeeOverrideMultiplier":1.0,"subaccounts":[]}}}}"#
    );

    let tv = GetTraderView::new(pk);
    assert!(
      tv.encode(&codec)
        .unwrap()
        .path_and_query()
        .starts_with("/v1/view/trader/")
    );
    assert_eq!(
      tv.decode(&codec, 200, trader_view_json.as_bytes())
        .unwrap()
        .authority(),
      pk
    );

    assert_eq!(
      GetTraderCapabilities
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/view/trader-capabilities"
    );
    assert_eq!(
      GetTraderCapabilities
        .decode(
          &codec,
          200,
          br#"{"capabilities":[{"key":"placeLimitOrder","displayName":"Place Limit","description":"Places limit orders"}]}"#,
        )
        .unwrap()
        .capabilities()
        .len(),
      1
    );

    let ts = GetTraderState::new(pk);
    assert!(!ts.encode(&codec).unwrap().path_and_query().contains('?'));
    assert_eq!(
      ts.decode(&codec, 200, trader_state_resp_json.as_bytes())
        .unwrap()
        .authority(),
      pk
    );

    let twap = GetTraderTwap::new(pk).with_trader_pda_index(TraderPdaIndex::new(1));
    assert!(
      twap
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/twap?traderPdaIndex=1")
    );
    assert!(
      twap
        .decode(
          &codec,
          200,
          br#"{"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":1,"slot":100,"accounts":[]}"#,
        )
        .unwrap()
        .accounts()
        .is_empty()
    );

    assert!(
      ListUserPositions::new(pk, TraderPdaIndex::new(0))
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/positions?traderPdaIndex=0")
    );
    assert!(
      ListUserPositions::new(pk, TraderPdaIndex::new(0))
        .decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );
    assert!(
      GetTraderPnl::new(pk)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/pnl")
    );
    assert_eq!(
      GetTraderPnl::new(pk)
        .decode(
          &codec,
          200,
          br#"[{"timestamp":100,"startTime":90,"endTime":100,"cumulativePnl":15,"unrealizedPnl":5,"cumulativeFundingPayment":0,"cumulativeTakerFee":0,"cumulativeMakerFee":0}]"#
        )
        .unwrap()[0]
        .cumulative_pnl(),
      Decimal::from(15_u32)
    );
    assert!(
      GetTraderMarketPnl::new(pk, PnlResolution::H1)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/pnl/markets?resolution=1h")
    );
    assert!(
      GetTraderMarketPnl::new(pk, PnlResolution::H1)
        .decode(&codec, 200, b"[]")
        .unwrap()
        .is_empty()
    );
    assert!(
      GetTraderPortfolioValues::new(pk, PnlResolution::H1)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/portfolio-values?resolution=1h")
    );
    assert!(
      GetTraderPortfolioValues::new(pk, PnlResolution::H1)
        .decode(&codec, 200, b"[]")
        .unwrap()
        .is_empty()
    );
    assert!(
      GetUserCollateralTotals::new(pk)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/collateral-totals")
    );
    assert_eq!(
      GetUserCollateralTotals::new(pk)
        .decode(
          &codec,
          200,
          br#"{"totalDeposited":100,"totalWithdrawn":20,"assets":[]}"#
        )
        .unwrap()
        .total_deposited(),
      Decimal::from(100_u32)
    );
    assert!(
      GetUserLiquidationHistory::new(pk)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/liquidation-history")
    );
    assert!(
      GetUserLiquidationHistory::new(pk)
        .decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );
    assert!(
      GetTraderFundingHistory::new(pk)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/funding-history")
    );
    assert!(
      GetTraderFundingHistory::new(pk)
        .decode(&codec, 200, br#"{"events":[],"hasMore":false}"#)
        .unwrap()
        .events()
        .is_empty()
    );
    assert!(
      GetUserFundingHourly::new(pk)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/funding-hourly")
    );
    assert!(
      GetUserFundingHourly::new(pk)
        .decode(&codec, 200, br#"{"events":[],"hasMore":false}"#)
        .unwrap()
        .events()
        .is_empty()
    );
    assert!(
      GetTraderCollateralHistoryV2::new(pk, 10)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/collateral-history-v2?limit=10")
    );
    assert!(
      GetTraderCollateralHistoryV2::new(pk, 10)
        .decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );
    assert!(
      GetUserTradesV2::new(pk, TraderPdaIndex::new(0))
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/trades_v2?trader_pda_index=0")
    );
    assert!(
      GetUserTradesV2::new(pk, TraderPdaIndex::new(0))
        .decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );
    assert!(
      GetTraderTradesV2::new(pk)
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/trades_v2")
    );
    assert!(
      GetTraderTradesV2::new(pk)
        .decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );

    let uo = GetUserOrdersV2::new(pk, 10).with_cursor(Utf8Bytes::from_static("c1"));
    assert!(
      uo.encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/orders_v2?limit=10&cursor=c1")
    );
    assert!(
      uo.decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );

    let to = GetTraderOrdersV2::new(pk, 20).with_cursor(Utf8Bytes::from_static("c2"));
    assert!(
      to.encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/orders_v2?limit=20&cursor=c2")
    );
    assert!(
      to.decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );

    assert_eq!(
      GetPosition::new("pos-1")
        .decode(
          &codec,
          200,
          br#"{"positionId":"pos-1","userPubkey":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"subaccountIndex":0,"marketSymbol":"SOL","side":"long","status":"open","openedAt":"2026-12-25T15:00:00Z","openKey":{"slot":100,"slotIndex":1,"eventIndex":0},"entrySize":"10","avgEntryPrice":"170","exitSize":"0","peakSize":"10","realizedPnl":"0","fundingPayment":"0","fees":"0","netPnl":"0","complete":true}"#
        )
        .unwrap()
        .market_symbol(),
      "SOL"
    );
    let pe = GetPositionEvents::new(pk, "pos-1", TraderPdaIndex::new(0));
    assert!(
      pe.encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/positions/pos-1/events?traderPdaIndex=0")
    );
    assert!(
      pe.decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );
    let pt = GetPositionTrades::new(pk, "pos-1", TraderPdaIndex::new(0));
    assert!(
      pt.encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/positions/pos-1/trades?traderPdaIndex=0")
    );
    assert!(
      pt.decode(&codec, 200, br#"{"data":[],"hasMore":false}"#)
        .unwrap()
        .data()
        .is_empty()
    );
    let ps = GetPositionSeries::new(pk, "pos-1", TraderPdaIndex::new(0));
    assert!(
      ps.encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/positions/pos-1/series?traderPdaIndex=0")
    );
    assert!(
      ps.decode(
        &codec,
        200,
        br#"{"positionId":"pos-1","resolution":"1h","points":[]}"#
      )
      .unwrap()
      .points()
      .is_empty()
    );

    assert!(
      ListNotifications::new(pk)
        .decode(&codec, 200, b"[]")
        .unwrap()
        .is_empty()
    );
    let ack = AckNotifications::new(pk, NotificationsAckRequest::default());
    assert_eq!(ack.decode(&codec, 204, b"").unwrap(), Empty);
    let ack_up = AckNotificationsUpTo::new(
      pk,
      NotificationsAckRequest::new().with_up_to_timestamp(TimestampMs::new(1_000)),
    );
    assert!(
      ack_up
        .encode(&codec)
        .unwrap()
        .path_and_query()
        .ends_with("/notifications/ack/up-to")
    );
    assert_eq!(ack_up.decode(&codec, 200, b"{}").unwrap(), Empty);

    // IX & onboarding REST operations.
    let tx_json = br#"{"transaction":"AQ=="}"#;
    let limit_req = PlaceIsolatedLimitOrderRequest::new(
      pk,
      MarketSymbol::from_static("SOL"),
      Side::Bid,
      Decimal::from(150_u32),
      Decimal::from(10_u32),
      Decimal::from(500_u32),
    );
    let mkt_req = PlaceIsolatedMarketOrderRequest::new(
      pk,
      MarketSymbol::from_static("SOL"),
      Side::Ask,
      Decimal::from(5_u32),
      Decimal::from(200_u32),
    );
    let cond_spec =
      AttachedConditionalSpec::new(ConditionalOrderKind::TakeProfit, Decimal::from(200_u32));

    let op_lim = BuildIsolatedLimitOrder::new(limit_req.clone());
    assert_eq!(
      op_lim.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_mkt = BuildIsolatedMarketOrder::new(mkt_req.clone());
    assert_eq!(
      op_mkt.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/place-isolated-market-order"
    );
    assert_eq!(
      op_mkt.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_lim_enh = BuildIsolatedLimitOrderEnhanced::new(
      PlaceIsolatedLimitOrderEnhancedRequest::new(limit_req.clone()),
    );
    assert_eq!(
      op_lim_enh.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/place-isolated-limit-order-enhanced"
    );
    assert_eq!(
      op_lim_enh
        .decode(&codec, 200, tx_json)
        .unwrap()
        .transaction(),
      Some("AQ==")
    );

    let op_mkt_enh =
      BuildIsolatedMarketOrderEnhanced::new(PlaceIsolatedMarketOrderEnhancedRequest::new(mkt_req));
    assert_eq!(
      op_mkt_enh.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/place-isolated-market-order-enhanced"
    );
    assert_eq!(
      op_mkt_enh
        .decode(&codec, 200, tx_json)
        .unwrap()
        .transaction(),
      Some("AQ==")
    );

    let op_lim_cond = BuildIsolatedLimitOrderWithConditionals::new(
      PlaceIsolatedLimitOrderWithConditionalsRequest::new(limit_req),
    );
    assert_eq!(
      op_lim_cond.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/place-isolated-limit-order-with-conditionals"
    );
    assert_eq!(
      op_lim_cond
        .decode(&codec, 200, tx_json)
        .unwrap()
        .transaction(),
      Some("AQ==")
    );

    let op_sl = BuildStopLossOrder::new(PlaceStopLossOrderRequest::new(
      pk,
      MarketSymbol::from_static("SOL"),
      Side::Ask,
      Decimal::from(140_u32),
    ));
    assert_eq!(
      op_sl.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/place-stop-loss-order"
    );
    assert_eq!(
      op_sl.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_csl = BuildCancelStopLossOrder::new(CancelStopLossOrderRequest::new(
      pk,
      MarketSymbol::from_static("SOL"),
      OrderSequenceNumber::new(1),
    ));
    assert_eq!(
      op_csl.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/cancel-stop-loss-order"
    );
    assert_eq!(
      op_csl.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_ac = BuildAttachedConditionalOrder::new(PlaceAttachedConditionalOrderRequest::new(
      pk,
      MarketSymbol::from_static("SOL"),
      OrderSequenceNumber::new(1),
      cond_spec,
    ));
    assert_eq!(
      op_ac.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/place-attached-conditional-order"
    );
    assert_eq!(
      op_ac.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_pc = BuildPositionConditionalOrder::new(PlacePositionConditionalOrderRequest::new(
      pk,
      MarketSymbol::from_static("SOL"),
      cond_spec,
    ));
    assert_eq!(
      op_pc.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/place-position-conditional-order"
    );
    assert_eq!(
      op_pc.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_cc = BuildCancelConditionalOrder::new(CancelConditionalOrderRequest::new(
      pk,
      MarketSymbol::from_static("SOL"),
      OrderSequenceNumber::new(2),
    ));
    assert_eq!(
      op_cc.encode(&codec).unwrap().path_and_query(),
      "/v1/ix/cancel-conditional-order"
    );
    assert_eq!(
      op_cc.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_swap = BuildCollateralSwap::new(CollateralSwapRequest::new(
      pk,
      AssetSymbol::from_static("SOL"),
      AssetSymbol::from_static("USDC"),
      Decimal::from(1_u32),
    ));
    assert_eq!(
      op_swap.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_reg = BuildRegisterIxs::new(BuildRegisterIxsRequest::new(pk));
    assert_eq!(
      op_reg.encode(&codec).unwrap().path_and_query(),
      "/v1/exchange/build-register-ixs"
    );
    assert_eq!(
      op_reg.decode(&codec, 200, tx_json).unwrap().transaction(),
      Some("AQ==")
    );

    let op_send_reg = SendRegisterIxs::new(SendRegisterIxsRequest::new("AQ=="));
    assert_eq!(
      op_send_reg.encode(&codec).unwrap().path_and_query(),
      "/v1/exchange/send-register-ixs"
    );
    assert_eq!(
      op_send_reg
        .decode(&codec, 200, sig_json.as_bytes())
        .unwrap(),
      Signature::ZERO
    );

    let op_act_ref = ActivateReferralTx::new(ActivateReferralTxRequest::new(
      pk,
      ReferralCode::from_static("REF"),
    ));
    assert_eq!(
      op_act_ref.encode(&codec).unwrap().path_and_query(),
      "/v1/referral/activate-tx"
    );
    assert_eq!(
      op_act_ref
        .decode(&codec, 200, tx_json)
        .unwrap()
        .transaction(),
      Some("AQ==")
    );

    assert!(
      CheckInvite::new(pk)
        .decode(
          &codec,
          200,
          br#"{"whitelisted":true,"whitelisted_at":null,"invite_code_used":null}"#,
        )
        .unwrap()
        .whitelisted()
    );
    assert_eq!(
      GetReferralActivationPermission
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/referral/activation-permission"
    );
    assert_eq!(
      GetReferralActivationPermission
        .decode(
          &codec,
          200,
          br#"{"trader_onboarder":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","risk_authority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","permission_account":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy"}"#,
        )
        .unwrap()
        .trader_onboarder(),
      pk
    );

    // Solana JSON-RPC validation error & decode paths.
    assert!(
      GetMultipleAccounts::new(JsonRpcId::new(1), ThinVec::empty())
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    let multi = GetMultipleAccounts::new(JsonRpcId::new(2), ThinVec::from_slice(&[pk]));
    assert_eq!(
      multi
        .decode(
          &codec,
          200,
          br#"{"jsonrpc":"2.0","id":2,"result":{"context":{"slot":100},"value":[null]}}"#,
        )
        .unwrap()
        .value()
        .len(),
      1
    );

    let bh = GetLatestBlockhash::new(JsonRpcId::new(3)).with_commitment(Commitment::Finalized);
    assert!(
      String::from_utf8_lossy(bh.encode(&codec).unwrap().body().as_bytes()).contains("finalized")
    );
    assert_eq!(
      bh.decode(
        &codec,
        200,
        br#"{"jsonrpc":"2.0","id":3,"result":{"context":{"slot":100},"value":{"blockhash":"11111111111111111111111111111111","lastValidBlockHeight":200}}}"#,
      )
      .unwrap()
      .value()
      .last_valid_block_height(),
      200
    );

    assert!(
      SimulateTransaction::new(JsonRpcId::new(4), "   ")
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert!(
      SimulateTransaction::new(JsonRpcId::new(4), "AQ==")
        .decode(
          &codec,
          200,
          br#"{"jsonrpc":"2.0","id":4,"result":{"context":{"slot":100},"value":{"err":null}}}"#,
        )
        .unwrap()
        .value()
        .is_ok()
    );

    assert!(
      SendTransaction::new(JsonRpcId::new(5), "")
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    let send_rpc_resp = format!(r#"{{"jsonrpc":"2.0","id":5,"result":{sig_json}}}"#);
    assert_eq!(
      SendTransaction::new(JsonRpcId::new(5), "AQ==")
        .decode(&codec, 200, send_rpc_resp.as_bytes())
        .unwrap(),
      Signature::ZERO
    );

    assert!(
      GetSignatureStatuses::new(JsonRpcId::new(6), ThinVec::empty())
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert_eq!(
      GetSignatureStatuses::new(JsonRpcId::new(6), ThinVec::from_slice(&[Signature::ZERO]))
        .decode(
          &codec,
          200,
          br#"{"jsonrpc":"2.0","id":6,"result":{"context":{"slot":100},"value":[null]}}"#,
        )
        .unwrap()
        .value()
        .len(),
      1
    );
  }

  #[test]
  fn ws_book_and_session_edge_cases() {
    let codec = DefaultJsonCodec::default();
    let mut book = L2BookState::new("SOL");

    // Wrong symbol REST snapshot -> false.
    let btc_snap: OrderbookSnapshot = codec
      .decode_slice(br#"{"slot":500,"symbol":"BTC","bids":[[100.0,1.0]],"asks":[[101.0,1.0]]}"#)
      .unwrap();
    assert!(!book.apply_rest_snapshot(&btc_snap));

    // Orderbook WS frame: wrong symbol, valid with slot+slotIndex, stale slot, newer without slotIndex.
    let btc_ob: WsOrderbookMessage = codec
      .decode_slice(
        br#"{"symbol":"BTC","orderbook":{"bids":[[100.0,1.0]],"asks":[[101.0,1.0]]},"slot":500}"#,
      )
      .unwrap();
    assert!(!book.apply_orderbook(&btc_ob));

    let sol_ob1: WsOrderbookMessage = codec
      .decode_slice(
        br#"{"symbol":"SOL","orderbook":{"bids":[[180.0,5.0]],"asks":[[181.0,3.0]],"mid":180.5},"slot":500,"slotIndex":2}"#,
      )
      .unwrap();
    assert!(book.apply_orderbook(&sol_ob1));
    assert!(book.has_snapshot());
    assert_eq!(book.last_slot(), SlotU64::new(500));
    assert_eq!(book.last_slot_index(), 2);

    let sol_ob_stale: WsOrderbookMessage = codec
      .decode_slice(
        br#"{"symbol":"SOL","orderbook":{"bids":[[170.0,1.0]],"asks":[[171.0,1.0]]},"slot":500,"slotIndex":1}"#,
      )
      .unwrap();
    assert!(!book.apply_orderbook(&sol_ob_stale));

    let sol_ob2: WsOrderbookMessage = codec
      .decode_slice(
        br#"{"symbol":"SOL","orderbook":{"bids":[[180.5,4.0]],"asks":[[181.5,2.0]]},"slot":501}"#,
      )
      .unwrap();
    assert!(book.apply_orderbook(&sol_ob2));
    assert_eq!(book.last_slot(), SlotU64::new(501));
    assert_eq!(book.last_slot_index(), 0);

    // L2Book WS frame: wrong symbol and stale slot -> false.
    let mut session = WsSession::new(WsSessionConfig::default());
    let btc_l2_ev = session
      .on_text_frame(
        &codec,
        br#"{"channel":"l2Book","coin":"BTC","timestamp":1797011100,"slot":600,"slotIndex":0,"bids":[[100.0,1.0]],"asks":[[101.0,1.0]]}"#,
        1_000,
      )
      .unwrap();
    let WsEvent::Message(btc_l2_msg) = &btc_l2_ev[0] else {
      panic!("expected l2Book message");
    };
    assert!(!book.apply_l2_book(btc_l2_msg.try_unwrap_l2_book_ref().unwrap().as_ref()));

    let stale_l2_ev = session
      .on_text_frame(
        &codec,
        br#"{"channel":"l2Book","coin":"SOL","timestamp":1797011100,"slot":499,"slotIndex":0,"bids":[[100.0,1.0]],"asks":[[101.0,1.0]]}"#,
        1_050,
      )
      .unwrap();
    let WsEvent::Message(stale_l2_msg) = &stale_l2_ev[0] else {
      panic!("expected l2Book message");
    };
    assert!(!book.apply_l2_book(stale_l2_msg.try_unwrap_l2_book_ref().unwrap().as_ref()));

    // Exchange sequence tracking when exchange is not in desired subscriptions -> no outbound on gap.
    let _ = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"delta","version":1,"sequenceNumber":"1","slot":502,"slotIndex":0,"ops":[]}"#,
        1_100,
      )
      .unwrap();
    let _ = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"delta","version":1,"sequenceNumber":"2","slot":503,"slotIndex":0,"ops":[]}"#,
        1_150,
      )
      .unwrap();
    let gap_no_desired = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"delta","version":1,"sequenceNumber":"10","slot":510,"slotIndex":0,"ops":[]}"#,
        1_200,
      )
      .unwrap();
    assert_eq!(gap_no_desired.len(), 2);
    assert!(session.drain_outbound().is_empty());

    // Disconnected unsubscribe removes desired without queuing outbound.
    let ex_sub = WsSubscription::Exchange(WsExchangeSubscription::default());
    assert!(session.subscribe(&codec, ex_sub.clone()).unwrap());
    assert!(session.unsubscribe(&codec, &ex_sub).unwrap());
    assert!(session.drain_outbound().is_empty());

    // Connected exchange unsubscribe + subscriptionStatus unsubscribed reset sequence.
    assert!(session.subscribe(&codec, ex_sub.clone()).unwrap());
    let _ = session.on_connected(&codec, 2_000).unwrap();
    let _ = session.drain_outbound();
    let _ = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"snapshot","version":1,"sequenceNumber":"50","slot":10,"slotIndex":0,"reason":"snapshot","exchange":{"programId":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalConfig":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","currentAuthorities":{"rootAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","riskAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","marketAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","oracleAuthority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ"},"canonicalMint":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","usdcMint":"EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v","globalVault":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","perpAssetMap":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalTraderIndex":[],"activeTraderBuffer":[],"withdrawQueue":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy","pendingWithdrawThrottleReplenishment":"0","exchangeStatusBits":131,"exchangeStatusFeatures":["initialized","active"],"runningState":"active","active":true,"gated":false,"withdrawalsAvailable":true},"markets":[],"spotCollaterals":[]}"#,
        2_050,
      )
      .unwrap();
    assert_eq!(session.last_exchange_sequence(), Some(50));
    let _ = session
      .on_text_frame(
        &codec,
        br#"{"channel":"subscriptionStatus","status":"unsubscribed","subscription":{"channel":"exchange"}}"#,
        2_100,
      )
      .unwrap();
    assert_eq!(session.last_exchange_sequence(), None);
    let _ = session
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"encodedSnapshot","encoding":"base64+zstd","payload":"AA==","sequenceNumber":"60","slot":11}"#,
        2_150,
      )
      .unwrap();
    assert_eq!(session.last_exchange_sequence(), Some(60));
    assert!(session.unsubscribe(&codec, &ex_sub).unwrap());
    assert_eq!(session.last_exchange_sequence(), None);

    // Sequence gap with auto_resubscribe_on_exchange_gap = false queues no outbound frames.
    let mut no_auto =
      WsSession::new(WsSessionConfig::new().with_auto_resubscribe_on_exchange_gap(false));
    assert!(no_auto.subscribe(&codec, ex_sub).unwrap());
    let _ = no_auto.on_connected(&codec, 3_000).unwrap();
    let _ = no_auto.drain_outbound();
    let _ = no_auto
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"encodedSnapshot","encoding":"base64+zstd","payload":"AA==","sequenceNumber":"10","slot":10}"#,
        3_050,
      )
      .unwrap();
    let gap_ev = no_auto
      .on_text_frame(
        &codec,
        br#"{"channel":"exchange","messageType":"delta","sequenceNumber":"15","slot":15,"slotIndex":0}"#,
        3_100,
      )
      .unwrap();
    assert!(gap_ev[0].is_exchange_sequence_gap());
    assert!(no_auto.drain_outbound().is_empty());

    // Custom JsonCodec error & non-UTF-8 error paths in encode_client_message.
    struct FailCodec;
    impl JsonCodec for FailCodec {
      fn encode_vec<T: serde::Serialize + ?Sized>(&self, _value: &T) -> Result<Vec<u8>, JsonError> {
        Err(JsonError::new(Utf8Bytes::from_static("encode boom")))
      }

      fn decode_slice<T: serde::de::DeserializeOwned>(
        &self,
        _bytes: &[u8],
      ) -> Result<T, JsonError> {
        Err(JsonError::new(Utf8Bytes::from_static("decode boom")))
      }
    }

    struct InvalidUtf8Codec;
    impl JsonCodec for InvalidUtf8Codec {
      fn encode_vec<T: serde::Serialize + ?Sized>(&self, _value: &T) -> Result<Vec<u8>, JsonError> {
        Ok(vec![0xFF, 0xFE])
      }

      fn decode_slice<T: serde::de::DeserializeOwned>(
        &self,
        _bytes: &[u8],
      ) -> Result<T, JsonError> {
        Err(JsonError::new(Utf8Bytes::from_static("unused")))
      }
    }

    let mut err_ws = WsSession::new(WsSessionConfig::default());
    let _ = err_ws.on_connected(&codec, 4_000).unwrap();
    assert!(
      err_ws
        .subscribe(&FailCodec, WsSubscription::AllMids)
        .unwrap_err()
        .is_encode()
    );
    assert!(
      err_ws
        .subscribe(&InvalidUtf8Codec, WsSubscription::SpotCollateralStats)
        .unwrap_err()
        .is_encode()
    );
  }
}
