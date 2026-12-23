//! The tickers of the futures market: `GET /api/v4/futures/{settle}/tickers`.
//!
//! Gate serves the 24-hour statistics, the prices and the best bid and ask of a contract in this
//! one route, so the crate has one method for it.

use hfat_core::http::Method;
use hfat_core::lenient::{
    decimal_from_str_or_number, option_decimal_from_str_or_number,
    option_whole_number_from_str_or_number,
};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesTickers),
    Method::GET,
    "/api/v4/futures/{settle}/tickers",
    AuthKind::Public,
);

/// The parameters of [`Futures::get_futures_tickers`].
///
/// A parameter that is not set is not sent, and Gate applies its default. Without
/// [`contract`](Self::contract) Gate returns every contract.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetFuturesTickers {
    contract: Option<String>,
}

impl GetFuturesTickers {
    /// Asks for the tickers of every contract.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the ticker of `contract` only, for example `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query
    }
}

/// The ticker of one contract, an element of the answer of [`Futures::get_futures_tickers`].
///
/// - unit: a price is in the quote currency, a size is a number of contracts, a rate is a
///   fraction, so `0.000048` is 0.0048 %, and `change_percentage` is percent.
///
/// Gate writes every price, size, volume and rate as decimal text, so each is a `Decimal`.
///
/// verify: the field names are those of the response table of the futures ticker on the vendor's
/// page <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section. The fields
/// from `contract` to `lowest_size` are required there. The recorded answers of the crate's tests
/// carry each of them, `quanto_multiplier` and, for `btc`, the two deprecated volumes. No recorded
/// answer carries the other optional fields. That table lists neither `quanto_multiplier` nor
/// `cur_time`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesTicker {
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The last trading price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub last: Decimal,
    /// The mark price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub mark_price: Decimal,
    /// The index price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub index_price: Decimal,
    /// The funding rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_rate: Decimal,
    /// The indicative funding rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_rate_indicative: Decimal,
    /// The volume traded over the last 24 hours.
    ///
    /// unit: contracts. Gate's text does not gloss the unit. On `usdt` settlement its answers carried
    /// `volume_24h_base` as this volume times `quanto_multiplier`, rounded down (sourced
    /// 2026-10-28).
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub volume_24h: Decimal,
    /// The volume traded over the last 24 hours, in the base currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub volume_24h_base: Decimal,
    /// The change of price over the last 24 hours.
    ///
    /// unit: percent, so `0.95` is 0.95 %.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub change_percentage: Decimal,
    /// The open interest, in contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub total_size: Decimal,
    /// The lowest price over the last 24 hours.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub low_24h: Decimal,
    /// The highest price over the last 24 hours.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub high_24h: Decimal,
    /// The change of price over the last 24 hours, as an amount in the quote currency and not a
    /// percentage. It is negative on a decline.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub change_price: Decimal,
    /// The volume traded over the last 24 hours, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub volume_24h_quote: Decimal,
    /// The volume traded over the last 24 hours, in the settlement currency.
    ///
    /// Gate states that on a contract settled in USDT it equals
    /// [`volume_24h_quote`](Self::volume_24h_quote).
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub volume_24h_settle: Decimal,
    /// The highest bid, the best price at which a buyer bids.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub highest_bid: Decimal,
    /// The size at the highest bid, in contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub highest_size: Decimal,
    /// The lowest ask, the best price at which a seller offers.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub lowest_ask: Decimal,
    /// The size at the lowest ask, in contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub lowest_size: Decimal,
    /// The amount of the base currency that one contract represents.
    ///
    /// none: Gate's table of the ticker does not list the field, and its answers carried it on
    /// every contract (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub quanto_multiplier: Option<Decimal>,
    /// A field that Gate lists for a quanto contract only.
    ///
    /// none: Gate's text does not gloss it, and its answers carried no such key (sourced
    /// 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub quanto_base_rate: Option<Decimal>,
    /// The change of price in the time zone UTC+0.
    ///
    /// none: Gate's text does not gloss it, and its answers carried no such key (sourced
    /// 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub change_utc0: Option<Decimal>,
    /// The change of price in the time zone UTC+8.
    ///
    /// none: as for [`change_utc0`](Self::change_utc0).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub change_utc8: Option<Decimal>,
    /// The change of price in the time zone UTC+0, as an amount.
    ///
    /// none: as for [`change_utc0`](Self::change_utc0).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub change_utc0_price: Option<Decimal>,
    /// The change of price in the time zone UTC+8, as an amount.
    ///
    /// none: as for [`change_utc0`](Self::change_utc0).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub change_utc8_price: Option<Decimal>,
    /// The volume traded over the last 24 hours, in BTC. Gate marks the field deprecated and points
    /// to `volume_24h_base`, `volume_24h_quote` and `volume_24h_settle`.
    ///
    /// none: Gate's answers carried the key for `btc` settlement and not for `usdt` settlement
    /// (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub volume_24h_btc: Option<Decimal>,
    /// The volume traded over the last 24 hours, in USD. Gate marks the field deprecated and points
    /// to `volume_24h_base`, `volume_24h_quote` and `volume_24h_settle`.
    ///
    /// none: as for [`volume_24h_btc`](Self::volume_24h_btc).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub volume_24h_usd: Option<Decimal>,
    /// A time in milliseconds since 1970-01-01 UTC.
    ///
    /// none: Gate's table of the ticker does not list the field. Its answers carried it on every
    /// ticker, with a value close to the time of the request (sourced 2026-12-22).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub cur_time: Option<u64>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the tickers of the contracts of the settlement currency of this view.
    ///
    /// - request: `GET /api/v4/futures/{settle}/tickers`, with the parameters of
    ///   [`GetFuturesTickers`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists the futures tickers.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. Gate answered a contract that it does not list with the label
    /// `CONTRACT_NOT_FOUND` (sourced 2026-10-28).
    pub async fn get_futures_tickers(
        &self,
        request: GetFuturesTickers,
    ) -> Result<Response<Vec<FuturesTicker>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::GetFuturesTickers;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt` without parameters, sourced
    /// 2026-10-28, trimmed to three of its 1065 tickers. They are `ROKU_USDT` with no trade in 24
    /// hours, `BTC_USDT` and `ASX_USDT` with a contract size of `0.1`.
    #[tokio::test]
    async fn the_recorded_answer_decodes_every_value_as_it_was_sent() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/futures/tickers__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793194352"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Usdt)
            .get_futures_tickers(GetFuturesTickers::new())
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/usdt/tickers"
        );
        assert_eq!(answer.rate_limits.requests_remain, Some(199));
        let tickers = answer.data;
        assert_eq!(tickers.len(), 3);

        let idle = &tickers[0];
        assert_eq!(idle.contract, "ROKU_USDT");
        assert_eq!(idle.volume_24h, Decimal::ZERO);
        assert_eq!(idle.high_24h, Decimal::ZERO);
        assert_eq!(idle.quanto_multiplier, Some(Decimal::new(1, 2)));

        let bitcoin = &tickers[1];
        assert_eq!(bitcoin.contract, "BTC_USDT");
        assert_eq!(bitcoin.last, Decimal::new(807_168, 1));
        assert_eq!(bitcoin.mark_price, Decimal::new(807_163, 1));
        assert_eq!(bitcoin.funding_rate, Decimal::new(48, 6));
        assert_eq!(bitcoin.volume_24h, Decimal::new(421_113_323, 0));
        assert_eq!(bitcoin.change_percentage, Decimal::new(95, 2));
        assert_eq!(bitcoin.change_price, Decimal::new(758, 0));
        assert_eq!(bitcoin.total_size, Decimal::new(557_463_008, 0));
        assert_eq!(bitcoin.highest_size, Decimal::new(97_208, 0));
        assert_eq!(bitcoin.lowest_ask, Decimal::new(807_165, 1));
        assert_eq!(bitcoin.quanto_multiplier, Some(Decimal::new(1, 4)));
        assert_eq!(bitcoin.change_utc0, None);
        assert_eq!(bitcoin.volume_24h_btc, None);

        assert_eq!(tickers[2].quanto_multiplier, Some(Decimal::new(1, 1)));
    }

    /// The answer of a live call for `btc` and `BTC_USD`, sourced 2026-10-28. It carries the two
    /// deprecated volumes that the answers for `usdt` lack, and a contract size of `0`. The test
    /// also pins that the setter sets the parameter `contract`.
    #[tokio::test]
    async fn the_btc_settled_answer_carries_the_deprecated_volumes() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/futures/tickers_btc_usd_btc_settle__2026-10-28.json"
            ),
            &[],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Btc)
            .get_futures_tickers(GetFuturesTickers::new().contract("BTC_USD"))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/btc/tickers?contract=BTC_USD"
        );
        let ticker = &answer.data[0];
        assert_eq!(ticker.contract, "BTC_USD");
        assert_eq!(ticker.volume_24h_btc, Some(Decimal::new(34, 0)));
        assert_eq!(ticker.volume_24h_usd, Some(Decimal::new(2_764_476, 0)));
        assert_eq!(ticker.quanto_multiplier, Some(Decimal::ZERO));
    }
}
