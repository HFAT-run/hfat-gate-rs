//! [`Push`], the frame that Gate puts around the data of every channel, and [`Topic`], what a
//! subscription is about.

use hfat_core::unknown_token_enum;
use hfat_core::ws::Field;
use serde::Deserialize;

/// One push: the data of a channel with the time at which Gate sent it.
///
/// `T` is the type of the data, and `C` is the enum of the channels of the market. The enum `Data` of
/// the market names the type of each channel. A program with
/// a JSON decoder of its own can read a push into this type without
/// [`Protocol::decode`](hfat_core::ws::Protocol::decode). It reads the channel first, because this
/// type accepts any channel. For a channel whose data is a list, `T` is a `Vec`, and one element that
/// cannot be read then fails the whole push. A [`Batch`](hfat_core::ws::Batch) comes only from
/// `decode`.
///
/// verify: the fields are those of the section "Response" of the vendor's page
/// <https://www.gate.com/docs/developers/futures/ws/en/#response>. Its `error` is not one of them:
/// no recorded push carries the key (sourced 2026-12-23), and `decode`
/// reads a message with an error as a [`Refusal`](super::Refusal).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Push<T, C> {
    /// The channel.
    pub channel: C,
    /// Whether Gate calls the data a change or a whole.
    ///
    /// - none: Gate left it out, as in its examples of `futures.obu` and `spot.obu`.
    pub event: Field<PushEvent>,
    /// The time of the push.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the push.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the push, on a connection with `with_microsecond_time`.
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
    /// The data.
    pub result: T,
}

unknown_token_enum! {
    /// What Gate says about the data of a push.
    ///
    /// The channel decides how the data reads, never this word: Gate's own examples of
    /// `futures.obu` and `spot.obu` have none.
    ///
    /// verify: the words are those of the section "Method" of the vendor's page
    /// <https://www.gate.com/docs/developers/futures/ws/en/#method>.
    pub enum PushEvent {
        /// "New subscribed data (incremental data)".
        Update = "update",
        /// "New subscribed data (all data)".
        All = "all",
    }
}

/// A channel with the parameters of one subscription.
///
/// The [`topic`](super::Acknowledgement::topic) of an answer equals the `topic` of the subscription that it
/// answers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Topic<C> {
    /// The channel.
    pub channel: C,
    /// The parameters, in the order that Gate documents for the channel.
    pub payload: Vec<String>,
}
