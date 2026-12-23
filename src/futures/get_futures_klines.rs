//! The candlesticks of one contract: `GET /api/v4/futures/{settle}/candlesticks`.
//!
//! A candlestick of the futures market is an object `{"t", "v", "c", "h", "l", "o", "sum"}`, not
//! the array of the spot market, so the futures market has its own [`FuturesCandlestick`].

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::lenient::{decimal_from_str_or_number, option_decimal_from_str_or_number};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesKlines),
    Method::GET,
    "/api/v4/futures/{settle}/candlesticks",
    AuthKind::Public,
);

/// The parameters of [`Futures::get_futures_klines`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetFuturesKlines {
    contract: String,
    interval: Option<String>,
    limit: Option<u32>,
    from: Option<Duration>,
    to: Option<Duration>,
    timezone: Option<String>,
}

impl GetFuturesKlines {
    /// Asks for the candlesticks of `contract`, for example `BTC_USDT`.
    ///
    /// Gate reads two prefixes on the same parameter. `mark_BTC_USDT` asks for the candlesticks of
    /// the mark price and `index_BTC_USDT` for those of the index price. Both answered with the
    /// same object, and with `0` in `v` and in `sum` (sourced 2026-10-28).
    #[must_use]
    pub fn new(contract: impl Into<String>) -> Self {
        Self {
            contract: contract.into(),
            interval: None,
            limit: None,
            from: None,
            to: None,
            timezone: None,
        }
    }

    /// Sets the time between two candlesticks, for example `1m`. Gate's default is `5m`, and the
    /// crate sends the text as it is.
    ///
    /// Gate states that `1w` is a natural week from Monday to Sunday, `7d` is every 7 days since
    /// the Unix epoch, and `30d` is a natural month and not 30 days.
    #[must_use]
    pub fn interval(mut self, interval: impl Into<String>) -> Self {
        self.interval = Some(interval.into());
        self
    }

    /// Sets the number of most recent candlesticks to return. Gate's default is 100.
    ///
    /// Gate's generated clients state that a request with `limit` and `from` or `to` is rejected.
    /// Gate's answers rejected it only when `from` and `to` were both set, with the label
    /// `INVALID_PARAM_VALUE`, and honoured `limit` when at most one of them was set (sourced
    /// 2026-09-01). With `from` or `to` set, Gate's answers carried `limit` plus 1 candlesticks,
    /// because both end boundaries count (sourced 2026-09-01).
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the start of the window, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as Gate's table requires, and drops a smaller remainder. Gate's default is
    /// `to` minus 100 intervals.
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the window, as the time since 1970-01-01 UTC. The client sends it in whole
    /// seconds, as Gate's table requires, and drops a smaller remainder. Gate's default is the
    /// current time.
    ///
    /// Gate refuses a `to` older than about 10000 intervals before now with the label
    /// `INVALID_PARAM_VALUE`, and the refusal follows `to` and not `from` (sourced 2026-09-01).
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    /// Sets the time zone of the boundary of a candlestick. Gate documents the values `utc0`,
    /// `utc8` and `all`, and its default is `utc0`. The crate sends the text as it is.
    ///
    /// With `interval=1d`, `utc0` started a candlestick at 00:00 UTC and `utc8` at 16:00 UTC
    /// (sourced 2026-09-01). Gate answered `all` with the label `INVALID_PARAM_VALUE` (sourced
    /// 2026-10-28).
    #[must_use]
    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("contract", &self.contract);
        query.push_option("interval", self.interval.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query.push_option("timezone", self.timezone.as_ref());
        query
    }
}

/// One candlestick, an element of the answer of [`Futures::get_futures_klines`].
///
/// - unit: `t` is seconds since 1970-01-01 UTC, the prices are in the quote currency, `v` is a
///   number of contracts and `sum` is in the quote currency.
///
/// Gate types `v` as a whole number. The client sends `X-Gate-Size-Decimal: 1`, and Gate then
/// writes it as decimal text, for example `"487093"` (sourced 2026-10-28), so it is a `Decimal`.
///
/// verify: the field names are those of the response table of the futures candlesticks on the
/// vendor's page <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section.
/// Gate marks `t`, `v`, `c`, `h`, `l` and `o` as required and `sum` as not required, and the
/// recorded answers of the crate's tests carry all seven.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesCandlestick {
    /// The time of the start of the candlestick.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub t: u64,
    /// The volume of the candlestick, in contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub v: Decimal,
    /// The closing price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub c: Decimal,
    /// The highest price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub h: Decimal,
    /// The lowest price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub l: Decimal,
    /// The opening price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub o: Decimal,
    /// The trading volume of the candlestick, in the quote currency.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub sum: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the candlesticks of one contract of the settlement currency of this view, oldest
    /// first.
    ///
    /// Gate sends at most 2000 intervals per request, which is 2001 candlesticks when the window
    /// starts and ends on an interval boundary. Gate does not refuse a wider window. It answers
    /// with status 200 and the newest 2001 candlesticks, and nothing in the answer says that it cut
    /// the older ones. Compare the first `t` of the answer with the `from` of the request to notice
    /// it (sourced 2026-09-01).
    ///
    /// - request: `GET /api/v4/futures/{settle}/candlesticks`, with the parameters of
    ///   [`GetFuturesKlines`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that gets the futures candlesticks.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. The label `INVALID_PARAM_VALUE` says that a parameter or the window is out of
    /// range. Gate answered a contract that it does not list with the label `CONTRACT_NOT_FOUND`
    /// (sourced 2026-10-28).
    pub async fn get_futures_klines(
        &self,
        request: GetFuturesKlines,
    ) -> Result<Response<Vec<FuturesCandlestick>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rust_decimal::Decimal;

    use super::GetFuturesKlines;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt` and `BTC_USDT` with
    /// `interval=1m` and `limit=5`, sourced 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_every_field_of_every_row() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/futures/candlesticks_btc_usdt_1m_limit5__2026-10-28.json"
            ),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793194356"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Usdt)
            .get_futures_klines(GetFuturesKlines::new("BTC_USDT").interval("1m").limit(5))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/usdt/candlesticks?contract=BTC_USDT&interval=1m&limit=5"
        );
        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_194_356));
        let rows = answer.data;
        assert_eq!(rows.len(), 5);

        let first = &rows[0];
        assert_eq!(first.t, 1_793_194_080);
        assert_eq!(first.v, Decimal::new(487_093, 0));
        assert_eq!(first.c, Decimal::new(806_129, 1));
        assert_eq!(first.h, Decimal::new(80_636, 0));
        assert_eq!(first.l, Decimal::new(806_089, 1));
        assert_eq!(first.o, Decimal::new(806_179, 1));
        assert_eq!(first.sum, Some(Decimal::new(392_670_887_734, 5)));

        for row in &rows {
            assert!(row.h >= row.o.max(row.c), "{row:?}");
            assert!(row.l <= row.o.min(row.c), "{row:?}");
        }
        assert_eq!(rows[4].t, 1_793_194_320);
    }

    /// Each setter sets its own parameter, the parameters go in the order of Gate's table, and the
    /// view writes its settlement currency into the path.
    /// The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
    #[tokio::test]
    async fn every_parameter_and_the_settlement_currency_are_sent() {
        let transport = MockTransport::replying(Answer::json("[]", &[]));
        let client = GateClient::new(transport.clone());

        client
            .futures(Settle::Btc)
            .get_futures_klines(
                GetFuturesKlines::new("BTC_USD")
                    .interval("1d")
                    .limit(3)
                    .from(Duration::from_secs(1_793_000_000))
                    .to(Duration::from_millis(1_793_190_100_999))
                    .timezone("utc8"),
            )
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/btc/candlesticks?contract=BTC_USD&interval=1d&limit=3&from=1793000000&to=1793190100&timezone=utc8"
        );
    }
}
