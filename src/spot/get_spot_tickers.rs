//! The tickers of the spot market: `GET /api/v4/spot/tickers`.
//!
//! Gate serves the 24-hour statistics, the last price and the best bid and ask of a pair in this
//! one route, so the crate has one method for it.

use hfat_core::http::Method;
use hfat_core::lenient::{decimal_from_str_or_number, option_decimal_from_str_or_number};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::query::Query;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::GetSpotTickers),
    Method::GET,
    "/api/v4/spot/tickers",
    AuthKind::Public,
);

/// The parameters of [`Spot::get_spot_tickers`].
///
/// A parameter that is not set is not sent, and Gate applies its default. Without
/// [`currency_pair`](Self::currency_pair) Gate returns every pair.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetSpotTickers {
    currency_pair: Option<String>,
    timezone: Option<String>,
}

impl GetSpotTickers {
    /// Asks for the tickers of every pair.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the ticker of `currency_pair` only, written `BASE_QUOTE`, for example `BTC_USDT`.
    ///
    /// Gate sends [`Ticker::lowest_size`] and [`Ticker::highest_size`] only on such a request.
    #[must_use]
    pub fn currency_pair(mut self, currency_pair: impl Into<String>) -> Self {
        self.currency_pair = Some(currency_pair.into());
        self
    }

    /// Sets the time zone of the change of price. Gate documents the values `utc0`, `utc8` and
    /// `all` and states no default and no effect. The crate sends the text as it is.
    ///
    /// Gate's answers for `BTC_USDT` carried a different [`Ticker::change_percentage`] for `utc0`
    /// and for `utc8`. With `all` they also carried [`Ticker::change_utc0`] and
    /// [`Ticker::change_utc8`], equal to those two values, and a third value in
    /// `change_percentage` (sourced 2026-10-28).
    #[must_use]
    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency_pair", self.currency_pair.as_ref());
        query.push_option("timezone", self.timezone.as_ref());
        query
    }
}

/// The ticker of one currency pair, an element of the answer of [`Spot::get_spot_tickers`].
///
/// - unit: a price is in the quote currency, and `etf_pre_timestamp` is seconds since 1970-01-01
///   UTC.
///
/// verify: the field names are those of the response table of the ticker on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/>, the spot section. Gate marks the fields from
/// `currency_pair` to `low_24h` as required, and the recorded answers of the crate's tests carry
/// each of them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Ticker {
    /// The currency pair, written `BASE_QUOTE`.
    pub currency_pair: String,
    /// The last trading price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub last: Decimal,
    /// The lowest ask, the best price at which a seller offers.
    ///
    /// none: Gate sent an empty string, which reads as `None`. Gate's table does not say that the
    /// field can be empty. On a query of every pair, an untradable pair carried an empty string
    /// here and in [`highest_bid`](Self::highest_bid), and a query of that pair alone carried a
    /// price in both (sourced 2026-11-09).
    #[serde(deserialize_with = "option_decimal_from_str_or_number")]
    pub lowest_ask: Option<Decimal>,
    /// The amount of the base currency at the lowest ask.
    ///
    /// none: Gate states that the field is not available for a query of every pair, and is empty
    /// when there is no data. An empty string reads as `None`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub lowest_size: Option<Decimal>,
    /// The highest bid, the best price at which a buyer bids.
    ///
    /// none: as for [`lowest_ask`](Self::lowest_ask).
    #[serde(deserialize_with = "option_decimal_from_str_or_number")]
    pub highest_bid: Option<Decimal>,
    /// The amount of the base currency at the highest bid.
    ///
    /// none: as for [`lowest_size`](Self::lowest_size).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub highest_size: Option<Decimal>,
    /// The change of price over the last 24 hours.
    ///
    /// unit: percent, so `0.45` is 0.45 %. Its time zone follows [`GetSpotTickers::timezone`].
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub change_percentage: Decimal,
    /// The change of price in the time zone UTC+0.
    ///
    /// - unit: percent.
    /// - none: Gate's answers carried it only for the `timezone` value `all` (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub change_utc0: Option<Decimal>,
    /// The change of price in the time zone UTC+8.
    ///
    /// - unit: percent.
    /// - none: as for [`change_utc0`](Self::change_utc0).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub change_utc8: Option<Decimal>,
    /// The volume traded over the last 24 hours, in the base currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub base_volume: Decimal,
    /// The volume traded over the last 24 hours, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub quote_volume: Decimal,
    /// The highest price over the last 24 hours.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub high_24h: Decimal,
    /// The lowest price over the last 24 hours.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub low_24h: Decimal,
    /// The net value of a leveraged token.
    ///
    /// none: Gate sends the key only for the pair of a leveraged token.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub etf_net_value: Option<Decimal>,
    /// The net value of a leveraged token at the previous rebalancing.
    ///
    /// none: as for [`etf_net_value`](Self::etf_net_value). Gate also allows `null`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub etf_pre_net_value: Option<Decimal>,
    /// The time of the previous rebalancing of a leveraged token.
    ///
    /// none: as for [`etf_pre_net_value`](Self::etf_pre_net_value).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub etf_pre_timestamp: Option<u64>,
    /// The current leverage of a leveraged token.
    ///
    /// none: as for [`etf_pre_net_value`](Self::etf_pre_net_value).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub etf_leverage: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the ticker of every currency pair, or of one pair: its last price, its best bid and
    /// ask, and its statistics over the last 24 hours.
    ///
    /// - request: `GET /api/v4/spot/tickers`, with the parameters of [`GetSpotTickers`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that retrieves ticker information.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn get_spot_tickers(
        &self,
        request: GetSpotTickers,
    ) -> Result<Response<Vec<Ticker>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::GetSpotTickers;
    use crate::GateClient;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` without parameters, sourced
    /// 2026-10-28, trimmed to three of its 2183 pairs: a leveraged token with the four `etf_` keys,
    /// a pair name outside ASCII and `BTC_USDT`.
    #[tokio::test]
    async fn the_recorded_answer_of_every_pair_decodes_the_optional_keys_as_sent() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/spot/tickers__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793192431"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .spot()
            .get_spot_tickers(GetSpotTickers::new())
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/tickers"
        );
        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_192_431));
        let tickers = answer.data;
        assert_eq!(tickers.len(), 3);

        let leveraged = &tickers[0];
        assert_eq!(leveraged.currency_pair, "SUSHI3L_USDT");
        assert_eq!(leveraged.etf_net_value, Some(Decimal::new(36_786_392, 8)));
        assert_eq!(
            leveraged.etf_pre_net_value,
            Some(Decimal::new(36_184_355, 8))
        );
        assert_eq!(leveraged.etf_pre_timestamp, Some(1_793_030_400));
        assert_eq!(
            leveraged.etf_leverage,
            Some(Decimal::new(29_682_694_742_935_705, 16))
        );

        let bitcoin = &tickers[2];
        assert_eq!(bitcoin.last, Decimal::new(807_579, 1));
        assert_eq!(bitcoin.lowest_ask, Some(Decimal::new(80_758, 0)));
        assert_eq!(bitcoin.highest_bid, Some(Decimal::new(807_579, 1)));
        assert_eq!(bitcoin.change_percentage, Decimal::new(46, 2));
        assert_eq!(bitcoin.base_volume, Decimal::new(6_045_786_032, 6));
        assert_eq!(bitcoin.quote_volume, Decimal::new(4_888_115_802_127_065, 7));
        assert_eq!(bitcoin.high_24h, Decimal::new(818_209, 1));
        assert_eq!(bitcoin.low_24h, Decimal::new(798_886, 1));
        assert_eq!(bitcoin.lowest_size, None);
        assert_eq!(bitcoin.change_utc0, None);
        assert_eq!(bitcoin.etf_net_value, None);
    }

    /// The answer of a live call to `https://api.gateio.ws` for `BTC_USDT` with `timezone=all`,
    /// sourced 2026-10-28. It carries the sizes of the best bid and ask and the two changes by
    /// time zone.
    #[tokio::test]
    async fn the_recorded_answer_of_one_pair_decodes_the_sizes_and_the_changes_by_time_zone() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/spot/tickers_btc_usdt_timezone_all__2026-10-28.json"
            ),
            &[],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .spot()
            .get_spot_tickers(
                GetSpotTickers::new()
                    .currency_pair("BTC_USDT")
                    .timezone("all"),
            )
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/tickers?currency_pair=BTC_USDT&timezone=all"
        );
        let ticker = &answer.data[0];
        assert_eq!(ticker.lowest_size, Some(Decimal::new(2_936_108, 6)));
        assert_eq!(ticker.highest_size, Some(Decimal::new(3_571_465, 6)));
        assert_eq!(ticker.change_percentage, Decimal::new(54, 2));
        assert_eq!(ticker.change_utc0, Some(Decimal::new(-17, 2)));
        assert_eq!(ticker.change_utc8, Some(Decimal::new(26, 2)));
    }
}
