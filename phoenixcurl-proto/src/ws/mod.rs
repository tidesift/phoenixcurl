//! Transport-blind Phoenix Eternal WebSocket (`/v1/ws`) session state machine and L2 order book.

/// Deterministic L2 order book state driven by REST snapshots and WS updates.
pub mod book;
/// Sans-I/O Phoenix Eternal WebSocket session state machine.
pub mod session;

pub use book::L2BookState;
pub use session::{
  DEFAULT_WS_PING_INTERVAL_MS, DEFAULT_WS_PONG_TIMEOUT_MS, ExchangeSequenceGap, WsEvent,
  WsOutbound, WsSession, WsSessionConfig,
};
