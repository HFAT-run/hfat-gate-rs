//! The WebSocket of the spot market, behind the features `spot` and `ws`.
//!
//! [`SpotWebSocket`] is the [`Protocol`](hfat_core::ws::Protocol) of the market: it builds the
//! handshake and the requests, and it reads each message of Gate into an [`Event`]. It owns no socket.
//! [`hfat_core::ws::Connection`] sends its requests through a socket, and a program with a socket of
//! its own uses the protocol alone.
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
//! place in a sequence, the price and the amount of a level or of a trade. A message in which Gate
//! sends something else there is [`Undecodable`](hfat_core::ws::Event::Undecodable), and in a
//! [`Batch`](hfat_core::ws::Batch) only that element fails. Every other field is a
//! [`Field`](hfat_core::ws::Field), which fails alone.
//!
//! A private channel needs `SpotWebSocket::with_credentials`, and its subscription is signed.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/>
//!
//! # Examples
//!
//! The first request of a program that follows one order book:
//!
//! ```
//! use hfat_gate::hfat_core::ws::Protocol;
//! use hfat_gate::spot::ws::{ObuLevel, SpotWebSocket, Subscription};
//!
//! let gate = SpotWebSocket::new();
//! let handshake = gate.handshake()?;
//! assert_eq!(handshake.uri(), "wss://api.gateio.ws/ws/v4/");
//!
//! let book = Subscription::obu(["BTC_USDT"], ObuLevel::Level50);
//! let requests = gate.subscribe(&[book])?;
//! assert_eq!(requests.len(), 1);
//! # Ok::<(), hfat_gate::hfat_core::ws::MessageError>(())
//! ```

mod balance;
mod book_ticker;
mod candlestick;
mod channel;
mod cross_loan;
mod decode;
mod funding_balance;
mod margin_balance;
mod obu;
mod order;
mod order_book;
mod order_v2;
mod price_order;
mod protocol;
mod subscription;
mod ticker;
mod trade;
mod usertrade;
mod usertrade_v2;

pub use balance::{Balance, BalanceChangeType};
pub use book_ticker::BookTicker;
pub use candlestick::Candlestick;
pub use channel::Channel;
pub use cross_loan::CrossLoan;
pub use decode::{Data, Event, SpotVocabulary};
pub use funding_balance::FundingBalance;
pub use margin_balance::MarginBalance;
pub use obu::ObuUpdate;
pub use order::{Order, OrderEvent, OrderPushType};
pub use order_book::{OrderBook, OrderBookUpdate};
pub use order_v2::OrderV2;
pub use price_order::PriceOrder;
pub use protocol::SpotWebSocket;
pub use subscription::{OrderBookDepth, OrderBookInterval, Subscription};
pub use ticker::Ticker;
pub use trade::{Trade, TradeMode};
pub use usertrade::Usertrade;
pub use usertrade_v2::UsertradeV2;

pub use crate::websocket::{
    CandlestickInterval, ErrorCode, ObuLevel, OrderBookUpdateFrequency, PushEvent, SystemNotice,
    SystemNoticeType,
};

/// One push of a spot channel. [`Data`] names the type `T` of each channel.
pub type Push<T> = crate::websocket::Push<T, Channel>;

/// A spot channel with the parameters of one subscription.
pub type Topic = crate::websocket::Topic<Channel>;

/// The answer with which Gate accepts a spot subscription or the end of one.
pub type Acknowledgement = crate::websocket::Acknowledgement<Channel>;

/// The answer with which Gate refuses a spot request.
pub type Refusal = crate::websocket::Refusal<Channel>;
