#![cfg_attr(not(doctest), doc = include_str!("../README.md"))]
#![forbid(unsafe_code)]
#![cfg_attr(
    not(any(
        feature = "spot",
        feature = "futures",
        feature = "wallet",
        feature = "unified",
        feature = "margin",
        feature = "account",
        feature = "rebate"
    )),
    allow(
        dead_code,
        unused_imports,
        unused_macros,
        reason = "without one of these sections the crate has no route, so the shared parts have no caller"
    )
)]

#[cfg(feature = "account")]
pub mod account;
#[cfg(any(feature = "spot", feature = "futures"))]
mod channel_id;
mod client;
mod endpoint_id;
mod error;
mod error_code;
#[cfg(feature = "futures")]
pub mod futures;
mod label;
#[cfg(feature = "margin")]
pub mod margin;
mod query;
mod rate_limits;
#[cfg(feature = "rebate")]
pub mod rebate;
#[cfg(any(
    feature = "spot",
    feature = "futures",
    feature = "wallet",
    feature = "unified",
    feature = "margin",
    feature = "account",
    feature = "rebate"
))]
mod server_time;
#[cfg(feature = "hmac")]
mod signing;
#[cfg(feature = "spot")]
pub mod spot;
#[cfg(test)]
mod test_support;
#[cfg(feature = "unified")]
pub mod unified;
#[cfg(feature = "wallet")]
pub mod wallet;
#[cfg(all(feature = "ws", any(feature = "spot", feature = "futures")))]
pub mod websocket;
#[cfg(feature = "spot")]
mod wire;

#[cfg(any(feature = "spot", feature = "futures"))]
pub use channel_id::{ChannelId, InvalidChannelId};
pub use client::{GateClient, GateClientBuilder};
pub use endpoint_id::EndpointId;
pub use error::{ApiError, Error};
pub use error_code::ErrorCode;
pub use hfat_core;
pub use label::Label;
pub use rate_limits::RateLimits;
pub use rust_decimal;

/// The answer of a call: the decoded data, and what Gate reported about the rate limits.
///
/// Read the data through [`data`](hfat_core::Response::data) or
/// [`into_data`](hfat_core::Response::into_data). The status and the raw headers are on the
/// value too.
pub type Response<T> = hfat_core::Response<T, RateLimits>;
