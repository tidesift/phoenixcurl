//! Deterministic L2 order book state maintained from Phoenix Eternal REST snapshots and WebSocket
//! `l2Book`, `orderbook`, and `exchange` delta frames.

use std::{collections::BTreeMap, vec::Vec};

use phoenixcurl_types::{
  Decimal, MarketSymbol, SlotU64, TimestampSec,
  rest::market::{OrderbookLevel, OrderbookSnapshot},
  ws::{WsExchangeDelta, WsL2BookMessage, WsOrderbookMessage},
};

/// In-memory L2 order book for a single Phoenix Eternal perpetual market.
///
/// Uses `BTreeMap<Decimal, Decimal>` so bid/ask iteration order is deterministic across `no_std +
/// alloc`, `std`, and `wasm32` targets without depending on `HashMap`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct L2BookState {
  symbol: MarketSymbol,
  bids: BTreeMap<Decimal, Decimal>,
  asks: BTreeMap<Decimal, Decimal>,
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
      bids: BTreeMap::new(),
      asks: BTreeMap::new(),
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
    self.bids.clear();
    self.asks.clear();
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
    self.bids.clear();
    self.asks.clear();
    insert_levels(&mut self.bids, snapshot.bids());
    insert_levels(&mut self.asks, snapshot.asks());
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
    if self.has_snapshot && (msg.slot(), msg.slot_index()) < (self.last_slot, self.last_slot_index)
    {
      return false;
    }
    self.bids.clear();
    self.asks.clear();
    insert_levels(&mut self.bids, msg.bids());
    insert_levels(&mut self.asks, msg.asks());
    self.last_slot = msg.slot();
    self.last_slot_index = msg.slot_index();
    self.last_timestamp = Some(msg.timestamp());
    self.has_snapshot = true;
    true
  }

  /// Replaces the book contents from a WebSocket `channel: "orderbook"` frame.
  ///
  /// Returns `false` if the frame targets a different symbol or carries a strictly older slot.
  pub fn apply_orderbook(&mut self, msg: &WsOrderbookMessage) -> bool {
    if msg.symbol() != &self.symbol {
      return false;
    }
    let idx = msg.slot_index().unwrap_or(0);
    if self.has_snapshot && (msg.slot(), idx) < (self.last_slot, self.last_slot_index) {
      return false;
    }
    self.bids.clear();
    self.asks.clear();
    insert_levels(&mut self.bids, msg.bids());
    insert_levels(&mut self.asks, msg.asks());
    self.last_slot = msg.slot();
    self.last_slot_index = idx;
    if let Some(ts) = msg.timestamp() {
      self.last_timestamp = Some(ts);
    }
    self.has_snapshot = true;
    true
  }

  /// Applies incremental bid/ask level updates from a sequenced `exchange` channel delta.
  ///
  /// Levels with size `<= 0` remove that price level from the book. Returns `false` if the delta
  /// does not target this book's symbol.
  pub fn apply_exchange_delta(&mut self, delta: &WsExchangeDelta) -> bool {
    let Some(market) = delta.market() else {
      return false;
    };
    if market != &self.symbol {
      return false;
    }
    apply_level_deltas(&mut self.bids, delta.bids());
    apply_level_deltas(&mut self.asks, delta.asks());
    self.last_slot = delta.slot();
    self.last_slot_index = delta.slot_index();
    self.has_snapshot = true;
    true
  }

  /// Returns the best (highest-priced) bid level, if any.
  #[inline]
  pub fn best_bid(&self) -> Option<OrderbookLevel> {
    self
      .bids
      .iter()
      .next_back()
      .map(|(&price, &size)| OrderbookLevel::new(price, size))
  }

  /// Returns the best (lowest-priced) ask level, if any.
  #[inline]
  pub fn best_ask(&self) -> Option<OrderbookLevel> {
    self
      .asks
      .iter()
      .next()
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
      .bids
      .iter()
      .rev()
      .take(depth)
      .map(|(&price, &size)| OrderbookLevel::new(price, size))
      .collect()
  }

  /// Returns up to `depth` ask levels ordered best (lowest) first.
  pub fn top_asks(&self, depth: usize) -> Vec<OrderbookLevel> {
    self
      .asks
      .iter()
      .take(depth)
      .map(|(&price, &size)| OrderbookLevel::new(price, size))
      .collect()
  }

  /// Returns the number of active bid price levels.
  #[inline]
  pub fn bid_levels(&self) -> usize {
    self.bids.len()
  }

  /// Returns the number of active ask price levels.
  #[inline]
  pub fn ask_levels(&self) -> usize {
    self.asks.len()
  }
}

fn insert_levels(book: &mut BTreeMap<Decimal, Decimal>, levels: &[OrderbookLevel]) {
  for level in levels {
    if level.size().is_positive() {
      book.insert(level.price(), level.size());
    }
  }
}

fn apply_level_deltas(book: &mut BTreeMap<Decimal, Decimal>, levels: &[OrderbookLevel]) {
  for level in levels {
    if level.size().is_positive() {
      book.insert(level.price(), level.size());
    } else {
      book.remove(&level.price());
    }
  }
}
