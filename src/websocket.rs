//! The parts of Gate's WebSocket that the spot market and the futures market share, behind the feature
//! `ws` and either market.
//!
//! Each market has its own channels and its own data, in the module `ws` of the market. The frame of a
//! push, the answers to a request and the notices about the connection have one form in both. Here they
//! take the enum of the channels as the parameter `C`, and each market names them without it.

mod answer;
pub(crate) mod decode;
mod push;
#[cfg(test)]
pub(crate) mod push_lines;
pub(crate) mod request;
pub(crate) mod sequence;
mod subscription;
mod system_notice;

pub use answer::{Acknowledgement, ErrorCode, Refusal};
pub use push::{Push, PushEvent, Topic};
pub use subscription::{CandlestickInterval, ObuLevel, OrderBookUpdateFrequency};
pub use system_notice::{SystemNotice, SystemNoticeType};
