//! The recent trades of one contract: `GET /api/v4/futures/{settle}/trades`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::ListFuturesTrades),
    Method::GET,
    "/api/v4/futures/{settle}/trades",
    AuthKind::Public,
);

/// The parameters of [`Futures::list_futures_trades`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListFuturesTrades {
    contract: String,
    limit: Option<u32>,
    offset: Option<u32>,
    last_id: Option<String>,
    from: Option<Duration>,
    to: Option<Duration>,
}

impl ListFuturesTrades {
    /// Asks for the trades of `contract`, for example `BTC_USDT`.
    #[must_use]
    pub fn new(contract: impl Into<String>) -> Self {
        Self {
            contract: contract.into(),
            limit: None,
            offset: None,
            last_id: None,
            from: None,
            to: None,
        }
    }

    /// Sets the largest number of trades in one answer. Gate's default is 100 and the minimum 1.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the offset of the list, from 0. Gate's default is 0.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets the id of the last trade of the previous list, as the start of the next list.
    ///
    /// Gate marks the parameter deprecated and points to [`from`](Self::from) and
    /// [`to`](Self::to).
    #[must_use]
    pub fn last_id(mut self, last_id: impl Into<String>) -> Self {
        self.last_id = Some(last_id.into());
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as Gate's table requires, and drops a smaller remainder.
    ///
    /// Gate states that without it, `to` and `limit` bound the list, and that when the range holds
    /// more trades than `limit`, Gate returns `limit` of them.
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as Gate's table requires, and drops a smaller remainder. Gate's default is
    /// the current time.
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("contract", &self.contract);
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query.push_option("last_id", self.last_id.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query
    }
}

/// One trade of a contract, an element of the answer of [`Futures::list_futures_trades`].
///
/// - unit: `create_time` and `create_time_ms` are seconds since 1970-01-01 UTC with a fraction, a
///   price is in the quote currency and a size is a number of contracts.
///
/// Gate types `size` as a whole number. The client sends `X-Gate-Size-Decimal: 1`, and Gate then
/// writes the size as decimal text, for example `"-5784"` (sourced 2026-10-28), so it is a
/// `Decimal`.
///
/// verify: the field names are those of the response table of the futures trades on the vendor's
/// page <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, which marks
/// none of them as required. The recorded answer of the crate's tests carries each field except
/// `is_internal`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesTrade {
    /// The id of the trade. Gate calls it the fill id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The time of the trade. Gate types it as a number, so it is a `Decimal`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The time of the trade, which Gate describes as having millisecond precision to three decimal
    /// places.
    ///
    /// Gate's answers carried the same value as `create_time`, in seconds with three decimals and
    /// not a count of milliseconds (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time_ms: Option<Decimal>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The size of the trade.
    ///
    /// Gate's text does not gloss the sign. Its answers carried a negative size on some trades and
    /// a positive one on others (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub size: Option<Decimal>,
    /// The price of the trade.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// Gate marks the field deprecated and glosses nothing else.
    ///
    /// none: Gate's answers carried no such key (sourced 2026-10-28).
    pub is_internal: Option<bool>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the recent trades of one contract of the settlement currency of this view, newest
    /// first.
    ///
    /// The route is public, and the trades carry no field that belongs to an account.
    ///
    /// - request: `GET /api/v4/futures/{settle}/trades`, with the parameters of
    ///   [`ListFuturesTrades`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that returns the market transaction records.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. Gate answered a contract that it does not list with the label
    /// `CONTRACT_NOT_FOUND` (sourced 2026-10-28).
    pub async fn list_futures_trades(
        &self,
        request: ListFuturesTrades,
    ) -> Result<Response<Vec<FuturesTrade>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rust_decimal::Decimal;

    use super::ListFuturesTrades;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt` and `BTC_USDT` with
    /// `limit=4`, sourced 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_trades() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/futures/trades_btc_usdt_limit4__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793194351"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Usdt)
            .list_futures_trades(ListFuturesTrades::new("BTC_USDT").limit(4))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/usdt/trades?contract=BTC_USDT&limit=4"
        );
        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_194_351));
        let trades = answer.data;
        assert_eq!(trades.len(), 4);

        let sell = &trades[0];
        assert_eq!(sell.id, Some(862_091_193));
        assert_eq!(sell.create_time, Some(Decimal::new(1_793_194_350_735, 3)));
        assert_eq!(
            sell.create_time_ms,
            Some(Decimal::new(1_793_194_350_735, 3))
        );
        assert_eq!(sell.contract.as_deref(), Some("BTC_USDT"));
        assert_eq!(sell.size, Some(Decimal::new(-5784, 0)));
        assert_eq!(sell.price, Some(Decimal::new(807_163, 1)));
        assert_eq!(sell.is_internal, None);

        assert_eq!(trades[1].size, Some(Decimal::new(663, 0)));
        assert_eq!(trades[3].id, Some(862_091_190));
    }

    /// Each setter sets its own parameter, the parameters go in the order of Gate's table, and the
    /// view writes its settlement currency into the path.
    /// The start is built in seconds and the end in milliseconds with a remainder, and the query carries both in whole seconds.
    #[tokio::test]
    async fn every_parameter_and_the_settlement_currency_are_sent() {
        let transport = MockTransport::replying(Answer::json("[]", &[]));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Btc)
            .list_futures_trades(
                ListFuturesTrades::new("BTC_USD")
                    .limit(2)
                    .offset(1)
                    .last_id("862089369")
                    .from(Duration::from_secs(1_793_194_000))
                    .to(Duration::from_millis(1_793_194_300_999)),
            )
            .await
            .unwrap();

        assert_eq!(answer.data, []);
        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/btc/trades?contract=BTC_USD&limit=2&offset=1&last_id=862089369&from=1793194000&to=1793194300"
        );
    }
}
