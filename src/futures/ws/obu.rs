//! [`ObuUpdate`], the data of `futures.obu` and `futures.rpi_obu`.

use std::fmt;

use hfat_core::lenient::{
    decimal_from_str_or_number, option_whole_number_from_str_or_number,
    whole_number_from_str_or_number,
};
use hfat_core::ws::{Field, SequenceLink};
use rust_decimal::Decimal;
use serde::de::{self, IgnoredAny, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::sequence::sequence_link;

/// A whole order book or a change of one, on [`Channel::Obu`](super::Channel::Obu) and
/// [`Channel::RpiObu`](super::Channel::RpiObu).
///
/// - whole: `full` is `true`. The message replaces the book. Gate sends one first and can send
///   others later on the same subscription.
/// - change: `full` is absent. Each level states the new size at its price, and a size of zero
///   removes the price.
///
/// `S` is the type of the name and `L` the type of one side. A program with a decoder of its own
/// can choose `&str` and a type that does not allocate.
///
/// verify: the fields are those of the vendor's tables
/// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-v2-update-notification> and
/// <https://www.gate.com/docs/developers/futures/ws/en/#rpi-order-book-v2-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct ObuUpdate<S = String, L = Vec<ObuLevelChange>> {
    /// The name of the stream, for example `ob.BTC_USDT.400`.
    pub s: S,
    /// Whether the message is a whole book.
    ///
    /// - none: the message is a change. Gate states that it leaves the key out then.
    pub full: Option<bool>,
    /// The key `U`: the id of the first update in the message.
    ///
    /// - none: Gate left it out, as in every recorded whole book (sourced 2026-09-23).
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
    ///   both sides, so it has no bid then. A change can lack both sides and still moves the ids.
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
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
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
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#maintain-local-depth>
    #[must_use]
    pub fn sequence_link(&self) -> SequenceLink {
        sequence_link(self.full, self.first_update_id, self.last_update_id)
    }
}

/// One level of an [`ObuUpdate`].
///
/// Gate sends a level as an array of two text values, the price and then the amount.
///
/// verify: `OrderBookArray` of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-v2-update-notification>.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ObuLevelChange {
    /// The price of the level, in the quote currency.
    pub price: Decimal,
    /// The size at the price. It is the whole size and not a difference.
    ///
    /// - unit: contracts.
    /// - zero: the level is gone.
    pub amount: Decimal,
}

impl<'de> Deserialize<'de> for ObuLevelChange {
    /// Reads `[price, amount]`. A value after the amount fails only with the feature
    /// `deny-unknown-fields`.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(LevelVisitor)
    }
}

struct LevelVisitor;

impl<'de> Visitor<'de> for LevelVisitor {
    type Value = ObuLevelChange;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an array of a price and an amount")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut array: A) -> Result<ObuLevelChange, A::Error> {
        let price = array
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(0, &self))?;
        let amount = array
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(1, &self))?;
        while array.next_element::<IgnoredAny>()?.is_some() {
            if cfg!(any(test, feature = "deny-unknown-fields")) {
                return Err(de::Error::invalid_length(3, &self));
            }
        }
        Ok(ObuLevelChange {
            price: price.0,
            amount: amount.0,
        })
    }
}

#[derive(Deserialize)]
struct Amount(#[serde(deserialize_with = "decimal_from_str_or_number")] Decimal);
