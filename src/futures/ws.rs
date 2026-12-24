//! The WebSocket of the futures market, behind the features `futures` and `ws`.
//!
//! [`FuturesWebSocket`] is the [`Protocol`](hfat_core::ws::Protocol) of one settlement currency: it
//! builds the handshake and the requests, and it reads each message of Gate into an [`Event`]. It
//! owns no socket. [`hfat_core::ws::Connection`] sends its requests through a socket, and a program
//! with a socket of its own uses the protocol alone.
//!
//! - [`Subscription`] names what a program wants, with one constructor per channel.
//! - [`Data`] is what Gate pushes, with one variant per channel.
//! - [`SystemNotice`] is what Gate says about the connection, without a request.
//! - [`Acknowledgement`] and [`Refusal`] are the answers to a request.
//!
//! The data types of an order book have a `sequence_link`, which a
//! [`ContinuityCheck`](hfat_core::ws::ContinuityCheck) reads to say whether a message is missing.
//!
//! A field without which a message would say something else is a plain type: what it is about, its
//! place in a sequence, the price and the size of a level or of a trade, the size of an order or of
//! a position, a balance. A message in which Gate sends something else there is
//! [`Undecodable`](hfat_core::ws::Event::Undecodable). Every other field is a
//! [`Field`](hfat_core::ws::Field), which fails alone. In a [`Batch`](hfat_core::ws::Batch), an
//! element that cannot be read fails alone too.
//!
//! Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/>
//!
//! # Examples
//!
//! The first request of a program that follows one order book:
//!
//! ```
//! use hfat_gate::futures::Settle;
//! use hfat_gate::futures::ws::{FuturesWebSocket, ObuLevel, Subscription};
//! use hfat_gate::hfat_core::ws::Protocol;
//!
//! let gate = FuturesWebSocket::new(Settle::Usdt);
//! let handshake = gate.handshake()?;
//! assert_eq!(handshake.uri(), "wss://fx-ws.gateio.ws/v4/ws/usdt");
//!
//! let book = Subscription::obu(["BTC_USDT"], ObuLevel::Level50);
//! let requests = gate.subscribe(&[book])?;
//! assert_eq!(requests.len(), 1);
//! # Ok::<(), hfat_gate::hfat_core::ws::MessageError>(())
//! ```

mod adl_warning;
mod auto_deleverage;
mod balance;
mod book_ticker;
mod candlestick;
mod channel;
mod contract_info;
mod contract_stats;
mod decode;
mod liquidate;
mod obu;
mod order;
mod order_book;
mod order_v2;
mod position;
mod position_adl_rank;
mod position_close;
mod protocol;
mod public_liquidate;
mod reduce_risk_limit;
mod sequence;
mod subscription;
mod ticker;
mod trade;
mod usertrade;

pub use adl_warning::AdlWarning;
pub use auto_deleverage::AutoDeleverage;
pub use balance::{Balance, BalanceType};
pub use book_ticker::BookTicker;
pub use candlestick::Candlestick;
pub use channel::Channel;
pub use contract_info::{ContractInfo, ContractRiskLimitTier};
pub use contract_stats::ContractStats;
pub use decode::{Data, Event, FuturesVocabulary};
pub use liquidate::Liquidate;
pub use obu::{ObuLevelChange, ObuUpdate};
pub use order::Order;
pub use order_book::{OrderBook, OrderBookLevel, OrderBookUpdate};
pub use order_v2::{OrderV2, OrderV2FinishAs};
pub use position::Position;
pub use position_adl_rank::PositionAdlRank;
pub use position_close::PositionClose;
pub use protocol::FuturesWebSocket;
pub use public_liquidate::PublicLiquidate;
pub use reduce_risk_limit::ReduceRiskLimit;
pub use subscription::{
    ContractStatsInterval, OrderBookLimit, OrderBookUpdateLevel, RpiOrderBookLimit, Subscription,
};
pub use ticker::{Ticker, TickerEventType, TickerPriceType};
pub use trade::Trade;
pub use usertrade::Usertrade;

pub use crate::websocket::{
    CandlestickInterval, ErrorCode, ObuLevel, OrderBookUpdateFrequency, PushEvent, SystemNotice,
    SystemNoticeType,
};

/// One push of a futures channel. [`Data`] names the type `T` of each channel.
///
/// # Examples
///
/// Reading a push without a copy of its texts:
///
/// ```
/// use hfat_gate::futures::ws::{Channel, ObuUpdate, Push};
///
/// let text = r#"{"channel":"futures.obu","result":{"t":1743673027017,"s":"ob.BTC_USDT.400",
///     "U":79072179674,"u":79072179694,"b":[["83702.2","62"]]},"time_ms":1743673027020}"#;
/// let push: Push<ObuUpdate<&str, Vec<(&str, &str)>>> = serde_json::from_str(text)?;
///
/// assert_eq!(push.channel, Channel::Obu);
/// assert_eq!(push.result.s, "ob.BTC_USDT.400");
/// assert_eq!(push.result.b, Some(vec![("83702.2", "62")]));
/// // Gate left the asks out, so they did not change.
/// assert_eq!(push.result.a, None);
/// # Ok::<(), serde_json::Error>(())
/// ```
pub type Push<T> = crate::websocket::Push<T, Channel>;

/// A futures channel with the parameters of one subscription.
pub type Topic = crate::websocket::Topic<Channel>;

/// The answer with which Gate accepts a futures subscription or the end of one.
pub type Acknowledgement = crate::websocket::Acknowledgement<Channel>;

/// The answer with which Gate refuses a futures request.
pub type Refusal = crate::websocket::Refusal<Channel>;
