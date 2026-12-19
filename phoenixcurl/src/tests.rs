use super::VERSION;

#[test]
fn version_is_non_empty() {
  assert!(!VERSION.is_empty());
}

#[cfg(all(feature = "std", feature = "transport"))]
mod http_core_tests {
  use core::{
    fmt,
    future::Future,
    pin::Pin,
    task::{Context, Poll, Waker},
    time::Duration,
  };
  use std::{collections::VecDeque, sync::Mutex};

  #[cfg(any(feature = "ureq", feature = "reqwest"))]
  use phoenixcurl_proto::Endpoints;
  use phoenixcurl_proto::{
    AUTHORIZATION_HEADER, AuthError, BearerToken, EncodedBody, EncodedRequest, EndpointOptions,
    EndpointSurface, HttpMethod, Network, RateLimitBudget, RateLimitConfig,
  };
  use tidecurl_transport::{
    AsyncHttpTransport, BoxHttpFuture, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
    http_types::{HeaderMap, HeaderName, HeaderValue, StatusCode, Version, header::CONTENT_TYPE},
  };

  use crate::http::{
    AsyncHttpClient, HttpClientError, SyncHttpClient, apply_response_headers, build_raw_request,
    parse_response_headers,
  };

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

    fn take_requests(&self) -> Vec<RawHttpRequest> {
      core::mem::take(&mut *self.requests.lock().unwrap())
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
        .unwrap_or(Err(MockErr("no mock HTTP response queued")))
    }
  }

  impl AsyncHttpTransport for MockHttp {
    type Error = MockErr;

    fn send<'a>(
      &'a self,
      request: RawHttpRequest,
    ) -> BoxHttpFuture<'a, Result<RawHttpResponse, Self::Error>> {
      let result = SyncHttpTransport::send(self, request);
      Box::pin(async move { result })
    }
  }

  fn raw_response_with_headers(status: u16, headers: HeaderMap, body: &[u8]) -> RawHttpResponse {
    RawHttpResponse::new(
      StatusCode::from_u16(status).unwrap(),
      Version::HTTP_11,
      headers,
      body.to_vec(),
    )
  }

  #[test]
  fn build_raw_request_routes_surfaces_redacts_auth_and_reconciles_headers() {
    let ep = EndpointOptions::official(Network::Mainnet)
      .with_solana_rpc_url("https://rpc.example.com/?api-key=rpc-secret-key")
      .resolve()
      .unwrap();

    // Bodyless Phoenix REST GET omits Content-Type and Authorization.
    let get_req = EncodedRequest::new(
      EndpointSurface::PhoenixRest,
      HttpMethod::Get,
      "/v1/view/exchange/status",
      EncodedBody::Empty,
      false,
      1,
    );
    let raw_get = build_raw_request(&ep, &get_req).unwrap();
    assert_eq!(raw_get.method(), HttpMethod::Get);
    assert_eq!(
      raw_get.url(),
      "https://perp-api.phoenix.trade/v1/view/exchange/status"
    );
    assert!(raw_get.body().is_none());
    assert!(!raw_get.headers().contains_key(CONTENT_TYPE));
    assert!(!raw_get.headers().contains_key(AUTHORIZATION_HEADER));

    // Solana JSON-RPC POST preserves the full RPC provider URL (including query API key).
    let rpc_req = EncodedRequest::new(
      EndpointSurface::SolanaRpc,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(br#"{"jsonrpc":"2.0","id":1,"method":"getLatestBlockhash"}"#.to_vec()),
      false,
      1,
    );
    let raw_rpc = build_raw_request(&ep, &rpc_req).unwrap();
    assert_eq!(raw_rpc.method(), HttpMethod::Post);
    assert_eq!(
      raw_rpc.url(),
      "https://rpc.example.com/?api-key=rpc-secret-key"
    );
    assert_eq!(
      raw_rpc.headers().get(CONTENT_TYPE).unwrap(),
      "application/json"
    );
    assert!(!raw_rpc.headers().contains_key(AUTHORIZATION_HEADER));

    // Authorized Phoenix REST request marks Authorization sensitive and redacts it in Debug.
    let auth_req = EncodedRequest::new(
      EndpointSurface::PhoenixRest,
      HttpMethod::Post,
      "/v1/ix/swap",
      EncodedBody::Json(b"{}".to_vec()),
      true,
      1,
    )
    .with_bearer_token(BearerToken::new("phoenix-jwt-secret").unwrap());
    let raw_auth = build_raw_request(&ep, &auth_req).unwrap();
    let auth_hdr = raw_auth.headers().get(AUTHORIZATION_HEADER).unwrap();
    assert_eq!(auth_hdr.to_str().unwrap(), "Bearer phoenix-jwt-secret");
    assert!(auth_hdr.is_sensitive());
    assert!(!format!("{raw_auth:?}").contains("phoenix-jwt-secret"));

    // Non-ASCII bearer token fails HTTP header value validation.
    let bad_auth_req = EncodedRequest::new(
      EndpointSurface::PhoenixRest,
      HttpMethod::Get,
      "/v1/prices/SOL/history",
      EncodedBody::Empty,
      true,
      1,
    )
    .with_bearer_token(BearerToken::new("tok\u{00e9}").unwrap());
    assert!(build_raw_request(&ep, &bad_auth_req).is_err());

    // Operational response headers (`x-phoenix-ctr-hash` and `retry-after`) + RateLimitBudget.
    let mut headers = HeaderMap::new();
    headers.insert(
      HeaderName::from_static("x-phoenix-ctr-hash"),
      HeaderValue::from_static("ctr-9f8e7d"),
    );
    headers.insert(
      HeaderName::from_static("retry-after"),
      HeaderValue::from_static("12"),
    );
    let resp = raw_response_with_headers(429, headers, b"{}");
    let parsed = parse_response_headers(&resp);
    assert_eq!(parsed.ctr_hash(), Some("ctr-9f8e7d"));
    assert_eq!(parsed.retry_after(), Some(Duration::from_secs(12)));

    let mut budget = RateLimitBudget::new(RateLimitConfig::new(5, 60_000));
    let applied = apply_response_headers(&mut budget, 1_000, &resp);
    assert_eq!(applied.ctr_hash(), Some("ctr-9f8e7d"));
    assert_eq!(budget.remaining(1_000), 0);
    assert_eq!(budget.retry_after(1_000, 1), Some(Duration::from_secs(12)));

    // Sync & async `send_encoded` work without `serde`, never leak Phoenix JWT to Solana RPC,
    // and redact both endpoints and tokens in `Debug`.
    let unauth_req = EncodedRequest::new(
      EndpointSurface::PhoenixRest,
      HttpMethod::Get,
      "/v1/prices/SOL/history",
      EncodedBody::Empty,
      true,
      1,
    );
    let sync_client = SyncHttpClient::new(
      ep.clone(),
      MockHttp::new(vec![
        Ok(raw_response_with_headers(200, HeaderMap::new(), b"{}")),
        Ok(raw_response_with_headers(200, HeaderMap::new(), b"{}")),
        Ok(raw_response_with_headers(200, HeaderMap::new(), b"{}")),
      ]),
    )
    .with_bearer_token(BearerToken::new("sync-jwt-secret").unwrap());
    let sync_dbg = format!("{sync_client:?}");
    assert!(!sync_dbg.contains("sync-jwt-secret"));
    assert!(!sync_dbg.contains("rpc-secret-key"));
    assert_eq!(
      sync_client.send_encoded(&get_req).unwrap().status_code(),
      200
    );
    assert_eq!(
      sync_client.send_encoded(&rpc_req).unwrap().status_code(),
      200
    );
    assert_eq!(
      sync_client.send_encoded(&unauth_req).unwrap().status_code(),
      200
    );
    let sent = sync_client.transport().take_requests();
    assert_eq!(sent.len(), 3);
    assert!(!sent[0].headers().contains_key(AUTHORIZATION_HEADER));
    assert!(!sent[1].headers().contains_key(AUTHORIZATION_HEADER));
    assert_eq!(
      sent[2]
        .headers()
        .get(AUTHORIZATION_HEADER)
        .unwrap()
        .to_str()
        .unwrap(),
      "Bearer sync-jwt-secret"
    );

    let unauth_sync = SyncHttpClient::official(Network::Mainnet, MockHttp::new(vec![]));
    let err = unauth_sync.send_encoded(&unauth_req).unwrap_err();
    assert!(matches!(
      err,
      HttpClientError::Auth(AuthError::NoActiveSession)
    ));

    let async_client = AsyncHttpClient::from_endpoint_options(
      &EndpointOptions::official(Network::Beta)
        .with_solana_rpc_url("https://beta-rpc.example.com/?api-key=async-rpc-secret"),
      MockHttp::new(vec![Ok(raw_response_with_headers(
        200,
        HeaderMap::new(),
        b"{}",
      ))]),
    )
    .unwrap()
    .with_bearer_token(BearerToken::new("async-jwt-secret").unwrap());
    let async_dbg = format!("{async_client:?}");
    assert!(!async_dbg.contains("async-jwt-secret"));
    assert!(!async_dbg.contains("async-rpc-secret"));
    assert_eq!(
      block_on(async_client.send_encoded(&unauth_req))
        .unwrap()
        .status_code(),
      200
    );
    let async_sent = async_client.transport().take_requests();
    assert_eq!(async_sent.len(), 1);
    assert!(
      async_sent[0]
        .headers()
        .get(AUTHORIZATION_HEADER)
        .unwrap()
        .is_sensitive()
    );
  }

  #[cfg(feature = "ureq")]
  #[test]
  fn ureq_http_client_constructs_from_options() {
    let mn = crate::UreqHttpClient::mainnet();
    assert_eq!(mn.endpoints(), &Endpoints::mainnet());
    let beta = crate::UreqHttpClient::beta();
    assert_eq!(beta.endpoints(), &Endpoints::beta());
    let custom = crate::UreqHttpClient::from_options(
      &EndpointOptions::official(Network::Beta),
      &tidecurl_transport::HttpClientOptions::new().with_timeout(Duration::from_secs(5)),
    )
    .unwrap();
    assert_eq!(custom.endpoints().network(), Network::Beta);
  }

  #[cfg(feature = "reqwest")]
  #[test]
  fn reqwest_http_client_constructs_from_options() {
    let beta = crate::ReqwestHttpClient::beta();
    assert_eq!(beta.endpoints(), &Endpoints::beta());
    let mn = crate::ReqwestHttpClient::mainnet();
    assert_eq!(mn.endpoints(), &Endpoints::mainnet());
    let custom = crate::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Network::Mainnet),
      &tidecurl_transport::HttpClientOptions::new().with_timeout(Duration::from_secs(5)),
    )
    .unwrap();
    assert_eq!(custom.endpoints().network(), Network::Mainnet);
  }
}

#[cfg(all(feature = "std", feature = "transport", feature = "serde"))]
mod transport_tests {
  use core::{
    fmt,
    future::Future,
    pin::Pin,
    task::{Context, Poll, Waker},
    time::Duration,
  };
  use std::{collections::VecDeque, sync::Mutex};

  use phoenixcurl_proto::{
    AUTHORIZATION_HEADER, BearerToken, EndpointOptions, Endpoints, HttpMethod, Network,
    http::{GetAccountInfo, GetExchangeStatus, GetPriceHistory},
    ws::WsEvent,
  };
  use phoenixcurl_types::{
    Commitment, MarketSymbol, ProgramIds, SlotU64,
    rpc::JsonRpcId,
    ws::{WsExchangeSubscription, WsL2BookSubscription, WsSubscription},
  };
  use tidecurl_transport::{
    AsyncHttpTransport, AsyncWsConnector, AsyncWsTransport, BoxHttpFuture, BoxWsFuture,
    RawHttpRequest, RawHttpResponse, ResolvedWsConnectOptions, SyncHttpTransport, SyncWsConnector,
    SyncWsTransport, WsFrame,
    http_types::{HeaderMap, StatusCode, Version},
  };

  use crate::{
    http::{AsyncHttpClient, SyncHttpClient},
    ws::{AsyncWsClient, SyncWsClient, WsClientError, WsClientOptions},
  };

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

    fn take_requests(&self) -> Vec<RawHttpRequest> {
      core::mem::take(&mut *self.requests.lock().unwrap())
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
        .unwrap_or(Err(MockErr("no mock HTTP response queued")))
    }
  }

  impl AsyncHttpTransport for MockHttp {
    type Error = MockErr;

    fn send<'a>(
      &'a self,
      request: RawHttpRequest,
    ) -> BoxHttpFuture<'a, Result<RawHttpResponse, Self::Error>> {
      let result = SyncHttpTransport::send(self, request);
      Box::pin(async move { result })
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

  #[test]
  fn sync_and_async_http_clients_execute_phoenix_rest_and_solana_rpc() {
    let status_body =
      br#"{"active":true,"runningState":"active","gated":true,"withdrawalsAvailable":true}"#;
    let rpc_body = br#"{"jsonrpc":"2.0","id":1,"result":{"context":{"slot":480290759},"value":{"lamports":1000,"owner":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","data":["SGVsbG8=","base64"],"executable":false,"rentEpoch":0,"space":5}}}"#;

    let mock = MockHttp::new(vec![
      Ok(raw_response(200, status_body)),
      Ok(raw_response(200, rpc_body)),
      Err(MockErr("connection refused")),
    ]);
    let client = SyncHttpClient::official(Network::Mainnet, mock);
    let status = client.execute(&GetExchangeStatus).unwrap();
    assert!(status.active());

    let account = client
      .execute(
        &GetAccountInfo::new(JsonRpcId::new(1), ProgramIds::PROD_GLOBAL_CONFIG)
          .with_commitment(Commitment::Confirmed),
      )
      .unwrap();
    assert_eq!(account.context().slot(), SlotU64::new(480_290_759));
    assert_eq!(account.value().as_ref().unwrap().data().data(), "SGVsbG8=");

    let err = client.execute(&GetExchangeStatus).unwrap_err();
    assert!(err.is_transport());

    let reqs = client.transport().take_requests();
    assert_eq!(reqs.len(), 3);
    assert_eq!(reqs[0].method(), HttpMethod::Get);
    assert_eq!(
      reqs[0].url(),
      "https://perp-api.phoenix.trade/v1/view/exchange/status"
    );
    assert_eq!(reqs[1].method(), HttpMethod::Post);
    assert_eq!(reqs[1].url(), "https://api.mainnet-beta.solana.com");

    let custom_ep = EndpointOptions::official(Network::Beta)
      .with_rest_base_url("https://beta.phoenix.example")
      .with_solana_rpc_url("https://rpc.example.com/?api-key=secret-key");
    let async_client = AsyncHttpClient::from_endpoint_options(
      &custom_ep,
      MockHttp::new(vec![Ok(raw_response(200, b"[]"))]),
    )
    .unwrap()
    .with_bearer_token(BearerToken::new("jwt-live-secret").unwrap());
    let history = block_on(async_client.execute(&GetPriceHistory::new("SOL"))).unwrap();
    assert!(history.is_empty());

    let reqs = async_client.transport().take_requests();
    assert_eq!(
      reqs[0].url(),
      "https://beta.phoenix.example/v1/prices/SOL/history"
    );
    let auth_hdr = reqs[0].headers().get(AUTHORIZATION_HEADER).unwrap();
    assert_eq!(auth_hdr.to_str().unwrap(), "Bearer jwt-live-secret");
    assert!(auth_hdr.is_sensitive());
  }

  #[derive(Debug)]
  struct MockWs {
    sent: Vec<WsFrame>,
    inbound: VecDeque<Option<WsFrame>>,
    closed: bool,
  }

  impl MockWs {
    fn new(inbound: Vec<Option<WsFrame>>) -> Self {
      Self {
        sent: Vec::new(),
        inbound: inbound.into(),
        closed: false,
      }
    }
  }

  impl SyncWsTransport for MockWs {
    type Error = MockErr;

    fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
      self.sent.push(frame);
      Ok(())
    }

    fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
      Ok(self.inbound.pop_front().unwrap_or(Some(WsFrame::Close)))
    }

    fn close(&mut self) -> Result<(), Self::Error> {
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
      let frame = self.inbound.pop_front().flatten();
      Box::pin(async move { Ok(frame) })
    }

    fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>> {
      let res = SyncWsTransport::close(self);
      Box::pin(async move { res })
    }
  }

  struct MockWsConnector {
    seen_url: Mutex<Option<String>>,
    seen_auth: Mutex<Option<String>>,
    inbound: Mutex<Vec<Option<WsFrame>>>,
  }

  impl MockWsConnector {
    fn new(inbound: Vec<Option<WsFrame>>) -> Self {
      Self {
        seen_url: Mutex::new(None),
        seen_auth: Mutex::new(None),
        inbound: Mutex::new(inbound),
      }
    }
  }

  impl SyncWsConnector for MockWsConnector {
    type Transport = MockWs;

    fn connect(
      &self,
      options: &ResolvedWsConnectOptions,
    ) -> Result<Self::Transport, <Self::Transport as SyncWsTransport>::Error> {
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
    ) -> BoxWsFuture<'a, Result<Self::Transport, <Self::Transport as AsyncWsTransport>::Error>>
    {
      let res = SyncWsConnector::connect(self, options);
      Box::pin(async move { res })
    }
  }

  #[test]
  fn sync_and_async_ws_clients_connect_subscribe_handle_gaps_and_close() {
    let options = WsClientOptions::mainnet()
      .with_endpoints(
        EndpointOptions::official(Network::Mainnet)
          .with_ws_url("wss://ws.phoenix.example/v1/ws?api-key=ws-url-secret"),
      )
      .with_bearer_token(BearerToken::new("ws-jwt-secret").unwrap());
    let dbg = format!("{options:?}");
    assert!(!dbg.contains("ws-url-secret"));
    assert!(!dbg.contains("ws-jwt-secret"));

    let ex_sub = WsSubscription::Exchange(WsExchangeSubscription::default());
    let l2_sub =
      WsSubscription::L2Book(WsL2BookSubscription::new(MarketSymbol::from_static("SOL")));

    let connector = MockWsConnector::new(vec![
      Some(WsFrame::Ping(vec![1, 2, 3])),
      Some(WsFrame::Text(
        r#"{"channel":"subscriptionStatus","status":"subscribed","subscription":{"channel":"l2Book","coin":"SOL"},"clientId":"cid-1"}"#
          .to_owned(),
      )),
      Some(WsFrame::Text(
        r#"{"channel":"exchange","messageType":"encodedSnapshot","encoding":"base64+zstd","payload":"AAAA","sequenceNumber":"100","slot":500}"#
          .to_owned(),
      )),
      Some(WsFrame::Text(
        r#"{"channel":"exchange","messageType":"delta","sequenceNumber":"105","slot":505,"slotIndex":0}"#
          .to_owned(),
      )),
      Some(WsFrame::Close),
    ]);

    let mut client = SyncWsClient::connect(&connector, &options).unwrap();
    assert_eq!(
      connector.seen_url.lock().unwrap().as_deref(),
      Some("wss://ws.phoenix.example/v1/ws?api-key=ws-url-secret")
    );
    assert_eq!(
      connector.seen_auth.lock().unwrap().as_deref(),
      Some("Bearer ws-jwt-secret")
    );
    assert_eq!(client.endpoints().network(), Network::Mainnet);
    assert!(client.subscribe(ex_sub).unwrap());
    assert!(client.subscribe(l2_sub).unwrap());

    assert_eq!(
      client.next_event(Some(Duration::from_millis(50))).unwrap(),
      Some(WsEvent::Connected)
    );
    let ev1 = client
      .next_event(Some(Duration::from_millis(50)))
      .unwrap()
      .unwrap();
    assert!(ev1.is_subscription_status());
    assert_eq!(client.session().client_id().unwrap().as_str(), "cid-1");
    assert!(
      client
        .transport()
        .sent
        .contains(&WsFrame::Pong(vec![1, 2, 3]))
    );

    let snap_ev = client
      .next_event(Some(Duration::from_millis(50)))
      .unwrap()
      .unwrap();
    assert!(snap_ev.is_message());
    assert_eq!(client.session().last_exchange_sequence(), Some(100));

    // Gap emits ExchangeSequenceGap, then Message, and immediately flushes unsub + resub frames.
    let sent_before_gap = client.transport().sent.len();
    let gap_ev = client
      .next_event(Some(Duration::from_millis(50)))
      .unwrap()
      .unwrap();
    assert!(matches!(
      gap_ev,
      WsEvent::ExchangeSequenceGap(gap) if gap.expected() == 101 && gap.received() == 105
    ));
    assert_eq!(client.transport().sent.len(), sent_before_gap + 2);
    let delta_ev = client
      .next_event(Some(Duration::from_millis(50)))
      .unwrap()
      .unwrap();
    assert!(delta_ev.is_message());

    let err = client.next_event(None).unwrap_err();
    assert!(matches!(err, WsClientError::Closed));
    client.close().unwrap();
    assert!(client.transport().closed);

    // Async mirror.
    let async_conn = MockWsConnector::new(vec![
      Some(WsFrame::Text(
        r#"{"channel":"error","error":"bad channel","code":400}"#.to_owned(),
      )),
      Some(WsFrame::Close),
    ]);
    let mut async_client = block_on(AsyncWsClient::connect(
      &async_conn,
      &WsClientOptions::beta(),
    ))
    .unwrap();
    assert_eq!(async_client.endpoints(), &Endpoints::beta());
    assert_eq!(
      block_on(async_client.next_event()).unwrap(),
      WsEvent::Connected
    );
    assert!(
      block_on(async_client.next_event())
        .unwrap()
        .is_server_error()
    );
    assert!(block_on(async_client.next_event()).unwrap_err().is_closed());
    block_on(async_client.close()).unwrap();
    assert!(async_client.transport().closed);
  }
}
