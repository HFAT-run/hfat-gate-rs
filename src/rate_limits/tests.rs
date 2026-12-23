use hfat_core::http::{HeaderMap, HeaderValue};

use super::RateLimits;

#[test]
fn the_three_headers_are_read_and_a_value_that_does_not_parse_is_skipped() {
    let mut headers = HeaderMap::new();
    headers.insert("x-gate-ratelimit-limit", HeaderValue::from_static("200"));
    headers.insert(
        "x-gate-ratelimit-requests-remain",
        HeaderValue::from_static("199"),
    );
    headers.insert(
        "x-gate-ratelimit-reset-timestamp",
        HeaderValue::from_static("soon"),
    );

    let rate_limits = RateLimits::from_headers(&headers);

    assert_eq!(rate_limits.limit, Some(200));
    assert_eq!(rate_limits.requests_remain, Some(199));
    assert_eq!(rate_limits.reset_timestamp, None);
}
