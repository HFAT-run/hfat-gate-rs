//! The order book of one contract: `GET /api/v4/futures/{settle}/order_book`.
//!
//! A level of this book is an object `{"p", "s"}`, not the array of the spot book, so the futures
//! market has its own [`PriceLevel`].

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetDepthSnapshot),
    Method::GET,
    "/api/v4/futures/{settle}/order_book",
    AuthKind::Public,
);

/// The parameters of [`Futures::get_depth_snapshot`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetDepthSnapshot {
    contract: String,
    interval: Option<String>,
    limit: Option<u32>,
    with_id: Option<bool>,
}

impl GetDepthSnapshot {
    /// Asks for the order book of `contract`, for example `BTC_USDT`.
    #[must_use]
    pub fn new(contract: impl Into<String>) -> Self {
        Self {
            contract: contract.into(),
            interval: None,
            limit: None,
            with_id: None,
        }
    }

    /// Sets the price precision by which Gate merges the levels, for example `0.1`. Gate's
    /// default is `0`, which merges nothing.
    #[must_use]
    pub fn interval(mut self, interval: impl Into<String>) -> Self {
        self.interval = Some(interval.into());
        self
    }

    /// Sets the number of levels per side. Gate's default is 10.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Asks Gate to return the id of the order book update in [`FuturesOrderBook::id`]. Gate's
    /// default is `false`.
    #[must_use]
    pub fn with_id(mut self, with_id: bool) -> Self {
        self.with_id = Some(with_id);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("contract", &self.contract);
        query.push_option("interval", self.interval.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("with_id", self.with_id.as_ref());
        query
    }
}

/// The answer of [`Futures::get_depth_snapshot`]: the book of one contract.
///
/// - unit: `current` and `update` are seconds since 1970-01-01 UTC with a fraction, for example
///   `1794903357.489` (sourced 2026-11-17). `current_us` and `update_us` are whole microseconds.
///
/// verify: the field names are those of the response table of the futures order book on the
/// vendor's page <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section.
/// The keys `current_us` and `update_us` are those of the `FuturesOrderBook` schema in the vendor's
/// `OpenAPI` document <https://github.com/gate/gateapi-go/blob/master/openapi.yaml> (revision
/// v4.106.181), which marks both optional. Gate marks `asks` and `bids` as required, and the
/// recorded answer of the crate's tests carries every field.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesOrderBook {
    /// The id of the order book update. Gate states that it increments by 1 on each change of the
    /// book.
    ///
    /// none: Gate sends the key only when the request set [`GetDepthSnapshot::with_id`] to `true`.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The time of the answer.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub current: Option<Decimal>,
    /// The time of the last change of the book.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub update: Option<Decimal>,
    /// The time of the answer in microseconds since 1970-01-01 UTC. Gate's text for the field is
    /// "Response data timestamp in microseconds; omitted when unavailable".
    ///
    /// none: Gate leaves the key out when it has no value. An earlier answer carries neither this
    /// key nor [`FuturesOrderBook::update_us`] (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub current_us: Option<i64>,
    /// The time of the last change of the book in microseconds since 1970-01-01 UTC. Gate's text
    /// for the field is "Order book update timestamp in microseconds; omitted when unavailable".
    ///
    /// none: Gate leaves the key out when it has no value, as for [`FuturesOrderBook::current_us`].
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_us: Option<i64>,
    /// The levels that sellers ask. Gate sends the best ask first.
    pub asks: Vec<PriceLevel>,
    /// The levels that buyers bid, in the order of Gate's answer.
    pub bids: Vec<PriceLevel>,
}

/// One level of the futures order book, an element of `asks` or of `bids`.
///
/// verify: the field names are those of the rows of `asks` and `bids` in the response table of the
/// futures order book on the vendor's page, which marks neither as required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PriceLevel {
    /// The price of the level, in the quote currency.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub p: Option<Decimal>,
    /// The size at the price, in contracts.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub s: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the order book of one contract of the settlement currency of this view.
    ///
    /// - request: `GET /api/v4/futures/{settle}/order_book`, with the parameters of
    ///   [`GetDepthSnapshot`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that returns the futures order book.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn get_depth_snapshot(
        &self,
        request: GetDepthSnapshot,
    ) -> Result<Response<FuturesOrderBook>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::GetDepthSnapshot;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt` and `BTC_USDT` with
    /// `limit=5` and `with_id=true`, sourced 2026-11-17.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_levels() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/futures/order_book_btc_usdt_limit5_with_id__2026-11-17.json"
            ),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1794903357"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Usdt)
            .get_depth_snapshot(GetDepthSnapshot::new("BTC_USDT").limit(5).with_id(true))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/usdt/order_book?contract=BTC_USDT&limit=5&with_id=true"
        );
        assert_eq!(answer.rate_limits.limit, Some(200));
        let book = answer.data;
        assert_eq!(book.id, Some(132_536_255_186));
        assert_eq!(book.current, Some(Decimal::new(1_794_903_357_489, 3)));
        assert_eq!(book.update, Some(Decimal::new(1_794_903_357_488, 3)));
        assert_eq!(book.current_us, Some(1_794_903_357_489_179));
        assert_eq!(book.update_us, Some(1_794_903_357_488_797));
        assert_eq!(book.asks.len(), 5);
        assert_eq!(book.asks[0].p, Some(Decimal::new(645_825, 1)));
        assert_eq!(book.asks[0].s, Some(Decimal::new(11_491, 0)));
        assert_eq!(book.bids[1].p, Some(Decimal::new(64_582, 0)));
        assert_eq!(book.bids[1].s, Some(Decimal::new(10, 0)));
    }

    /// A recorded answer that carries neither microsecond key (sourced 2026-10-28). Gate omits
    /// them when it has no value, so the answer must decode with `None`.
    #[tokio::test]
    async fn an_answer_without_the_microsecond_keys_decodes_them_as_none() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/futures/order_book_btc_usdt_limit5_with_id__2026-10-28.json"
            ),
            &[],
        ));
        let client = GateClient::new(transport);

        let answer = client
            .futures(Settle::Usdt)
            .get_depth_snapshot(GetDepthSnapshot::new("BTC_USDT").limit(5).with_id(true))
            .await
            .unwrap();

        assert_eq!(answer.data.current_us, None);
        assert_eq!(answer.data.update_us, None);
        assert_eq!(
            answer.data.current,
            Some(Decimal::new(1_793_192_439_841, 3))
        );
    }
}
