//! [`ObuUpdate`], the data of `spot.obu`.

use hfat_core::lenient::{option_whole_number_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::{Field, SequenceLink};
use serde::Deserialize;

use crate::spot::PriceLevel;
use crate::websocket::sequence::sequence_link;

/// A whole order book or a change of one, on [`Channel::Obu`](super::Channel::Obu).
///
/// - whole: `full` is `true`. The message replaces the book. Gate sends one first.
/// - change: `full` is absent. Each level states the whole new amount at its price, and an amount of
///   zero removes the price.
///
/// `S` is the type of the name and `L` the type of one side. A program with a decoder of its own can
/// choose `&str` and a type that does not allocate.
///
/// verify: the fields are those of the channel `spot.obu` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/ws/en/>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct ObuUpdate<S = String, L = Vec<PriceLevel>> {
    /// The name of the stream, for example `ob.BTC_USDT.400`.
    pub s: S,
    /// Whether the message is a whole book.
    ///
    /// - none: the message is a change. Gate states that it leaves the key out then.
    pub full: Option<bool>,
    /// The key `U`: the id of the first update in the message.
    ///
    /// - none: Gate left it out, as in every recorded whole book (sourced 2026-12-23).
    #[serde(
        rename = "U",
        default,
        deserialize_with = "option_whole_number_from_str_or_number"
    )]
    pub first_update_id: Option<u64>,
    /// The key `u`: the id of the last update in the message.
    #[serde(rename = "u", deserialize_with = "whole_number_from_str_or_number")]
    pub last_update_id: u64,
    /// The bids.
    ///
    /// - none: Gate left the side out. In a change the side is as it was. A whole book replaces
    ///   both sides, so it has no bid then.
    pub b: Option<L>,
    /// The asks.
    ///
    /// - none: as for `b`.
    pub a: Option<L>,
    /// The time at which Gate generated the book.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::SpotWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}

impl<S, L> ObuUpdate<S, L> {
    /// The place of the message in the sequence of its stream, for a
    /// [`ContinuityCheck`](hfat_core::ws::ContinuityCheck).
    ///
    /// Gate states that a change follows when its `U` is the last id plus one, and that a program
    /// must subscribe again when it is not.
    ///
    /// - [`SequenceLink::Snapshot`]: `full` is `true`.
    /// - [`SequenceLink::Range`]: a change with `U`.
    /// - [`SequenceLink::Unstated`]: a change without `U`, which Gate does not document.
    #[must_use]
    pub fn sequence_link(&self) -> SequenceLink {
        sequence_link(self.full, self.first_update_id, self.last_update_id)
    }
}
