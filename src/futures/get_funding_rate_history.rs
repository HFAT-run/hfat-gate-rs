//! The funding rate history of one contract: `GET /api/v4/futures/{settle}/funding_rate`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFundingRateHistory),
    Method::GET,
    "/api/v4/futures/{settle}/funding_rate",
    AuthKind::Public,
);

/// The parameters of [`Futures::get_funding_rate_history`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetFundingRateHistory {
    contract: String,
    limit: Option<u32>,
    from: Option<Duration>,
    to: Option<Duration>,
}

impl GetFundingRateHistory {
    /// Asks for the funding rates of `contract`, for example `BTC_USDT`.
    #[must_use]
    pub fn new(contract: impl Into<String>) -> Self {
        Self {
            contract: contract.into(),
            limit: None,
            from: None,
            to: None,
        }
    }

    /// Sets the largest number of records in one answer. Gate's default is 100.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in whole seconds and drops a smaller remainder. Gate's text names no unit, and its example is in seconds.
    ///
    /// Gate states that without it, the start is the beginning of the records that `to` and
    /// `limit` select.
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as it does for [`from`](Self::from), and drops a smaller remainder. Gate's default is the current time.
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("contract", &self.contract);
        query.push_option("limit", self.limit.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query
    }
}

/// One funding rate that applied at one time, an element of the answer of
/// [`Futures::get_funding_rate_history`].
///
/// - unit: `t` is seconds since 1970-01-01 UTC, and `r` is a fraction, so `0.0001` is 0.01 %.
///
/// verify: the field names are those of the response table of the funding rate history on the
/// vendor's page <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section.
/// Gate marks both fields as required, and the recorded answer of the crate's tests carries both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FundingRateRecord {
    /// The time at which the funding rate applied.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub t: u64,
    /// The funding rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub r: Decimal,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the funding rates of one contract of the settlement currency of this view, newest
    /// first.
    ///
    /// Gate's answers carried one record per funding interval of the contract, and they listed the
    /// newest record first (sourced 2026-10-28).
    ///
    /// - request: `GET /api/v4/futures/{settle}/funding_rate`, with the parameters of
    ///   [`GetFundingRateHistory`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that returns the funding rate history.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. Gate answered a contract that it does not list with the label
    /// `CONTRACT_NOT_FOUND` (sourced 2026-10-28).
    pub async fn get_funding_rate_history(
        &self,
        request: GetFundingRateHistory,
    ) -> Result<Response<Vec<FundingRateRecord>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rust_decimal::Decimal;

    use super::GetFundingRateHistory;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt` and `BTC_USDT` with
    /// `limit=5`, sourced 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_records() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/futures/funding_rate_btc_usdt_limit5__2026-10-28.json"
            ),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793194358"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Usdt)
            .get_funding_rate_history(GetFundingRateHistory::new("BTC_USDT").limit(5))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/usdt/funding_rate?contract=BTC_USDT&limit=5"
        );
        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_194_358));
        let records = answer.data;
        assert_eq!(records.len(), 5);
        assert_eq!(records[0].t, 1_793_174_400);
        assert_eq!(records[0].r, Decimal::new(73, 6));
        assert_eq!(records[1].r, Decimal::new(1, 4));
        assert_eq!(records[4].t, 1_793_059_200);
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
            .get_funding_rate_history(
                GetFundingRateHistory::new("BTC_USD")
                    .limit(2)
                    .from(Duration::from_secs(1_793_000_000))
                    .to(Duration::from_millis(1_793_190_100_999)),
            )
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/btc/funding_rate?contract=BTC_USD&limit=2&from=1793000000&to=1793190100"
        );
    }
}
