//! The query string of a request: the parameters in the order the endpoint method added them,
//! each name and value percent-encoded.
//!
//! Gate signs the query exactly as the request carries it and does not sort it, so the text that
//! this module produces is both signed and sent.

use std::fmt::{self, Write as _};
use std::time::Duration;

/// The parameters of one request.
#[derive(Debug, Default)]
pub(crate) struct Query {
    pairs: Vec<(&'static str, String)>,
}

impl Query {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Adds a parameter. The value is written with `Display`, so a `Decimal` keeps the scale it
    /// was built with and a `bool` becomes `true` or `false`.
    #[cfg_attr(
        not(any(
            test,
            feature = "spot",
            feature = "futures",
            feature = "wallet",
            feature = "unified",
            feature = "margin"
        )),
        allow(
            dead_code,
            reason = "only the spot, futures, wallet, unified and margin sections have an endpoint with a parameter yet"
        )
    )]
    pub(crate) fn push(&mut self, name: &'static str, value: impl fmt::Display) {
        self.pairs.push((name, value.to_string()));
    }

    /// Adds a parameter when the value is set. An unset optional parameter is not sent.
    #[cfg_attr(
        not(any(
            feature = "spot",
            feature = "futures",
            feature = "wallet",
            feature = "unified",
            feature = "margin"
        )),
        allow(
            dead_code,
            reason = "only the spot, futures, wallet, unified and margin sections have an endpoint with an optional parameter yet"
        )
    )]
    pub(crate) fn push_option<V: fmt::Display>(&mut self, name: &'static str, value: Option<&V>) {
        if let Some(value) = value {
            self.push(name, value);
        }
    }

    /// The text `name=value&name=value`, empty when no parameter was added.
    pub(crate) fn encode(&self) -> String {
        let mut text = String::new();
        for (index, (name, value)) in self.pairs.iter().enumerate() {
            if index > 0 {
                text.push('&');
            }
            write_encoded(&mut text, name);
            text.push('=');
            write_encoded(&mut text, value);
        }
        text
    }
}

/// A point in time, written as the whole seconds since 1970-01-01 UTC that Gate reads. A
/// remainder below one second is dropped.
///
/// why: the request types take a `Duration`, so the caller names the unit when it builds one, and
/// this type is the one place that turns it into seconds.
#[cfg_attr(
    not(any(feature = "spot", feature = "futures")),
    allow(
        dead_code,
        reason = "only the spot and futures sections have an endpoint with a point in time yet"
    )
)]
pub(crate) struct WholeSeconds(pub(crate) Duration);

impl fmt::Display for WholeSeconds {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0.as_secs())
    }
}

/// The value of a path parameter, percent-encoded as one segment of the path.
///
/// why: the name of a currency pair can hold characters outside ASCII, which a URI cannot carry
/// as they are, and a `/` in a value would otherwise change the route. Gate reads the encoded
/// segment as the pair.
#[cfg_attr(
    not(any(feature = "spot", feature = "futures")),
    allow(
        dead_code,
        reason = "only the spot and futures sections have an endpoint with a path parameter yet"
    )
)]
pub(crate) fn path_segment(value: &str) -> String {
    let mut text = String::with_capacity(value.len());
    write_encoded(&mut text, value);
    text
}

/// Percent-encodes every byte except the unreserved characters of RFC 3986.
fn write_encoded(target: &mut String, text: &str) {
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            target.push(char::from(byte));
        } else {
            let _ = write!(target, "%{byte:02X}");
        }
    }
}
