#![cfg(all(feature = "std", feature = "transport", feature = "serde"))]

use core::{
  fmt,
  future::Future,
  pin::Pin,
  task::{Context, Poll, Waker},
  time::Duration,
};
use std::{collections::VecDeque, sync::Mutex};

#[cfg(any(feature = "ureq", feature = "reqwest"))]
use phoenixcurl::transport::HttpClientOptions;
use phoenixcurl::{
  http::{
    AsyncHttpClient, HttpClientError, SyncHttpClient, apply_response_headers, build_raw_request,
    parse_response_headers,
  },
  proto::{
    AUTHORIZATION_HEADER, AccessTokenSource, AuthError, BearerToken, DecodeError, DefaultJsonCodec,
    EncodedBody, EncodedRequest, EndpointOptions, EndpointSurface, Endpoints, HttpMethod,
    JsonCodec, JwtSessionTracker, Network, RateLimitBudget, RateLimitConfig,
    http::{
      GetAccountInfo, GetExchangeStatus, GetLatestBlockhash, GetMarket, GetMultipleAccounts,
      GetPriceHistory, ListNotifications,
    },
    ws::{WsEvent, WsSessionConfig},
  },
  transport::{
    AsyncHttpTransport, AsyncWsConnector, AsyncWsTransport, BoxHttpFuture, BoxWsFuture,
    RawHttpRequest, RawHttpResponse, ResolvedWsConnectOptions, SyncHttpTransport, SyncWsConnector,
    SyncWsTransport, WsConnectOptions, WsFrame,
    http_types::{HeaderMap, HeaderName, HeaderValue, StatusCode, Version, header::CONTENT_TYPE},
  },
  types::{
    MarketSymbol, NonceId, ProgramIds, Signature, SlotU64, ThinVec,
    rest::auth::{AuthSession, WalletLoginRequest},
    rpc::JsonRpcId,
    ws::{WsExchangeSubscription, WsL2BookSubscription, WsSubscription},
  },
  ws::{AsyncWsClient, SyncWsClient, WsClientError, WsClientOptions},
};

fn assert_send<T: Send>(_: &T) {}

fn block_on<F: Future>(fut: F) -> F::Output {
  let mut cx = Context::from_waker(Waker::noop());
  let mut fut = Box::pin(fut);
  loop {
    match Pin::as_mut(&mut fut).poll(&mut cx) {
      Poll::Ready(out) => return out,
      Poll::Pending => std::thread::yield_now(),
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MockErr(&'static str);

impl fmt::Display for MockErr {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.0)
  }
}

impl std::error::Error for MockErr {}

#[derive(Debug)]
struct MockHttp {
  requests: Mutex<Vec<RawHttpRequest>>,
  responses: Mutex<VecDeque<Result<RawHttpResponse, MockErr>>>,
}

impl MockHttp {
  fn new(responses: Vec<Result<RawHttpResponse, MockErr>>) -> Self {
    Self {
      requests: Mutex::new(Vec::new()),
      responses: Mutex::new(responses.into()),
    }
  }
}

impl SyncHttpTransport for MockHttp {
  type Error = MockErr;

  fn send(&self, request: RawHttpRequest) -> Result<RawHttpResponse, Self::Error> {
    self.requests.lock().unwrap().push(request);
    self
      .responses
      .lock()
      .unwrap()
      .pop_front()
      .unwrap_or(Err(MockErr("no mock response")))
  }
}

impl AsyncHttpTransport for MockHttp {
  type Error = MockErr;

  fn send<'a>(
    &'a self,
    request: RawHttpRequest,
  ) -> BoxHttpFuture<'a, Result<RawHttpResponse, Self::Error>> {
    let res = SyncHttpTransport::send(self, request);
    Box::pin(async move { res })
  }
}

fn raw_response(status: u16, body: &[u8]) -> RawHttpResponse {
  RawHttpResponse::new(
    StatusCode::from_u16(status).unwrap(),
    Version::HTTP_11,
    HeaderMap::new(),
    body.to_vec(),
  )
}

#[derive(Debug)]
struct MockWs {
  sent: Vec<WsFrame>,
  inbound: VecDeque<Result<Option<WsFrame>, MockErr>>,
  fail_send: bool,
  fail_close: bool,
  closed: bool,
}

impl MockWs {
  fn new(inbound: Vec<Result<Option<WsFrame>, MockErr>>) -> Self {
    Self {
      sent: Vec::new(),
      inbound: inbound.into(),
      fail_send: false,
      fail_close: false,
      closed: false,
    }
  }
}

impl SyncWsTransport for MockWs {
  type Error = MockErr;

  fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
    if self.fail_send {
      return Err(MockErr("send failed"));
    }
    self.sent.push(frame);
    Ok(())
  }

  fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
    self.inbound.pop_front().unwrap_or(Ok(Some(WsFrame::Close)))
  }

  fn close(&mut self) -> Result<(), Self::Error> {
    if self.fail_close {
      return Err(MockErr("close failed"));
    }
    self.closed = true;
    Ok(())
  }
}

impl AsyncWsTransport for MockWs {
  type Error = MockErr;

  fn send_frame(&mut self, frame: WsFrame) -> BoxWsFuture<'_, Result<(), Self::Error>> {
    let res = SyncWsTransport::send_frame(self, frame);
    Box::pin(async move { res })
  }

  fn read_frame(&mut self) -> BoxWsFuture<'_, Result<Option<WsFrame>, Self::Error>> {
    let res = self.inbound.pop_front().unwrap_or(Ok(None));
    Box::pin(async move { res })
  }

  fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>> {
    let res = SyncWsTransport::close(self);
    Box::pin(async move { res })
  }
}

#[derive(Debug)]
struct MockWsConnector {
  fail_connect: bool,
  seen_url: Mutex<Option<String>>,
  seen_auth: Mutex<Option<String>>,
  inbound: Mutex<Vec<Result<Option<WsFrame>, MockErr>>>,
}

impl MockWsConnector {
  fn new(inbound: Vec<Result<Option<WsFrame>, MockErr>>) -> Self {
    Self {
      fail_connect: false,
      seen_url: Mutex::new(None),
      seen_auth: Mutex::new(None),
      inbound: Mutex::new(inbound),
    }
  }

  fn failing() -> Self {
    Self {
      fail_connect: true,
      seen_url: Mutex::new(None),
      seen_auth: Mutex::new(None),
      inbound: Mutex::new(Vec::new()),
    }
  }
}

impl SyncWsConnector for MockWsConnector {
  type Transport = MockWs;

  fn connect(
    &self,
    options: &ResolvedWsConnectOptions,
  ) -> Result<Self::Transport, <Self::Transport as SyncWsTransport>::Error> {
    if self.fail_connect {
      return Err(MockErr("connect failed"));
    }
    *self.seen_url.lock().unwrap() = Some(options.ws_url().to_owned());
    *self.seen_auth.lock().unwrap() = options
      .default_headers()
      .get(AUTHORIZATION_HEADER)
      .and_then(|v| v.to_str().ok())
      .map(str::to_owned);
    let frames = core::mem::take(&mut *self.inbound.lock().unwrap());
    Ok(MockWs::new(frames))
  }
}

impl AsyncWsConnector for MockWsConnector {
  type Transport = MockWs;

  fn connect<'a>(
    &'a self,
    options: &'a ResolvedWsConnectOptions,
  ) -> BoxWsFuture<'a, Result<Self::Transport, <Self::Transport as AsyncWsTransport>::Error>> {
    let res = SyncWsConnector::connect(self, options);
    Box::pin(async move { res })
  }
}

const SESSION_1_JSON: &[u8] = br#"{"token_type":"Bearer","access_token":"jwt-secret-1","expires_in":900,"refresh_token":"ref-secret-1","refresh_expires_in":604800}"#;
const SESSION_2_JSON: &[u8] = br#"{"token_type":"Bearer","access_token":"jwt-secret-2","expires_in":900,"refresh_token":"ref-secret-2","refresh_expires_in":604800}"#;
const STATUS_OK_JSON: &[u8] =
  br#"{"active":true,"runningState":"active","gated":true,"withdrawalsAvailable":true}"#;
const ACCOUNT_OK_JSON: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":{"context":{"slot":480290759},"value":{"lamports":1000,"owner":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","data":["SGVsbG8=","base64"],"executable":false,"rentEpoch":0,"space":5}}}"#;
const RPC_ERR_JSON: &[u8] =
  br#"{"jsonrpc":"2.0","id":7,"error":{"code":-32005,"message":"Node is behind"}}"#;
const REFRESH_EXPIRED_JSON: &[u8] =
  br#"{"error":"refresh_expired","message":"login again","code":401}"#;

fn sample_session(bytes: &[u8]) -> AuthSession {
  DefaultJsonCodec::default().decode_slice(bytes).unwrap()
}

fn sample_wallet_login() -> WalletLoginRequest {
  WalletLoginRequest::new(
    ProgramIds::PROD_PHOENIX,
    Signature::ZERO,
    NonceId::from_static("nonce-1"),
  )
}

#[test]
fn http_clients_sync_async_auth_sessions_rpc_headers_and_errors() {
  let ep = EndpointOptions::official(Network::Mainnet)
    .with_solana_rpc_url("https://rpc.example.com/?api-key=rpc-secret")
    .resolve()
    .unwrap();

  let post_encoded = EncodedRequest::new(
    EndpointSurface::PhoenixRest,
    HttpMethod::Post,
    "/v1/ix/swap",
    EncodedBody::Json(b"{}".to_vec()),
    true,
    1,
  )
  .with_bearer_token(BearerToken::new("http-jwt-secret").unwrap());
  let raw = build_raw_request(&ep, &post_encoded).unwrap();
  assert_eq!(raw.headers().get(CONTENT_TYPE).unwrap(), "application/json");
  assert!(raw.headers().contains_key(AUTHORIZATION_HEADER));
  assert!(!format!("{raw:?}").contains("http-jwt-secret"));

  let mut hdrs = HeaderMap::new();
  hdrs.insert(
    HeaderName::from_static("x-phoenix-ctr-hash"),
    HeaderValue::from_static("hash-abc"),
  );
  hdrs.insert(
    HeaderName::from_static("retry-after"),
    HeaderValue::from_static("7"),
  );
  let resp_with_hdrs = RawHttpResponse::new(
    StatusCode::TOO_MANY_REQUESTS,
    Version::HTTP_11,
    hdrs,
    Vec::new(),
  );
  let parsed = parse_response_headers(resp_with_hdrs.headers());
  assert_eq!(parsed.ctr_hash(), Some("hash-abc"));
  assert_eq!(parsed.retry_after(), Some(Duration::from_secs(7)));
  let mut budget = RateLimitBudget::new(RateLimitConfig::new(10, 60_000));
  let applied = apply_response_headers(&mut budget, 1_000, resp_with_hdrs.headers());
  assert_eq!(applied.retry_after_secs(), Some(7));
  assert_eq!(budget.remaining(1_000), 0);
  let empty_hdrs = parse_response_headers(raw_response(200, b"").headers());
  assert_eq!(empty_hdrs.ctr_hash(), None);
  assert_eq!(empty_hdrs.retry_after(), None);

  let bad_opts = EndpointOptions::official(Network::Mainnet).with_rest_base_url("ftp://bad");
  assert!(SyncHttpClient::from_endpoint_options(&bad_opts, MockHttp::new(vec![])).is_err());
  assert!(AsyncHttpClient::from_endpoint_options(&bad_opts, MockHttp::new(vec![])).is_err());

  // SyncHttpClient full surface.
  let mut sync_client = SyncHttpClient::from_endpoint_options(
    &EndpointOptions::official(Network::Beta)
      .with_solana_rpc_url("https://beta-rpc.example.com/?api-key=sync-rpc-secret"),
    MockHttp::new(vec![
      Ok(raw_response(200, STATUS_OK_JSON)),
      Ok(raw_response(200, ACCOUNT_OK_JSON)),
      Ok(raw_response(200, b"[]")),
      Ok(raw_response(
        200,
        br#"{"market_id":1,"symbol":"SOL","prices":[]}"#,
      )),
      Ok(raw_response(200, SESSION_1_JSON)),
      Ok(raw_response(200, SESSION_2_JSON)),
      Ok(raw_response(503, b"service unavailable")),
      Ok(raw_response(401, REFRESH_EXPIRED_JSON)),
      Ok(raw_response(204, b"")),
      Ok(raw_response(200, RPC_ERR_JSON)),
      Ok(raw_response(502, b"<html>502</html>")),
    ]),
  )
  .unwrap()
  .with_bearer_token(BearerToken::new("sync-static-secret").unwrap())
  .with_opt_bearer_token(None)
  .with_opt_bearer_token(Some(BearerToken::new("sync-static-2").unwrap()));
  assert_eq!(sync_client.endpoints().network(), Network::Beta);
  assert_eq!(
    AccessTokenSource::bearer_token(&sync_client)
      .unwrap()
      .as_str(),
    "sync-static-2"
  );
  let dbg = format!("{sync_client:?}");
  assert!(!dbg.contains("sync-static-2"));
  assert!(!dbg.contains("sync-rpc-secret"));
  let _ = sync_client.transport_mut();
  let _ = sync_client.session();
  let _ = sync_client.session_mut();

  // Encode errors fire before transport I/O.
  let enc_err = sync_client.execute(&GetMarket::new("")).unwrap_err();
  assert!(enc_err.is_encode());
  assert!(!enc_err.to_string().is_empty());
  let rpc_enc_err = sync_client
    .execute(&GetMultipleAccounts::new(JsonRpcId::new(2), ThinVec::new()))
    .unwrap_err();
  assert!(rpc_enc_err.is_encode());

  // Public Phoenix REST + Solana JSON-RPC + authenticated routes (client token + external source).
  let status = sync_client
    .execute_with_codec(&GetExchangeStatus, &DefaultJsonCodec::default())
    .unwrap();
  assert_eq!(status.status(), StatusCode::OK);
  assert!(status.into_body().active());

  let acct = sync_client
    .execute(&GetAccountInfo::new(
      JsonRpcId::new(1),
      ProgramIds::PROD_GLOBAL_CONFIG,
    ))
    .unwrap()
    .into_body();
  assert_eq!(acct.context().slot(), SlotU64::new(480_290_759));

  let notifs = sync_client
    .execute(&ListNotifications::new(ProgramIds::PROD_PHOENIX))
    .unwrap()
    .into_body();
  assert!(notifs.is_empty());

  let ext_token = BearerToken::new("external-jwt").unwrap();
  let hist = sync_client
    .execute_authorized(&GetPriceHistory::new("SOL"), &ext_token)
    .unwrap()
    .into_body();
  assert!(hist.prices().is_empty());

  // JWT session lifecycle: refresh without session -> AuthError::NoActiveSession.
  assert!(sync_client.refresh_session().unwrap_err().is_auth());
  assert!(sync_client.logout_session().unwrap_err().is_auth());

  // Wallet login installs session, refresh rotates (preserving grace token), transient 503 keeps
  // session, terminal 401 refresh_expired invalidates session, and logout clears session.
  let logged_in = sync_client.login_wallet(sample_wallet_login()).unwrap();
  assert_eq!(logged_in.status(), StatusCode::OK);
  assert_eq!(logged_in.into_body().access_token(), "jwt-secret-1");
  assert!(sync_client.session().has_session());
  assert!(!format!("{sync_client:?}").contains("jwt-secret-1"));
  assert!(!format!("{sync_client:?}").contains("ref-secret-1"));

  let rotated = sync_client.refresh_session().unwrap();
  assert_eq!(rotated.status(), StatusCode::OK);
  assert_eq!(rotated.into_body().access_token(), "jwt-secret-2");
  assert_eq!(sync_client.bearer_token().unwrap().as_str(), "jwt-secret-2");

  let transient_err = sync_client.refresh_session().unwrap_err();
  assert!(matches!(
    transient_err,
    HttpClientError::Decode(ref failed)
      if failed.response().status() == StatusCode::SERVICE_UNAVAILABLE
        && !failed.error().is_terminal_auth_refresh_error()
  ));
  assert!(sync_client.session().has_session());

  let terminal_err = sync_client.refresh_session().unwrap_err();
  assert!(matches!(
    terminal_err,
    HttpClientError::Decode(ref failed)
      if failed.response().status() == StatusCode::UNAUTHORIZED
        && failed.error().is_terminal_auth_refresh_error()
  ));
  assert!(!sync_client.session().has_session());

  sync_client.set_session(sample_session(SESSION_1_JSON));
  let logged_out = sync_client.logout_session().unwrap();
  assert_eq!(logged_out.status(), StatusCode::NO_CONTENT);
  assert!(!sync_client.session().has_session());
  assert!(sync_client.bearer_token().is_none());

  // Auth error on authenticated route when unauthenticated.
  let auth_err = sync_client
    .execute(&ListNotifications::new(ProgramIds::PROD_PHOENIX))
    .unwrap_err();
  assert!(auth_err.is_auth());
  assert!(matches!(
    auth_err,
    HttpClientError::Auth(AuthError::NoActiveSession)
  ));
  assert!(!auth_err.to_string().is_empty());

  // Decode errors: Solana JSON-RPC error + non-JSON HTTP 502.
  let rpc_err = sync_client
    .execute(&GetLatestBlockhash::new(JsonRpcId::new(7)))
    .unwrap_err();
  assert!(rpc_err.is_decode());
  assert!(matches!(
    rpc_err,
    HttpClientError::Decode(ref failed)
      if failed.response().status() == StatusCode::OK
        && matches!(failed.error(), DecodeError::Rpc(_))
  ));

  let gw_err = sync_client.execute(&GetExchangeStatus).unwrap_err();
  assert!(matches!(
    gw_err,
    HttpClientError::Decode(ref failed)
      if failed.response().status() == StatusCode::BAD_GATEWAY
        && failed.response().body() == b"<html>502</html>"
  ));

  // Non-ASCII BearerToken triggers HttpClientError::Options before transport I/O.
  let bad_hdr_sync = SyncHttpClient::official(Network::Mainnet, MockHttp::new(vec![]))
    .with_bearer_token(BearerToken::new("bad\u{00e9}").unwrap());
  let opt_err = bad_hdr_sync
    .execute(&ListNotifications::new(ProgramIds::PROD_PHOENIX))
    .unwrap_err();
  assert!(opt_err.is_options());
  assert!(!opt_err.to_string().is_empty());

  // Builders & Clone coverage (`with_session`, `with_session_tracker`, `clear_session`).
  let mut cloneable_sync = SyncHttpClient::new(Endpoints::mainnet(), ())
    .with_session(sample_session(SESSION_1_JSON))
    .with_session_tracker(JwtSessionTracker::with_session(
      sample_session(SESSION_2_JSON),
      1_000,
    ));
  let cloned_sync = cloneable_sync.clone();
  assert_eq!(cloned_sync.endpoints(), cloneable_sync.endpoints());
  assert_eq!(cloned_sync.bearer_token().unwrap().as_str(), "jwt-secret-2");
  cloneable_sync.clear_session();
  assert!(!cloneable_sync.session().has_session());

  let inner_sync = sync_client.into_transport();
  let sync_reqs = inner_sync.requests.lock().unwrap();
  assert_eq!(sync_reqs.len(), 11);
  // Solana RPC call (#1) never received Phoenix Authorization header.
  assert!(!sync_reqs[1].headers().contains_key(AUTHORIZATION_HEADER));
  // External token call (#3) carried external-jwt.
  assert_eq!(
    sync_reqs[3]
      .headers()
      .get(AUTHORIZATION_HEADER)
      .unwrap()
      .to_str()
      .unwrap(),
    "Bearer external-jwt"
  );

  // AsyncHttpClient full surface + Send future verification.
  let mut async_client = AsyncHttpClient::new(
    ep,
    MockHttp::new(vec![
      Ok(raw_response(200, STATUS_OK_JSON)),
      Ok(raw_response(200, ACCOUNT_OK_JSON)),
      Ok(raw_response(
        200,
        br#"{"market_id":1,"symbol":"SOL","prices":[]}"#,
      )),
      Ok(raw_response(200, SESSION_1_JSON)),
      Ok(raw_response(200, SESSION_2_JSON)),
      Ok(raw_response(503, b"service unavailable")),
      Ok(raw_response(401, REFRESH_EXPIRED_JSON)),
      Ok(raw_response(204, b"")),
      Err(MockErr("timeout")),
      Ok(raw_response(500, b"boom")),
    ]),
  )
  .with_opt_bearer_token(None)
  .with_opt_bearer_token(Some(BearerToken::new("async-static-secret").unwrap()));
  assert_eq!(async_client.endpoints().network(), Network::Mainnet);
  assert_eq!(
    AccessTokenSource::bearer_token(&async_client)
      .unwrap()
      .as_str(),
    "async-static-secret"
  );
  let async_dbg = format!("{async_client:?}");
  assert!(!async_dbg.contains("async-static-secret"));
  assert!(!async_dbg.contains("rpc-secret"));
  let _ = async_client.transport_mut();
  let _ = async_client.session();
  let _ = async_client.session_mut();

  let status_op = GetExchangeStatus;
  let codec = DefaultJsonCodec::default();
  let exec_fut = async_client.execute_with_codec(&status_op, &codec);
  assert_send(&exec_fut);
  let status_resp = block_on(exec_fut).unwrap();
  assert_eq!(status_resp.status(), StatusCode::OK);
  assert!(status_resp.into_body().active());

  let acct2 = block_on(async_client.execute(&GetAccountInfo::new(
    JsonRpcId::new(1),
    ProgramIds::PROD_GLOBAL_CONFIG,
  )))
  .unwrap()
  .into_body();
  assert_eq!(acct2.context().slot(), SlotU64::new(480_290_759));

  let price_hist_op = GetPriceHistory::new("SOL");
  let auth_fut = async_client.execute_authorized(&price_hist_op, &ext_token);
  assert_send(&auth_fut);
  assert!(block_on(auth_fut).unwrap().into_body().prices().is_empty());

  assert!(
    block_on(async_client.refresh_session())
      .unwrap_err()
      .is_auth()
  );
  assert!(
    block_on(async_client.logout_session())
      .unwrap_err()
      .is_auth()
  );

  let login_fut = async_client.login_wallet(sample_wallet_login());
  assert_send(&login_fut);
  assert_eq!(
    block_on(login_fut).unwrap().into_body().access_token(),
    "jwt-secret-1"
  );

  let refresh_fut = async_client.refresh_session();
  assert_send(&refresh_fut);
  assert_eq!(
    block_on(refresh_fut).unwrap().into_body().access_token(),
    "jwt-secret-2"
  );

  // Transient 503 preserves session; terminal 401 refresh_expired invalidates it.
  assert!(matches!(
    block_on(async_client.refresh_session()).unwrap_err(),
    HttpClientError::Decode(ref failed)
      if failed.response().status() == StatusCode::SERVICE_UNAVAILABLE
        && !failed.error().is_terminal_auth_refresh_error()
  ));
  assert!(async_client.session().has_session());
  assert!(matches!(
    block_on(async_client.refresh_session()).unwrap_err(),
    HttpClientError::Decode(ref failed)
      if failed.response().status() == StatusCode::UNAUTHORIZED
        && failed.error().is_terminal_auth_refresh_error()
  ));
  assert!(!async_client.session().has_session());

  async_client.set_session(sample_session(SESSION_1_JSON));
  let logout_fut = async_client.logout_session();
  assert_send(&logout_fut);
  assert_eq!(
    block_on(logout_fut).unwrap().status(),
    StatusCode::NO_CONTENT
  );
  assert!(!async_client.session().has_session());

  assert!(
    block_on(async_client.execute(&GetExchangeStatus))
      .unwrap_err()
      .is_transport()
  );
  assert!(
    block_on(async_client.execute(&GetExchangeStatus))
      .unwrap_err()
      .is_decode()
  );
  assert!(
    block_on(async_client.execute(&GetMarket::new("")))
      .unwrap_err()
      .is_encode()
  );
  assert!(
    block_on(async_client.execute(&ListNotifications::new(ProgramIds::PROD_PHOENIX)))
      .unwrap_err()
      .is_auth()
  );

  let bad_hdr_async = AsyncHttpClient::official(Network::Mainnet, MockHttp::new(vec![]))
    .with_bearer_token(BearerToken::new("bad\u{00e9}").unwrap());
  assert!(
    block_on(bad_hdr_async.execute(&ListNotifications::new(ProgramIds::PROD_PHOENIX)))
      .unwrap_err()
      .is_options()
  );
  let unauth_raw_req = EncodedRequest::new(
    EndpointSurface::PhoenixRest,
    HttpMethod::Get,
    "/v1/prices/SOL/history",
    EncodedBody::Empty,
    true,
    1,
  );
  assert!(
    block_on(
      AsyncHttpClient::official(Network::Mainnet, MockHttp::new(vec![]))
        .send_encoded(&unauth_raw_req)
    )
    .unwrap_err()
    .is_auth()
  );
  assert!(
    block_on(bad_hdr_async.send_encoded(&unauth_raw_req))
      .unwrap_err()
      .is_options()
  );

  let mut cloneable_async = AsyncHttpClient::new(Endpoints::mainnet(), ())
    .with_session(sample_session(SESSION_1_JSON))
    .with_session_tracker(JwtSessionTracker::with_session(
      sample_session(SESSION_2_JSON),
      1_000,
    ));
  let cloned_async = cloneable_async.clone();
  assert_eq!(cloned_async.endpoints(), cloneable_async.endpoints());
  assert_eq!(
    cloned_async.bearer_token().unwrap().as_str(),
    "jwt-secret-2"
  );
  cloneable_async.clear_session();
  assert!(!cloneable_async.session().has_session());

  let inner_async = async_client.into_transport();
  assert_eq!(inner_async.requests.lock().unwrap().len(), 10);

  #[cfg(feature = "ureq")]
  {
    let u = phoenixcurl::UreqHttpClient::beta();
    assert_eq!(u.endpoints().network(), Network::Beta);
    let u_ep_err =
      phoenixcurl::UreqHttpClient::from_options(&bad_opts, &HttpClientOptions::new()).unwrap_err();
    assert!(u_ep_err.is_endpoint_config());
    let u_opt_err = phoenixcurl::UreqHttpClient::from_options(
      &EndpointOptions::official(Network::Mainnet),
      &HttpClientOptions::new().with_timeout(Duration::ZERO),
    )
    .unwrap_err();
    assert!(u_opt_err.is_options());
  }
  #[cfg(feature = "reqwest")]
  {
    let r = phoenixcurl::ReqwestHttpClient::mainnet();
    assert_eq!(r.endpoints().network(), Network::Mainnet);
    let r_ep_err =
      phoenixcurl::ReqwestHttpClient::from_options(&bad_opts, &HttpClientOptions::new())
        .unwrap_err();
    assert!(r_ep_err.is_endpoint_config());
    let r_opt_err = phoenixcurl::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Network::Mainnet),
      &HttpClientOptions::new().with_connect_timeout(Duration::ZERO),
    )
    .unwrap_err();
    assert!(r_opt_err.is_options());
  }
}

#[test]
fn ws_client_options_sync_and_async_complete_frame_and_error_coverage() {
  let no_ping_cfg = WsSessionConfig::new().with_ping_interval_ms(0);
  let opts = WsClientOptions::default()
    .with_endpoints(
      EndpointOptions::official(Network::Beta)
        .with_rest_base_url("https://rest.secret.example")
        .with_ws_url("wss://ws.beta.example/v1/ws?api-key=ws-secret")
        .with_solana_rpc_url("https://rpc.example.com/?api-key=rpc-secret")
        .with_solana_ws_url("wss://rpc-ws.example.com/?api-key=sol-ws-secret"),
    )
    .with_connect_options(WsConnectOptions::new(Network::Beta.ws_url()))
    .with_session_config(no_ping_cfg)
    .with_bearer_token(BearerToken::new("ws-jwt-1").unwrap())
    .with_opt_bearer_token(Some(BearerToken::new("ws-jwt-2").unwrap()));
  assert_eq!(opts.endpoints().network(), Network::Beta);
  assert_eq!(opts.session_config(), no_ping_cfg);
  assert_eq!(opts.bearer_token().unwrap().as_str(), "ws-jwt-2");
  assert_eq!(opts.connect_options().url(), Network::Beta.ws_url());

  // Debug redacts all four URL overrides and the bearer token.
  let opts_dbg = format!("{opts:?}");
  assert!(!opts_dbg.contains("rest.secret.example"));
  assert!(!opts_dbg.contains("ws-secret"));
  assert!(!opts_dbg.contains("rpc-secret"));
  assert!(!opts_dbg.contains("sol-ws-secret"));
  assert!(!opts_dbg.contains("ws-jwt-2"));
  assert_eq!(WsClientOptions::beta().endpoints().network(), Network::Beta);

  let (resolved_ep, resolved_conn, resolved_sess) = opts.resolve().unwrap();
  assert_eq!(resolved_ep.network(), Network::Beta);
  assert_eq!(
    resolved_conn.ws_url(),
    "wss://ws.beta.example/v1/ws?api-key=ws-secret"
  );
  assert_eq!(resolved_sess, no_ping_cfg);
  assert!(
    resolved_conn
      .default_headers()
      .contains_key(AUTHORIZATION_HEADER)
  );

  // Connect validation errors (bad endpoint, bad bearer header, bad timeout, connector failure).
  let bad_ep_opts = WsClientOptions::mainnet()
    .with_endpoints(EndpointOptions::official(Network::Mainnet).with_ws_url("https://bad"));
  let bad_hdr_opts =
    WsClientOptions::mainnet().with_bearer_token(BearerToken::new("bad\u{00e9}").unwrap());
  let bad_timeout_opts = WsClientOptions::mainnet().with_connect_options(
    WsConnectOptions::new(Network::Mainnet.ws_url()).with_connect_timeout(Duration::ZERO),
  );

  assert!(
    SyncWsClient::connect(&MockWsConnector::new(vec![]), &bad_ep_opts)
      .unwrap_err()
      .is_endpoint_config()
  );
  assert!(
    SyncWsClient::connect(&MockWsConnector::new(vec![]), &bad_hdr_opts)
      .unwrap_err()
      .is_options()
  );
  assert!(
    SyncWsClient::connect(&MockWsConnector::new(vec![]), &bad_timeout_opts)
      .unwrap_err()
      .is_options()
  );
  assert!(
    SyncWsClient::connect(&MockWsConnector::failing(), &opts)
      .unwrap_err()
      .is_transport()
  );

  assert!(
    block_on(AsyncWsClient::connect(
      &MockWsConnector::new(vec![]),
      &bad_ep_opts
    ))
    .unwrap_err()
    .is_endpoint_config()
  );
  assert!(
    block_on(AsyncWsClient::connect(
      &MockWsConnector::new(vec![]),
      &bad_hdr_opts
    ))
    .unwrap_err()
    .is_options()
  );
  assert!(
    block_on(AsyncWsClient::connect(&MockWsConnector::failing(), &opts))
      .unwrap_err()
      .is_transport()
  );

  // SyncWsClient complete frame & method coverage.
  let l2_frame = r#"{"channel":"l2Book","symbol":"SOL","timestamp":1790000000,"slot":502,"slotIndex":1,"bids":[[180.2,15.0]],"asks":[[180.4,6.0]]}"#;
  let sub_ack = r#"{"channel":"subscriptionStatus","status":"subscribed","subscription":{"channel":"l2Book","coin":"SOL"},"clientId":"cid-9"}"#;
  let ex_snap = r#"{"channel":"exchange","messageType":"encodedSnapshot","encoding":"base64+zstd","payload":"AAAA","sequenceNumber":"100","slot":500}"#;
  let ex_gap = r#"{"channel":"exchange","messageType":"delta","sequenceNumber":"104","slot":504,"slotIndex":0}"#;
  let srv_err = r#"{"channel":"error","error":"invalid channel","code":400}"#;

  let sync_conn = MockWsConnector::new(vec![
    Ok(None),                                                // timeout (Some, None) -> Ok(None)
    Ok(Some(WsFrame::Pong(vec![1]))),                        // Pong ignored, loops
    Ok(Some(WsFrame::Ping(vec![2, 3]))),                     // Ping -> Pong flushed, loops
    Ok(Some(WsFrame::Binary(l2_frame.as_bytes().to_vec()))), // Binary valid JSON -> Message
    Ok(Some(WsFrame::Text(sub_ack.to_owned()))),             // SubscriptionStatus
    Ok(Some(WsFrame::Text(ex_snap.to_owned()))),             // Exchange snapshot
    Ok(Some(WsFrame::Text(ex_gap.to_owned()))),              // Gap -> ExchangeSequenceGap + Message
    Ok(Some(WsFrame::Text(srv_err.to_owned()))),             // ServerError event
    Ok(Some(WsFrame::Binary(vec![0xff, 0xfe]))),             // Invalid UTF-8 -> Protocol
    Err(MockErr("read boom")),                               // Transport error
    Ok(Some(WsFrame::Close)),                                // Close -> Closed
  ]);

  let mut sync_ws = SyncWsClient::connect(&sync_conn, &opts).unwrap();
  assert_eq!(
    sync_conn.seen_url.lock().unwrap().as_deref(),
    Some("wss://ws.beta.example/v1/ws?api-key=ws-secret")
  );
  assert_eq!(
    sync_conn.seen_auth.lock().unwrap().as_deref(),
    Some("Bearer ws-jwt-2")
  );
  assert_eq!(sync_ws.endpoints().network(), Network::Beta);
  assert_eq!(sync_ws.next_timeout_delay(), None); // ping_interval_ms == 0
  assert!(sync_ws.session().is_connected());
  let _ = sync_ws.session_mut();

  let ex_sub = WsSubscription::Exchange(WsExchangeSubscription::default());
  let l2_sub = WsSubscription::L2Book(WsL2BookSubscription::new(MarketSymbol::from_static("SOL")));

  assert!(sync_ws.subscribe(ex_sub.clone()).unwrap());
  assert!(!sync_ws.subscribe(ex_sub).unwrap()); // duplicate no-op
  assert!(
    sync_ws
      .subscribe_with_codec(l2_sub.clone(), &DefaultJsonCodec::default())
      .unwrap()
  );
  assert!(sync_ws.unsubscribe(&l2_sub).unwrap());
  assert!(
    !sync_ws
      .unsubscribe_with_codec(&l2_sub, &DefaultJsonCodec::default())
      .unwrap()
  );

  // Buffered Connected event returned first.
  assert_eq!(
    sync_ws.next_event(Some(Duration::from_millis(5))).unwrap(),
    Some(WsEvent::Connected)
  );
  // Timeout with (Some, None) -> Ok(None).
  assert_eq!(
    sync_ws.next_event(Some(Duration::from_millis(5))).unwrap(),
    None
  );
  // Pong ignored, Ping replied, Binary l2Book decoded.
  let ev_l2 = sync_ws.next_event(None).unwrap().unwrap();
  assert!(ev_l2.is_message());
  assert!(
    sync_ws
      .transport()
      .sent
      .contains(&WsFrame::Pong(vec![2, 3]))
  );

  assert!(
    sync_ws
      .next_event(None)
      .unwrap()
      .unwrap()
      .is_subscription_status()
  );
  assert_eq!(sync_ws.session().client_id().unwrap().as_str(), "cid-9");

  assert!(sync_ws.next_event(None).unwrap().unwrap().is_message());
  assert_eq!(sync_ws.session().last_exchange_sequence(), Some(100));

  // Gap emits ExchangeSequenceGap THEN buffered Message and auto-resubscribes.
  let sent_before_gap = sync_ws.transport().sent.len();
  assert!(
    sync_ws
      .next_event(None)
      .unwrap()
      .unwrap()
      .is_exchange_sequence_gap()
  );
  assert_eq!(sync_ws.transport().sent.len(), sent_before_gap + 2);
  assert!(sync_ws.next_event(None).unwrap().unwrap().is_message());

  assert!(sync_ws.next_event(None).unwrap().unwrap().is_server_error());

  let proto_err = sync_ws.next_event(None).unwrap_err();
  assert!(proto_err.is_protocol());
  assert!(!proto_err.to_string().is_empty());

  assert!(sync_ws.next_event(None).unwrap_err().is_transport());
  assert!(sync_ws.next_event(None).unwrap_err().is_closed());
  assert_eq!(sync_ws.next_timeout_delay(), None); // disconnected -> None
  assert_eq!(sync_ws.tick_timeout().unwrap(), 0); // disconnected -> no-op

  // Test (Some, Some) and (None, Some) effective_timeout arms + send/close transport failures.
  let timed_conn = MockWsConnector::new(vec![Ok(None), Ok(None)]);
  let mut timed_ws = SyncWsClient::connect(&timed_conn, &WsClientOptions::mainnet()).unwrap();
  assert!(timed_ws.next_timeout_delay().is_some());
  assert_eq!(
    timed_ws.next_event(Some(Duration::from_secs(60))).unwrap(),
    Some(WsEvent::Connected)
  );
  assert_eq!(
    timed_ws.next_event(Some(Duration::from_secs(60))).unwrap(),
    None
  );
  assert_eq!(timed_ws.next_event(None).unwrap(), None);
  assert_eq!(timed_ws.tick_timeout().unwrap(), 0);
  timed_ws.transport_mut().fail_send = true;
  assert!(
    timed_ws
      .subscribe(l2_sub.clone())
      .unwrap_err()
      .is_transport()
  );
  timed_ws.transport_mut().fail_close = true;
  assert!(timed_ws.close().unwrap_err().is_transport());
  let _ = timed_ws.into_transport();

  // AsyncWsClient complete frame, codec, Send, and error coverage.
  let async_conn = MockWsConnector::new(vec![
    Ok(Some(WsFrame::Pong(vec![]))),
    Ok(Some(WsFrame::Ping(vec![7]))),
    Ok(Some(WsFrame::Binary(l2_frame.as_bytes().to_vec()))),
    Ok(Some(WsFrame::Text(srv_err.to_owned()))),
    Ok(Some(WsFrame::Binary(vec![0xff]))),
    Err(MockErr("async read boom")),
    Ok(None), // EOF -> Closed
  ]);
  let mut async_ws = block_on(AsyncWsClient::connect(
    &async_conn,
    &WsClientOptions::mainnet(),
  ))
  .unwrap();
  assert_eq!(async_ws.endpoints().network(), Network::Mainnet);
  assert!(async_ws.next_timeout_delay().is_some());
  assert!(async_ws.session().is_connected());
  let _ = async_ws.session_mut();
  let _ = async_ws.transport_mut();

  assert!(block_on(async_ws.subscribe(l2_sub.clone())).unwrap());
  assert!(block_on(async_ws.unsubscribe(&l2_sub)).unwrap());
  assert_eq!(block_on(async_ws.tick_timeout()).unwrap(), 0);
  async_ws.transport_mut().fail_send = true;
  assert!(
    block_on(async_ws.subscribe(WsSubscription::AllMids))
      .unwrap_err()
      .is_transport()
  );
  async_ws.transport_mut().fail_send = false;

  let next_fut = async_ws.next_event();
  assert_send(&next_fut);
  assert_eq!(block_on(next_fut).unwrap(), WsEvent::Connected);

  let a_l2 = block_on(async_ws.next_event()).unwrap();
  assert!(a_l2.is_message());
  assert!(async_ws.transport().sent.contains(&WsFrame::Pong(vec![7])));

  let a_err = block_on(async_ws.next_event()).unwrap();
  assert!(a_err.is_server_error());

  assert!(block_on(async_ws.next_event()).unwrap_err().is_protocol());
  assert!(block_on(async_ws.next_event()).unwrap_err().is_transport());
  assert!(block_on(async_ws.next_event()).unwrap_err().is_closed());
  assert_eq!(async_ws.next_timeout_delay(), None);
  assert_eq!(block_on(async_ws.tick_timeout()).unwrap(), 0);

  async_ws.transport_mut().fail_close = true;
  assert!(block_on(async_ws.close()).unwrap_err().is_transport());
  async_ws.transport_mut().fail_close = false;
  block_on(async_ws.close()).unwrap();
  assert!(async_ws.into_transport().closed);

  #[cfg(feature = "tungstenite")]
  {
    assert!(
      phoenixcurl::TungsteniteWsClient::connect_default(&bad_ep_opts)
        .unwrap_err()
        .is_endpoint_config()
    );
    assert!(
      phoenixcurl::TungsteniteWsClient::connect_default(&bad_timeout_opts)
        .unwrap_err()
        .is_options()
    );
  }
  #[cfg(feature = "tokio-tungstenite")]
  {
    assert!(
      block_on(phoenixcurl::TokioTungsteniteWsClient::connect_default(
        &bad_ep_opts
      ))
      .unwrap_err()
      .is_endpoint_config()
    );
    assert!(
      block_on(phoenixcurl::TokioTungsteniteWsClient::connect_default(
        &bad_timeout_opts
      ))
      .unwrap_err()
      .is_options()
    );
  }
}

#[test]
fn ws_clients_keepalive_ping_and_heartbeat_timeout_reconnect() {
  let short_hb_opts = WsClientOptions::mainnet().with_session_config(
    WsSessionConfig::new()
      .with_ping_interval_ms(15)
      .with_pong_timeout_ms(40),
  );

  // Sync heartbeat: sends RFC 6455 Ping after ping_interval_ms, then HeartbeatTimeout after
  // pong_timeout_ms.
  let sync_conn = MockWsConnector::new(vec![Ok(None), Ok(None)]);
  let mut sync_ws = SyncWsClient::connect(&sync_conn, &short_hb_opts).unwrap();
  assert_eq!(
    sync_ws.next_event(Some(Duration::from_millis(5))).unwrap(),
    Some(WsEvent::Connected)
  );
  std::thread::sleep(Duration::from_millis(25));
  assert_eq!(
    sync_ws.next_event(Some(Duration::from_millis(5))).unwrap(),
    None
  );
  assert!(sync_ws.transport().sent.contains(&WsFrame::Ping(vec![])));
  assert!(sync_ws.next_timeout_delay().is_some());

  std::thread::sleep(Duration::from_millis(55));
  let hb_err = sync_ws
    .next_event(Some(Duration::from_millis(5)))
    .unwrap_err();
  assert!(matches!(hb_err, WsClientError::HeartbeatTimeout));
  assert!(hb_err.is_heartbeat_timeout());
  assert!(!hb_err.to_string().is_empty());
  assert!(!sync_ws.session().is_connected());

  // Async heartbeat: tick_timeout sends RFC 6455 Ping, then returns HeartbeatTimeout after
  // pong_timeout_ms.
  let async_conn = MockWsConnector::new(vec![]);
  let mut async_ws = block_on(AsyncWsClient::connect(&async_conn, &short_hb_opts)).unwrap();
  assert_eq!(block_on(async_ws.next_event()).unwrap(), WsEvent::Connected);
  std::thread::sleep(Duration::from_millis(25));
  assert_eq!(block_on(async_ws.tick_timeout()).unwrap(), 1);
  assert!(async_ws.transport().sent.contains(&WsFrame::Ping(vec![])));
  assert!(async_ws.next_timeout_delay().is_some());

  std::thread::sleep(Duration::from_millis(55));
  let async_hb_err = block_on(async_ws.tick_timeout()).unwrap_err();
  assert!(async_hb_err.is_heartbeat_timeout());
  assert!(!async_ws.session().is_connected());
}
