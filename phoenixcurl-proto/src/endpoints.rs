//! Configurable and validated Phoenix Eternal REST, WebSocket, and Solana RPC/WS endpoint URLs
//! built on `tidecurl_utils::ValidatedEndpoint`.

use std::string::String;

use phoenixcurl_types::{ProgramIds, Utf8Bytes};
pub use tidecurl_utils::ValidatedEndpoint;
use vitrina::View;

use crate::{
  error::{EndpointConfigError, EndpointUrlField},
  network::{EndpointSurface, Network},
};

fn validate_http_base(
  field: EndpointUrlField,
  raw: &str,
) -> Result<ValidatedEndpoint, EndpointConfigError> {
  ValidatedEndpoint::parse_http_base(raw).map_err(|reason| EndpointConfigError::new(field, reason))
}

fn validate_http(
  field: EndpointUrlField,
  raw: &str,
) -> Result<ValidatedEndpoint, EndpointConfigError> {
  ValidatedEndpoint::parse_http(raw).map_err(|reason| EndpointConfigError::new(field, reason))
}

fn validate_ws(
  field: EndpointUrlField,
  raw: &str,
) -> Result<ValidatedEndpoint, EndpointConfigError> {
  ValidatedEndpoint::parse_ws(raw).map_err(|reason| EndpointConfigError::new(field, reason))
}

/// Optional URL overrides used to construct validated [`Endpoints`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(attrs(inline)))]
pub struct EndpointOptions {
  /// Target Phoenix Eternal deployment network (`Mainnet` or `Beta`).
  #[view(get(const), with(attrs(inline)))]
  network: Network,
  /// Optional override for the Phoenix REST API base URL (`http://` or `https://`).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  rest_base_url: Option<String>,
  /// Optional override for the Phoenix WebSocket URL (`ws://` or `wss://`).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  ws_url: Option<String>,
  /// Optional override for the Solana JSON-RPC HTTP endpoint (`http://` or `https://`, may carry
  /// an RPC provider query key).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  solana_rpc_url: Option<String>,
  /// Optional override for the Solana WebSocket endpoint (`ws://` or `wss://`).
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  solana_ws_url: Option<String>,
}

impl EndpointOptions {
  /// Creates options initialized to the canonical defaults for `network`.
  #[inline]
  pub const fn official(network: Network) -> Self {
    Self {
      network,
      rest_base_url: None,
      ws_url: None,
      solana_rpc_url: None,
      solana_ws_url: None,
    }
  }

  /// Validates all overrides and resolves [`Endpoints`].
  #[inline]
  pub fn resolve(&self) -> Result<Endpoints, EndpointConfigError> {
    Endpoints::from_options(self)
  }
}

/// Validated Phoenix Eternal REST, WebSocket, and Solana RPC/WS endpoints paired with the
/// network's verified [`ProgramIds`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoints {
  network: Network,
  program_ids: ProgramIds,
  rest: ValidatedEndpoint,
  ws: ValidatedEndpoint,
  solana_rpc: ValidatedEndpoint,
  solana_ws: ValidatedEndpoint,
}

impl Endpoints {
  /// Returns canonical mainnet endpoints paired with [`ProgramIds::PROD`].
  #[inline]
  pub fn mainnet() -> Self {
    Self::official(Network::Mainnet)
  }

  /// Returns canonical beta endpoints paired with [`ProgramIds::BETA`].
  #[inline]
  pub fn beta() -> Self {
    Self::official(Network::Beta)
  }

  /// Returns canonical endpoints for `network`.
  #[inline]
  pub fn official(network: Network) -> Self {
    Self {
      network,
      program_ids: network.program_ids(),
      rest: ValidatedEndpoint::parse_http_base(network.rest_base_url())
        .expect("canonical Phoenix REST URL is valid"),
      ws: ValidatedEndpoint::parse_ws(network.ws_url()).expect("canonical Phoenix WS URL is valid"),
      solana_rpc: ValidatedEndpoint::parse_http(network.solana_rpc_url())
        .expect("canonical Solana RPC URL is valid"),
      solana_ws: ValidatedEndpoint::parse_ws(network.solana_ws_url())
        .expect("canonical Solana WS URL is valid"),
    }
  }

  /// Validates and constructs [`Endpoints`] from [`EndpointOptions`].
  pub fn from_options(options: &EndpointOptions) -> Result<Self, EndpointConfigError> {
    let network = options.network();
    let rest = match options.rest_base_url() {
      Some(url) => validate_http_base(EndpointUrlField::RestBase, url)?,
      None => validate_http_base(EndpointUrlField::RestBase, network.rest_base_url())?,
    };
    let ws = match options.ws_url() {
      Some(url) => validate_ws(EndpointUrlField::WsUrl, url)?,
      None => validate_ws(EndpointUrlField::WsUrl, network.ws_url())?,
    };
    let solana_rpc = match options.solana_rpc_url() {
      Some(url) => validate_http(EndpointUrlField::SolanaRpc, url)?,
      None => validate_http(EndpointUrlField::SolanaRpc, network.solana_rpc_url())?,
    };
    let solana_ws = match options.solana_ws_url() {
      Some(url) => validate_ws(EndpointUrlField::SolanaWs, url)?,
      None => validate_ws(EndpointUrlField::SolanaWs, network.solana_ws_url())?,
    };
    Ok(Self {
      network,
      program_ids: network.program_ids(),
      rest,
      ws,
      solana_rpc,
      solana_ws,
    })
  }

  /// Returns the target Phoenix Eternal deployment [`Network`].
  #[inline]
  pub const fn network(&self) -> Network {
    self.network
  }

  /// Returns the verified Solana [`ProgramIds`] for `network`.
  #[inline]
  pub const fn program_ids(&self) -> ProgramIds {
    self.program_ids
  }

  /// Returns the validated Phoenix Eternal REST [`ValidatedEndpoint`].
  #[inline]
  pub const fn rest_endpoint(&self) -> &ValidatedEndpoint {
    &self.rest
  }

  /// Returns the validated Phoenix Eternal WebSocket [`ValidatedEndpoint`].
  #[inline]
  pub const fn ws_endpoint(&self) -> &ValidatedEndpoint {
    &self.ws
  }

  /// Returns the validated Solana JSON-RPC [`ValidatedEndpoint`].
  #[inline]
  pub const fn solana_rpc_endpoint(&self) -> &ValidatedEndpoint {
    &self.solana_rpc
  }

  /// Returns the validated Solana WebSocket [`ValidatedEndpoint`].
  #[inline]
  pub const fn solana_ws_endpoint(&self) -> &ValidatedEndpoint {
    &self.solana_ws
  }

  /// Returns the normalized Phoenix Eternal REST base URL (without trailing slash).
  #[inline]
  pub fn rest_base_url(&self) -> &str {
    self.rest.as_str()
  }

  /// Returns the validated Phoenix Eternal WebSocket URL.
  #[inline]
  pub fn ws_url(&self) -> &str {
    self.ws.as_str()
  }

  /// Returns the validated Solana JSON-RPC HTTP endpoint URL.
  #[inline]
  pub fn solana_rpc_url(&self) -> &str {
    self.solana_rpc.as_str()
  }

  /// Returns the validated Solana WebSocket endpoint URL.
  #[inline]
  pub fn solana_ws_url(&self) -> &str {
    self.solana_ws.as_str()
  }

  /// Joins `rest_base_url` with a Phoenix REST `path_and_query`.
  #[inline]
  pub fn resolve_rest_url(&self, path_and_query: &str) -> Utf8Bytes {
    self.rest.join_path_and_query(path_and_query)
  }

  /// Resolves the target URL for an HTTP `surface` and `path_and_query`.
  ///
  /// For [`EndpointSurface::SolanaRpc`], returns `solana_rpc_url` verbatim so RPC providers that
  /// embed API keys in the path or query string are preserved untouched.
  #[inline]
  pub fn resolve_url(&self, surface: EndpointSurface, path_and_query: &str) -> Utf8Bytes {
    match surface {
      EndpointSurface::PhoenixRest => self.resolve_rest_url(path_and_query),
      EndpointSurface::SolanaRpc => self.solana_rpc.clone().into_utf8_bytes(),
    }
  }
}

impl Default for Endpoints {
  #[inline]
  fn default() -> Self {
    Self::mainnet()
  }
}
