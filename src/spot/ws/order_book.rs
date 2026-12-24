//! [`OrderBook`] and [`OrderBookUpdate`], a whole order book and a change of one.

use hfat_core::lenient::{option_whole_number_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::{Field, SequenceLink};
use serde::Deserialize;

use crate::spot::PriceLevel;
use crate::websocket::sequence::sequence_link;

/// A whole order book of a limited depth, on [`Channel::OrderBook`](super::Channel::OrderBook). It
/// replaces the one before it.
///
/// `S` is the type of the name of the currency pair and `L` the type of one side. A program with a
/// decoder of its own can choose `&str` and a type that does not allocate.
///
/// verify: the fields are those of the channel `spot.order_book` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/ws/en/>, and `lastUpdateId` and `l` are
/// from recorded messages (sourced 2026-08-11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderBook<S = String, L = Vec<PriceLevel>> {
    /// The currency pair, for example `BTC_USDT`.
    pub s: S,
    /// The key `lastUpdateId`: the id of the last update in the book.
    #[serde(
        rename = "lastUpdateId",
        deserialize_with = "whole_number_from_str_or_number"
    )]
    pub last_update_id: u64,
    /// The bids.
    ///
    /// - none: Gate left the side out. The message replaces both sides, so the book has no bid then.
    ///   Every recorded message carries both sides (sourced 2026-12-23).
    pub bids: Option<L>,
    /// The asks.
    ///
    /// - none: as for `bids`, and the book has no ask then.
    pub asks: Option<L>,
    /// The number of levels per side that the subscription asked for.
    pub l: Field<u64>,
    /// The time of the book.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::SpotWebSocket::with_microsecond_time).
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
            last: self.last_update_id.into(),
        }
    }
}

/// A change of an order book, on [`Channel::OrderBookUpdate`](super::Channel::OrderBookUpdate).
///
/// The first book comes from [`Spot::get_order_book`](crate::spot::Spot::get_order_book) with
/// [`with_id`](crate::spot::GetOrderBook::with_id).
///
/// In a change, a level states the whole new amount at its price and not a difference. An amount of
/// zero removes the price.
///
/// `S` is the type of the name of the currency pair and `L` the type of one side, as in
/// [`OrderBook`].
///
/// verify: the fields are those of the channel `spot.order_book_update` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/ws/en/>. `l`, `e` and `E` are from
/// recorded messages (sourced 2026-08-11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderBookUpdate<S = String, L = Vec<PriceLevel>> {
    /// The currency pair, for example `BTC_USDT`.
    pub s: S,
    /// Whether the message is a whole book, which replaces the book.
    ///
    /// - none: the message is a change. Gate states that it leaves the key out then.
    pub full: Option<bool>,
    /// The key `U`: the id of the first update in the message.
    ///
    /// - none: Gate left it out. Every recorded change carries it (sourced 2026-12-23).
    #[serde(
        rename = "U",
        default,
        deserialize_with = "option_whole_number_from_str_or_number"
    )]
    pub first_update_id: Option<u64>,
    /// The key `u`: the id of the last update in the message.
    #[serde(rename = "u", deserialize_with = "whole_number_from_str_or_number")]
    pub last_update_id: u64,
    /// The changed bids.
    ///
    /// - none: Gate left the side out. In a change the side is as it was. A whole book replaces
    ///   both sides, so it has no bid then.
    pub b: Option<L>,
    /// The changed asks.
    ///
    /// - none: as for `b`.
    pub a: Option<L>,
    /// The number of levels per side that the changes cover.
    pub l: Field<u64>,
    /// The kind of the message, `depthUpdate` in every recorded one (sourced 2026-12-23).
    pub e: Field<String>,
    /// The key `E`: the time of the message.
    ///
    /// - unit: seconds since 1970-01-01 UTC, where `t` has milliseconds.
    #[serde(rename = "E")]
    pub event_time_seconds: Field<u64>,
    /// The time of the change.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::SpotWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}

impl<S, L> OrderBookUpdate<S, L> {
    /// The place of the message in the sequence of its channel, for a
    /// [`ContinuityCheck`](hfat_core::ws::ContinuityCheck).
    ///
    /// The check starts with [`anchor`](hfat_core::ws::ContinuityCheck::anchor) and the
    /// [`id`](crate::spot::OrderBook::id) of the REST book. The program keeps the messages that
    /// arrive before the REST answer and checks them after it.
    ///
    /// - [`SequenceLink::Snapshot`]: `full` is `true`.
    /// - [`SequenceLink::Range`]: a change with `U`.
    /// - [`SequenceLink::Unstated`]: a change without `U`, which Gate does not document.
    #[must_use]
    pub fn sequence_link(&self) -> SequenceLink {
        sequence_link(self.full, self.first_update_id, self.last_update_id)
    }
}
