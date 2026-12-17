//! Phoenix Eternal networks, canonical URLs, Solana program suites, headers, and protocol
//! constants.

use phoenixcurl_types::{PROD_REST_URL, PROD_WS_URL, ProgramIds};
use vitrina::View;

/// Canonical Phoenix Eternal mainnet REST API base URL (no trailing slash).
pub const MAINNET_REST_URL: &str = PROD_REST_URL;

/// Canonical Phoenix Eternal mainnet WebSocket endpoint URL.
pub const MAINNET_WS_URL: &str = PROD_WS_URL;

/// Canonical Solana mainnet-beta JSON-RPC endpoint URL.
pub const SOLANA_MAINNET_RPC_URL: &str = "https://api.mainnet-beta.solana.com";

/// Canonical Solana mainnet-beta WebSocket endpoint URL.
pub const SOLANA_MAINNET_WS_URL: &str = "wss://api.mainnet-beta.solana.com";

/// Canonical Solana devnet JSON-RPC endpoint URL (used alongside Phoenix beta).
pub const SOLANA_DEVNET_RPC_URL: &str = "https://api.devnet.solana.com";

/// Canonical Solana devnet WebSocket endpoint URL.
pub const SOLANA_DEVNET_WS_URL: &str = "wss://api.devnet.solana.com";

/// HTTP `authorization` header carrying `Bearer <access_token>` on authenticated routes.
pub const AUTHORIZATION_HEADER: &str = "authorization";

/// Phoenix Eternal response header carrying the container/deployment hash.
pub const X_PHOENIX_CTR_HASH_HEADER: &str = "x-phoenix-ctr-hash";

/// HTTP response header reporting whole-second backoff duration on HTTP `429` or `503`.
pub const RETRY_AFTER_HEADER: &str = "retry-after";

/// Standard HTTP `content-type` header name.
pub const CONTENT_TYPE_HEADER: &str = "content-type";

/// JSON media type used for Phoenix Eternal REST and Solana JSON-RPC requests.
pub const CONTENT_TYPE_JSON: &str = "application/json";

/// Grace period in seconds during which a previously issued JWT access token remains valid after
/// refresh token rotation (`30` seconds).
pub const JWT_REFRESH_GRACE_WINDOW_SECS: u64 = 30;

/// Typical JWT access token TTL in seconds (`900` seconds = 15 minutes).
pub const DEFAULT_ACCESS_TOKEN_TTL_SECS: u64 = 900;

/// Typical single-use JWT refresh token TTL in seconds (`604_800` seconds = 7 days).
pub const DEFAULT_REFRESH_TOKEN_TTL_SECS: u64 = 604_800;

/// Live-verified 8-byte Anchor account discriminant for `GlobalConfiguration`
/// (`SHA-256("account:global_configuration")[..8]`, verified on Solana mainnet account
/// `2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ`).
pub const GLOBAL_CONFIGURATION_DISCRIMINANT: [u8; 8] =
  [0x25, 0x92, 0xd4, 0xd2, 0x2f, 0x88, 0x6f, 0x14];

/// Target Phoenix Eternal deployment network.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the canonical network name (`\"mainnet\"` or `\"beta\"`)."),
  display,
  is(attrs(inline)),
)]
pub enum Network {
  /// Production Solana mainnet (`EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih`).
  #[default]
  #[view(str = "mainnet")]
  Mainnet,
  /// Beta/dev deployment (`phDEVv4w6BcfkLrLNeXr8HhhgQxnxziVGXpGPcaadMf`).
  #[view(str = "beta")]
  Beta,
}

impl Network {
  /// Returns the verified Solana [`ProgramIds`] suite for this network.
  #[inline]
  pub const fn program_ids(self) -> ProgramIds {
    match self {
      Self::Mainnet => ProgramIds::PROD,
      Self::Beta => ProgramIds::BETA,
    }
  }

  /// Returns the default Phoenix REST base URL for this network.
  ///
  /// Beta deployments may override this via `EndpointOptions::with_rest_base_url`.
  #[inline]
  pub const fn rest_base_url(self) -> &'static str {
    let _ = self;
    MAINNET_REST_URL
  }

  /// Returns the default Phoenix WebSocket URL for this network.
  ///
  /// Beta deployments may override this via `EndpointOptions::with_ws_url`.
  #[inline]
  pub const fn ws_url(self) -> &'static str {
    let _ = self;
    MAINNET_WS_URL
  }

  /// Returns the default Solana JSON-RPC HTTP URL for this network.
  #[inline]
  pub const fn solana_rpc_url(self) -> &'static str {
    match self {
      Self::Mainnet => SOLANA_MAINNET_RPC_URL,
      Self::Beta => SOLANA_DEVNET_RPC_URL,
    }
  }

  /// Returns the default Solana WebSocket URL for this network.
  #[inline]
  pub const fn solana_ws_url(self) -> &'static str {
    match self {
      Self::Mainnet => SOLANA_MAINNET_WS_URL,
      Self::Beta => SOLANA_DEVNET_WS_URL,
    }
  }
}

/// HTTP methods used by Phoenix Eternal REST and Solana JSON-RPC operations.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the uppercase HTTP verb (`\"GET\"` or `\"POST\"`)."),
  display,
  is(attrs(inline)),
)]
pub enum HttpMethod {
  /// HTTP `GET`.
  #[view(str = "GET")]
  Get,
  /// HTTP `POST`.
  #[view(str = "POST")]
  Post,
}

/// Logical HTTP endpoint surface targeted by an `EncodedRequest`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum EndpointSurface {
  /// Phoenix Eternal REST API (`https://perp-api.phoenix.trade`).
  #[default]
  PhoenixRest,
  /// Solana validator JSON-RPC 2.0 HTTP endpoint (`POST /`).
  SolanaRpc,
}
