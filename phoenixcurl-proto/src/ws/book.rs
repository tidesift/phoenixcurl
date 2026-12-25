//! Deterministic L2 order book state maintained from Phoenix Eternal REST snapshots and WebSocket
//! `l2Book` and `orderbook` frames, backed by `tidecurl_utils::L2Book`.

use std::vec::Vec;

use phoenixcurl_types::{
  Decimal, MarketSymbol, SlotU64, TimestampSec,
  rest::market::{OrderbookLevel, OrderbookSnapshot},
  ws::{WsL2BookMessage, WsOrderbookMessage},
};
use tidecurl_utils::L2Book;

/// In-memory L2 order book for a single Phoenix Eternal perpetual market.
///
/// Uses `tidecurl_utils::L2Book<Decimal, Decimal>` so bid/ask iteration order is deterministic
/// across `no_std + alloc`, `std`, and `wasm32` targets without depending on `HashMap`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct L2BookState {
  symbol: MarketSymbol,
  book: L2Book<Decimal, Decimal>,
  last_slot: SlotU64,
  last_slot_index: u64,
  last_timestamp: Option<TimestampSec>,
  has_snapshot: bool,
}

impl L2BookState {
  /// Creates an empty L2 order book for `symbol`.
  #[inline]
  pub fn new(symbol: impl Into<MarketSymbol>) -> Self {
    Self {
      symbol: symbol.into(),
      book: L2Book::new(),
      last_slot: SlotU64::ZERO,
      last_slot_index: 0,
      last_timestamp: None,
      has_snapshot: false,
    }
  }

  /// Returns the market symbol tracked by this book.
  #[inline]
  pub fn symbol(&self) -> &MarketSymbol {
    &self.symbol
  }

  /// Returns `true` if at least one snapshot or book update has been applied.
  #[inline]
  pub const fn has_snapshot(&self) -> bool {
    self.has_snapshot
  }

  /// Returns the most recent Solana slot applied to this book.
  #[inline]
  pub const fn last_slot(&self) -> SlotU64 {
    self.last_slot
  }

  /// Returns the most recent intra-slot update index applied to this book.
  #[inline]
  pub const fn last_slot_index(&self) -> u64 {
    self.last_slot_index
  }

  /// Returns the most recent Unix second timestamp observed on this book, if any.
  #[inline]
  pub const fn last_timestamp(&self) -> Option<TimestampSec> {
    self.last_timestamp
  }

  /// Clears all price levels and resets slot/snapshot metadata.
  pub fn clear(&mut self) {
    self.book.clear();
    self.last_slot = SlotU64::ZERO;
    self.last_slot_index = 0;
    self.last_timestamp = None;
    self.has_snapshot = false;
  }

  /// Replaces the book contents from a REST `GET /v1/view/orderbook/{symbol}` snapshot.
  ///
  /// Ignores snapshots targeting a different market symbol and returns `false`.
  pub fn apply_rest_snapshot(&mut self, snapshot: &OrderbookSnapshot) -> bool {
    if snapshot.symbol() != &self.symbol {
      return false;
    }
    self.book.replace_snapshot(
      snapshot.bids().iter().map(|l| (l.price(), l.size())),
      snapshot.asks().iter().map(|l| (l.price(), l.size())),
      Decimal::is_positive,
    );
    self.last_slot = snapshot.slot();
    self.last_slot_index = 0;
    self.has_snapshot = true;
    true
  }

  /// Replaces the book contents from a WebSocket `channel: "l2Book"` snapshot/update frame.
  ///
  /// Returns `false` if the frame belongs to a different symbol or carries an older `(slot,
  /// slot_index)` than already applied.
  pub fn apply_l2_book(&mut self, msg: &WsL2BookMessage) -> bool {
    if msg.symbol() != &self.symbol {
      return false;
    }
    let idx = msg.slot_index().unwrap_or(0);
    if self.has_snapshot && (msg.slot(), idx) < (self.last_slot, self.last_slot_index) {
      return false;
    }
    self.book.replace_snapshot(
      msg.bids().iter().map(|l| (l.price(), l.size())),
      msg.asks().iter().map(|l| (l.price(), l.size())),
      Decimal::is_positive,
    );
    self.last_slot = msg.slot();
    self.last_slot_index = idx;
    self.last_timestamp = Some(msg.timestamp());
    self.has_snapshot = true;
    true
  }

  /// Replaces the book contents from a WebSocket `channel: "orderbook"` frame.
  ///
  /// Returns `false` if the frame targets a different symbol or carries a strictly older `(slot,
  /// slot_index)` when slot metadata is present.
  pub fn apply_orderbook(&mut self, msg: &WsOrderbookMessage) -> bool {
    if msg.symbol() != &self.symbol {
      return false;
    }
    let idx = msg.slot_index().unwrap_or(0);
    if let Some(slot) = msg.slot() {
      if self.has_snapshot && (slot, idx) < (self.last_slot, self.last_slot_index) {
        return false;
      }
      self.last_slot = slot;
      self.last_slot_index = idx;
    }
    self.book.replace_snapshot(
      msg.bids().iter().map(|l| (l.price(), l.size())),
      msg.asks().iter().map(|l| (l.price(), l.size())),
      Decimal::is_positive,
    );
    self.has_snapshot = true;
    true
  }

  /// Returns the best (highest-priced) bid level, if any.
  #[inline]
  pub fn best_bid(&self) -> Option<OrderbookLevel> {
    self
      .book
      .best_bid()
      .map(|(&price, &size)| OrderbookLevel::new(price, size))
  }

  /// Returns the best (lowest-priced) ask level, if any.
  #[inline]
  pub fn best_ask(&self) -> Option<OrderbookLevel> {
    self
      .book
      .best_ask()
      .map(|(&price, &size)| OrderbookLevel::new(price, size))
  }

  /// Computes the exact midpoint price `(best_bid + best_ask) / 2`, if both sides are non-empty.
  pub fn mid_price(&self) -> Option<Decimal> {
    let bid = self.best_bid()?.price();
    let ask = self.best_ask()?.price();
    let two = Decimal::from(2_u8);
    bid.checked_add(ask)?.checked_div(two)
  }

  /// Computes the top-of-book spread `best_ask - best_bid`, if both sides are non-empty.
  pub fn spread(&self) -> Option<Decimal> {
    let bid = self.best_bid()?.price();
    let ask = self.best_ask()?.price();
    ask.checked_sub(bid)
  }

  /// Returns up to `depth` bid levels ordered best (highest) first.
  pub fn top_bids(&self, depth: usize) -> Vec<OrderbookLevel> {
    self
      .book
      .top_bids(depth)
      .into_iter()
      .map(|(price, size)| OrderbookLevel::new(price, size))
      .collect()
  }

  /// Returns up to `depth` ask levels ordered best (lowest) first.
  pub fn top_asks(&self, depth: usize) -> Vec<OrderbookLevel> {
    self
      .book
      .top_asks(depth)
      .into_iter()
      .map(|(price, size)| OrderbookLevel::new(price, size))
      .collect()
  }

  /// Returns the number of active bid price levels.
  #[inline]
  pub fn bid_levels(&self) -> usize {
    self.book.bid_levels()
  }

  /// Returns the number of active ask price levels.
  #[inline]
  pub fn ask_levels(&self) -> usize {
    self.book.ask_levels()
  }
}
