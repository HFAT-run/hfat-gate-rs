//! [`Acknowledgement`] and [`Refusal`], the two answers of Gate to a request.

use hfat_core::unknown_code_enum;
use hfat_core::ws::{Field, FieldValue, NotReadable, Scalar, object_as};
use serde::Deserialize;
use serde::de::{IgnoredAny, MapAccess};

use super::Topic;

unknown_code_enum! {
    /// Why Gate refused a request.
    ///
    /// verify: the codes and the texts are those of the section "Error" of the vendor's page
    /// <https://www.gate.com/docs/developers/futures/ws/en/#error>. The same section for the spot
    /// market, <https://www.gate.com/docs/developers/apiv4/ws/en/#error>, has the same four codes in
    /// other words.
    pub enum ErrorCode {
        /// The request has another shape than Gate reads.
        InvalidArgumentStruct = 1 "invalid argument struct",
        /// A parameter is wrong, or the connection holds the subscription already.
        InvalidArgument = 2 "invalid argument",
        /// The failure is on Gate's side.
        ServiceError = 3 "service error",
        /// The signature, the key or the time of a signed request is wrong.
        AuthenticationFail = 4 "authentication fail",
    }
}

/// Gate accepted a subscription or the end of one.
///
/// Gate states that an answer without an error is a success, so the `status` that it also writes
/// is not a field here.
///
/// verify: the common fields are those of the section "Response" of the vendor's page
/// <https://www.gate.com/docs/developers/futures/ws/en/#response>. `conn_id`, `trace_id` and
/// `payload` are in the vendor's examples of `futures.obu` and in recorded answers of other
/// channels (sourced 2026-09-23), and the table does not list them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Acknowledgement<C> {
    /// The channel of the request.
    pub channel: C,
    /// The parameters of the request.
    ///
    /// - none: Gate did not repeat them, as in the vendor's examples of the older channels.
    pub payload: Option<Vec<String>>,
    /// The id that `subscribe_with_id` of the protocol sent.
    pub id: Field<i64>,
    /// The time of the answer.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the answer.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the answer, on a connection with `with_microsecond_time`.
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
    /// The id that Gate gave the connection.
    pub conn_id: Field<String>,
    /// The id under which Gate traces the request.
    pub trace_id: Field<String>,
    /// The key `requestId`. In recorded answers of the spot market it equals `trace_id`, and those of
    /// the futures market lack it (sourced 2026-12-23).
    pub request_id: Field<String>,
}

impl<C: Clone> Acknowledgement<C> {
    /// The topic of the subscription that the answer is for.
    ///
    /// - none: Gate did not repeat the parameters.
    #[must_use]
    pub fn topic(&self) -> Option<Topic<C>> {
        topic(&self.channel, self.payload.as_ref())
    }
}

/// Gate refused a request. The connection stays open.
///
/// verify: as for [`Acknowledgement`], and `code` and `message` are the object `error` of the
/// section "Error" of the vendor's page
/// <https://www.gate.com/docs/developers/futures/ws/en/#error>.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal<C> {
    /// The channel of the request.
    pub channel: C,
    /// The parameters of the request.
    ///
    /// - none: Gate did not repeat them.
    pub payload: Option<Vec<String>>,
    /// The event of the request, `subscribe` or `unsubscribe`.
    pub event: Field<String>,
    /// The reason as a code.
    pub code: Field<ErrorCode>,
    /// The reason in Gate's words, for example `Alert sub ob.BTC_USDT.400` for a second
    /// subscription to the same order book.
    pub message: Field<String>,
    /// The id that `subscribe_with_id` of the protocol sent.
    pub id: Field<i64>,
    /// The time of the answer.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub time: Field<u64>,
    /// The time of the answer.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub time_ms: Field<u64>,
    /// The time of the answer, on a connection with `with_microsecond_time`.
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
    /// The id that Gate gave the connection.
    pub conn_id: Field<String>,
    /// The id under which Gate traces the request.
    pub trace_id: Field<String>,
    /// The key `requestId`. In recorded answers of the spot market it equals `trace_id`, and those of
    /// the futures market lack it (sourced 2026-12-23).
    pub request_id: Field<String>,
}

impl<C: Clone> Refusal<C> {
    /// The topic of the subscription that the answer is for.
    ///
    /// - none: Gate did not repeat the parameters.
    #[must_use]
    pub fn topic(&self) -> Option<Topic<C>> {
        topic(&self.channel, self.payload.as_ref())
    }
}

fn topic<C: Clone>(channel: &C, payload: Option<&Vec<String>>) -> Option<Topic<C>> {
    Some(Topic {
        channel: channel.clone(),
        payload: payload?.clone(),
    })
}

/// The frame of both answers.
#[derive(Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
pub(super) struct Answer<C> {
    channel: C,
    event: Field<String>,
    payload: Option<Vec<String>>,
    id: Field<i64>,
    time: Field<u64>,
    time_ms: Field<u64>,
    time_us: Field<u64>,
    conn_id: Field<String>,
    trace_id: Field<String>,
    #[serde(rename = "requestId")]
    request_id: Field<String>,
    error: Field<ErrorObject>,
    #[serde(rename = "result")]
    _result: Option<IgnoredAny>,
}

impl<C> Answer<C> {
    pub(super) fn into_acknowledgement(self) -> Acknowledgement<C> {
        Acknowledgement {
            channel: self.channel,
            payload: self.payload,
            id: self.id,
            time: self.time,
            time_ms: self.time_ms,
            time_us: self.time_us,
            conn_id: self.conn_id,
            trace_id: self.trace_id,
            request_id: self.request_id,
        }
    }

    pub(super) fn into_refusal(self) -> Refusal<C> {
        let (code, message) = match self.error {
            Field::Value(error) => (error.code, error.message),
            Field::Unreadable(error) => {
                (Field::Unreadable(error.clone()), Field::Unreadable(error))
            }
            _ => (Field::Absent, Field::Absent),
        };
        Refusal {
            channel: self.channel,
            payload: self.payload,
            event: self.event,
            code,
            message,
            id: self.id,
            time: self.time,
            time_ms: self.time_ms,
            time_us: self.time_us,
            conn_id: self.conn_id,
            trace_id: self.trace_id,
            request_id: self.request_id,
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
struct ErrorObject {
    code: Field<ErrorCode>,
    message: Field<String>,
}

impl FieldValue for ErrorObject {
    fn from_scalar(_: Scalar<'_>) -> Result<Option<Self>, NotReadable> {
        Err(NotReadable)
    }

    fn from_object<'de, A: MapAccess<'de>>(object: A) -> Result<Option<Self>, A::Error> {
        object_as(object)
    }
}
