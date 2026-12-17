//! Configurable and validated Phoenix Eternal REST, WebSocket, and Solana RPC/WS endpoint URLs.

use std::string::String;

use phoenixcurl_types::{ProgramIds, Utf8Bytes};
use vitrina::View;

use crate::{
  error::{EndpointConfigError, EndpointUrlField, InvalidEndpointUrlReason},
  network::{EndpointSurface, Network},
  utf8_from_string,
};

fn validate_url(
  field: EndpointUrlField,
  raw: &str,
  schemes: (&str, &str),
  allow_query: bool,
  strip_trailing_slash: bool,
) -> Result<Utf8Bytes, EndpointConfigError> {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::Empty,
    ));
  }
  if trimmed
    .bytes()
    .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
  {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::InvalidCharacters,
    ));
  }
  if trimmed.contains('#') || (!allow_query && trimmed.contains('?')) {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::UnexpectedQueryOrFragment,
    ));
  }
  let rest = trimmed
    .strip_prefix(schemes.0)
    .or_else(|| trimmed.strip_prefix(schemes.1))
    .ok_or_else(|| EndpointConfigError::new(field, InvalidEndpointUrlReason::InvalidScheme))?;
  let host = rest.split(['/', '?']).next().unwrap_or("");
  if host.is_empty() || host.starts_with(':') {
    return Err(EndpointConfigError::new(
      field,
      InvalidEndpointUrlReason::MissingHost,
    ));
  }
  let normalized = if strip_trailing_slash {
    trimmed.trim_end_matches('/')
  } else {
    trimmed
  };
  Ok(Utf8Bytes::copy_from_str(normalized))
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
pub struct Endpoints {
  /// Target Phoenix Eternal deployment network.
  #[view(get(const))]
  network: Network,
  /// Verified Solana program IDs for `network`.
  #[view(get(by = copy))]
  program_ids: ProgramIds,
  /// Normalized Phoenix Eternal REST base URL (without trailing slash).
  rest_base_url: Utf8Bytes,
  /// Normalized Phoenix Eternal WebSocket URL.
  ws_url: Utf8Bytes,
  /// Validated Solana JSON-RPC HTTP endpoint URL.
  solana_rpc_url: Utf8Bytes,
  /// Validated Solana WebSocket endpoint URL.
  solana_ws_url: Utf8Bytes,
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
      rest_base_url: Utf8Bytes::from_static(network.rest_base_url()),
      ws_url: Utf8Bytes::from_static(network.ws_url()),
      solana_rpc_url: Utf8Bytes::from_static(network.solana_rpc_url()),
      solana_ws_url: Utf8Bytes::from_static(network.solana_ws_url()),
    }
  }

  /// Validates and constructs [`Endpoints`] from [`EndpointOptions`].
  pub fn from_options(options: &EndpointOptions) -> Result<Self, EndpointConfigError> {
    let network = options.network();
    let rest_base_url = match options.rest_base_url() {
      Some(url) => validate_url(
        EndpointUrlField::RestBase,
        url,
        ("https://", "http://"),
        false,
        true,
      )?,
      None => Utf8Bytes::from_static(network.rest_base_url()),
    };
    let ws_url = match options.ws_url() {
      Some(url) => validate_url(
        EndpointUrlField::WsUrl,
        url,
        ("wss://", "ws://"),
        true,
        false,
      )?,
      None => Utf8Bytes::from_static(network.ws_url()),
    };
    let solana_rpc_url = match options.solana_rpc_url() {
      Some(url) => validate_url(
        EndpointUrlField::SolanaRpc,
        url,
        ("https://", "http://"),
        true,
        false,
      )?,
      None => Utf8Bytes::from_static(network.solana_rpc_url()),
    };
    let solana_ws_url = match options.solana_ws_url() {
      Some(url) => validate_url(
        EndpointUrlField::SolanaWs,
        url,
        ("wss://", "ws://"),
        true,
        false,
      )?,
      None => Utf8Bytes::from_static(network.solana_ws_url()),
    };
    Ok(Self {
      network,
      program_ids: network.program_ids(),
      rest_base_url,
      ws_url,
      solana_rpc_url,
      solana_ws_url,
    })
  }

  /// Joins `rest_base_url` with a Phoenix REST `path_and_query`.
  pub fn resolve_rest_url(&self, path_and_query: &str) -> Utf8Bytes {
    let base = self.rest_base_url.as_str();
    let mut out = String::with_capacity(base.len() + path_and_query.len() + 1);
    out.push_str(base);
    if !path_and_query.starts_with('/') && !path_and_query.is_empty() {
      out.push('/');
    }
    out.push_str(path_and_query);
    utf8_from_string(out)
  }

  /// Resolves the target URL for an HTTP `surface` and `path_and_query`.
  ///
  /// For [`EndpointSurface::SolanaRpc`], returns `solana_rpc_url` verbatim so RPC providers that
  /// embed API keys in the path or query string are preserved untouched.
  pub fn resolve_url(&self, surface: EndpointSurface, path_and_query: &str) -> Utf8Bytes {
    match surface {
      EndpointSurface::PhoenixRest => self.resolve_rest_url(path_and_query),
      EndpointSurface::SolanaRpc => self.solana_rpc_url.clone(),
    }
  }
}

impl Default for Endpoints {
  #[inline]
  fn default() -> Self {
    Self::mainnet()
  }
}
