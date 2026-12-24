//! [`OrderBook`] and [`OrderBookUpdate`], the data of the channels whose levels are objects.

use hfat_core::lenient::{
    decimal_from_str_or_number, option_whole_number_from_str_or_number,
    whole_number_from_str_or_number,
};
use hfat_core::ws::{Field, SequenceLink};
use rust_decimal::Decimal;
use serde::Deserialize;

use super::sequence::sequence_link;

/// A whole order book of a limited depth, on [`Channel::OrderBook`](super::Channel::OrderBook) and
/// [`Channel::RpiOrderBook`](super::Channel::RpiOrderBook). It replaces the one before it.
///
/// `S` is the type of the contract name and `L` the type of one side. A program with a decoder of
/// its own can choose `&str` and a type that does not allocate.
///
/// verify: the fields are those of the vendor's tables
/// <https://www.gate.com/docs/developers/futures/ws/en/#legacy-order-book-notification> and
/// <https://www.gate.com/docs/developers/futures/ws/en/#rpi-order-book-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderBook<S = String, L = Vec<OrderBookLevel>> {
    /// The contract, for example `BTC_USDT`.
    pub contract: S,
    /// The id of the book.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The asks.
    ///
    /// - none: Gate left the side out. The message replaces both sides, so the book has no ask then.
    ///   Every recorded message carries both sides (sourced 2026-12-23).
    pub asks: Option<L>,
    /// The bids.
    ///
    /// - none: as for `asks`, and the book has no bid then.
    pub bids: Option<L>,
    /// The number of levels per side that the subscription asked for.
    pub l: Field<u64>,
    /// The time at which Gate generated the book.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}

impl<S, L> OrderBook<S, L> {
    /// The place of the message in the sequence of its channel. It is always
    /// [`SequenceLink::Snapshot`], because each message replaces the book.
    #[must_use]
    pub fn sequence_link(&self) -> SequenceLink {
        SequenceLink::Snapshot {
            last: self.id.into(),
        }
    }
}

/// A change of an order book, on
/// [`Channel::OrderBookUpdate`](super::Channel::OrderBookUpdate).
///
/// The first book comes from
/// [`Futures::get_depth_snapshot`](crate::futures::Futures::get_depth_snapshot) with
/// [`with_id`](crate::futures::GetDepthSnapshot::with_id).
///
/// `S` is the type of the contract name and `L` the type of one side, as in [`OrderBook`].
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-update-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderBookUpdate<S = String, L = Vec<OrderBookLevel>> {
    /// The contract, for example `BTC_USDT`.
    pub s: S,
    /// Whether the message is a whole book of the subscribed depth, which replaces the book.
    ///
    /// - none: the message is a change. Gate states that it leaves the key out then.
    pub full: Option<bool>,
    /// The key `U`: the id of the first update since the last message.
    ///
    /// - none: Gate left it out. Every recorded change carries it (sourced 2026-09-23).
    #[serde(
        rename = "U",
        default,
        deserialize_with = "option_whole_number_from_str_or_number"
    )]
    pub first_update_id: Option<u64>,
    /// The key `u`: the id of the last update since the last message.
    #[serde(rename = "u", deserialize_with = "whole_number_from_str_or_number")]
    pub last_update_id: u64,
    /// The changed bids. A side that did not change is an empty list in the recorded messages
    /// (sourced 2026-09-23).
    ///
    /// - none: Gate left the side out. In a change the side is as it was. A whole book replaces
    ///   both sides, so it has no bid then.
    pub b: Option<L>,
    /// The changed asks, as for `b`.
    ///
    /// - none: as for `b`.
    pub a: Option<L>,
    /// The number of levels per side that the changes cover.
    pub l: Field<u64>,
    /// The time at which Gate generated the change.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}

impl<S, L> OrderBookUpdate<S, L> {
    /// The place of the message in the sequence of its channel, for a
    /// [`ContinuityCheck`](hfat_core::ws::ContinuityCheck).
    ///
    /// The check starts with [`anchor`](hfat_core::ws::ContinuityCheck::anchor) and the
    /// [`id`](crate::futures::FuturesOrderBook::id) of the REST book. The program keeps the messages
    /// that arrive before the REST answer and checks them after it.
    ///
    /// - [`SequenceLink::Snapshot`]: `full` is `true`.
    /// - [`SequenceLink::Range`]: a change with `U`.
    /// - [`SequenceLink::Unstated`]: a change without `U`, which Gate does not document.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#order-book-api>
    #[must_use]
    pub fn sequence_link(&self) -> SequenceLink {
        sequence_link(self.full, self.first_update_id, self.last_update_id)
    }
}

/// One level of an [`OrderBook`] or of an [`OrderBookUpdate`].
///
/// verify: the rows `p` and `s` of the vendor's tables that [`OrderBook`] and [`OrderBookUpdate`]
/// name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderBookLevel {
    /// The price of the level, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub p: Decimal,
    /// The size at the price. In a change it is the whole new size and not a difference.
    ///
    /// - unit: contracts.
    /// - zero: in a change, the level is gone.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub s: Decimal,
}
