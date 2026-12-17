//! Deterministic sliding-window rate-limit budget and Phoenix Eternal response header parsing
//! (`x-phoenix-ctr-hash` and `retry-after`), backed by `tidecurl_utils::SlidingWindowBudget`.

#[cfg(any(feature = "std", feature = "alloc"))]
use core::time::Duration;

#[cfg(any(feature = "std", feature = "alloc"))]
use phoenixcurl_types::Utf8Bytes;
#[cfg(any(feature = "std", feature = "alloc"))]
use tidecurl_utils::{SlidingWindowBudget, SlidingWindowConfig, parse_retry_after_secs};
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::network::{RETRY_AFTER_HEADER, X_PHOENIX_CTR_HASH_HEADER};

/// Conservative default Phoenix REST request budget per 60-second window (`600`).
pub const DEFAULT_RATE_LIMIT_REQUESTS_PER_MIN: u32 = 600;

/// Sliding rate-limit window duration in milliseconds (`60_000` ms = 60 seconds).
pub const DEFAULT_RATE_LIMIT_WINDOW_MS: u64 = 60_000;

/// Configuration for `RateLimitBudget`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct RateLimitConfig {
  /// Maximum request weight allowed in one sliding window.
  max_weight: u32,
  /// Sliding window duration in milliseconds.
  window_ms: u64,
}

impl RateLimitConfig {
  /// Default Phoenix REST rate-limit configuration (`600` weight per `60_000` ms).
  pub const DEFAULT: Self = Self {
    max_weight: DEFAULT_RATE_LIMIT_REQUESTS_PER_MIN,
    window_ms: DEFAULT_RATE_LIMIT_WINDOW_MS,
  };
}

impl Default for RateLimitConfig {
  #[inline]
  fn default() -> Self {
    Self::DEFAULT
  }
}

/// Parsed Phoenix Eternal operational response headers (`x-phoenix-ctr-hash` and `retry-after`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(attrs(inline)))]
pub struct PhoenixResponseHeaders {
  /// Server build/container hash reported in `x-phoenix-ctr-hash`.
  ctr_hash: Option<Utf8Bytes>,
  /// Whole-second backoff duration reported in `retry-after` on HTTP `429` or `503`.
  #[view(get(const))]
  retry_after_secs: Option<u64>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl PhoenixResponseHeaders {
  /// Parses Phoenix response headers from any iterator of `(name, value)` pairs using ASCII
  /// case-insensitive header name matching.
  pub fn parse<I, K, V>(headers: I) -> Self
  where
    I: IntoIterator<Item = (K, V)>,
    K: AsRef<str>,
    V: AsRef<str>,
  {
    let mut out = Self::default();
    for (name, value) in headers {
      let key = name.as_ref();
      let val = value.as_ref().trim();
      if key.eq_ignore_ascii_case(X_PHOENIX_CTR_HASH_HEADER) && !val.is_empty() {
        out.ctr_hash = Some(Utf8Bytes::copy_from_str(val));
      } else if key.eq_ignore_ascii_case(RETRY_AFTER_HEADER) {
        out.retry_after_secs = parse_retry_after_secs(val).map(|d| d.as_secs());
      }
    }
    out
  }

  /// Returns `retry_after_secs` as a [`Duration`], if present.
  #[inline]
  pub const fn retry_after(&self) -> Option<Duration> {
    match self.retry_after_secs {
      Some(secs) => Some(Duration::from_secs(secs)),
      None => None,
    }
  }
}

/// Deterministic sliding-window rate-limit budget for Phoenix Eternal REST and Solana RPC calls.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitBudget {
  inner: SlidingWindowBudget,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl RateLimitBudget {
  /// Creates a new [`RateLimitBudget`] with `config`.
  #[inline]
  pub const fn new(config: RateLimitConfig) -> Self {
    Self {
      inner: SlidingWindowBudget::new(SlidingWindowConfig::new(
        config.max_weight(),
        config.window_ms(),
      )),
    }
  }

  /// Returns the active [`RateLimitConfig`].
  #[inline]
  pub const fn config(&self) -> RateLimitConfig {
    let cfg = self.inner.config();
    RateLimitConfig::new(cfg.max_weight(), cfg.window_ms())
  }

  /// Evicts expired entries and expired `retry-after` cooldowns relative to `now_ms`.
  #[inline]
  pub fn prune(&mut self, now_ms: u64) {
    self.inner.prune(now_ms);
  }

  /// Returns remaining available weight at `now_ms`.
  #[inline]
  pub fn remaining(&mut self, now_ms: u64) -> u32 {
    self.inner.remaining(now_ms)
  }

  /// Returns `None` if `weight` is immediately available at `now_ms`, or `Some(wait)` indicating
  /// how long to wait.
  #[inline]
  pub fn retry_after(&mut self, now_ms: u64, weight: u32) -> Option<Duration> {
    self.inner.retry_after(now_ms, weight)
  }

  /// Attempts to acquire `weight` units at `now_ms`.
  #[inline]
  pub fn try_acquire(&mut self, now_ms: u64, weight: u32) -> Result<(), Duration> {
    self.inner.try_acquire(now_ms, weight)
  }

  /// Applies server-instructed `retry-after` backoff from [`PhoenixResponseHeaders`] at `now_ms`.
  pub fn apply_response_headers(&mut self, now_ms: u64, headers: &PhoenixResponseHeaders) {
    self.inner.prune(now_ms);
    if let Some(secs) = headers.retry_after_secs() {
      self.inner.block_for_secs(now_ms, secs);
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl Default for RateLimitBudget {
  #[inline]
  fn default() -> Self {
    Self::new(RateLimitConfig::DEFAULT)
  }
}
