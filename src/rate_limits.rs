//! The rate-limit facts that Gate puts in the headers of an answer.
//!
//! Gate publishes no global ceiling and no request weight. Each endpoint has its own limit, and the
//! answer reports it. The client reads these numbers and takes no action on them: a limiter that
//! slows the caller down is a [`Transport`](hfat_core::Transport) concern.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#frequency-limit-rule>

use hfat_core::http::HeaderMap;

const LIMIT_HEADER: &str = "x-gate-ratelimit-limit";
const REQUESTS_REMAIN_HEADER: &str = "x-gate-ratelimit-requests-remain";
const RESET_TIMESTAMP_HEADER: &str = "x-gate-ratelimit-reset-timestamp";

/// What the rate-limit headers of one answer say, for the endpoint that answered.
///
/// A header that this type does not read, or whose value does not parse, never fails the call. It
/// stays readable through [`Response::headers`](hfat_core::Response::headers).
///
/// verify: the header names are `X-Gate-RateLimit-Limit`, `X-Gate-RateLimit-Requests-Remain` and
/// `X-Gate-RateLimit-Reset-Timestamp` on the vendor's rate-limit page.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct RateLimits {
    /// `X-Gate-RateLimit-Limit`: Gate's "current limit for current endpoint". It is the ceiling
    /// and not a count of what was used.
    pub limit: Option<u64>,
    /// `X-Gate-RateLimit-Requests-Remain`: Gate's "remaining requests for current endpoint".
    pub requests_remain: Option<u64>,
    /// `X-Gate-RateLimit-Reset-Timestamp`. Gate describes it as the time when the limit resets
    /// "if you have exceeded your `rate_limit`", and otherwise as "just the current timestamp".
    ///
    /// unit: Gate names none. A keyless request that stayed within the limit carried a value of
    /// ten digits that equalled the server time in seconds, on 2026-10-21. The unit of the value
    /// after the limit was exceeded was not measured.
    pub reset_timestamp: Option<u64>,
}

impl RateLimits {
    /// Reads the facts out of the headers of an answer.
    #[must_use]
    pub fn from_headers(headers: &HeaderMap) -> Self {
        let number = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .and_then(|text| text.trim().parse::<u64>().ok())
        };
        Self {
            limit: number(LIMIT_HEADER),
            requests_remain: number(REQUESTS_REMAIN_HEADER),
            reset_timestamp: number(RESET_TIMESTAMP_HEADER),
        }
    }
}

#[cfg(test)]
mod tests;
