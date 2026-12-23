//! Every currency of the spot market: `GET /api/v4/spot/currencies`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::Query;
use crate::spot::types::Currency;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListCurrencies),
    Method::GET,
    "/api/v4/spot/currencies",
    AuthKind::Public,
);

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns every currency that Gate knows on the spot market, with its deposit, withdrawal and
    /// trading status and its chains.
    ///
    /// The answer is large, about 2 MB as text (sourced 2026-10-28), so a program that needs one
    /// currency calls [`Spot::get_currency`].
    ///
    /// - request: `GET /api/v4/spot/currencies`, no parameters.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that lists all currencies.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn list_currencies(&self) -> Result<Response<Vec<Currency>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, Query::new())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use crate::GateClient;
    use crate::spot::enums::CurrencyCategory;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws`, sourced 2026-10-28, trimmed to 18 of
    /// its 5686 currencies. The 18 carry every key set and every value form that the full answer
    /// held: a delisted currency with two chains, a currency without `chain`, `total_supply` as `∞`
    /// and as a decimal, `market_cap` present and absent, a name outside ASCII and the
    /// categories that Gate lists and those that it does not.
    #[tokio::test]
    async fn the_recorded_answer_decodes_every_key_set_as_it_was_sent() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/spot/currencies__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793190106"),
            ],
        ));
        let client = GateClient::new(transport);

        let answer = client.spot().list_currencies().await.unwrap();

        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_190_106));
        let currencies = answer.data;
        assert_eq!(currencies.len(), 18);

        let delisted = currencies.iter().find(|c| c.currency == "BBQ").unwrap();
        assert!(delisted.delisted);
        assert!(delisted.trade_disabled);
        assert_eq!(delisted.chain.as_deref(), Some("TON"));
        let chains = delisted.chains.as_ref().unwrap();
        assert_eq!(chains.len(), 2);
        assert_eq!(chains[0].withdraw_disabled, Some(true));
        assert_eq!(chains[1].withdraw_disabled, Some(false));
        assert_eq!(delisted.fixed_rate, None);
        assert_eq!(delisted.category, Some(Vec::new()));

        let without_chain = currencies.iter().find(|c| c.currency == "BOE").unwrap();
        assert_eq!(without_chain.chain, None);
        assert_eq!(without_chain.chains, Some(Vec::new()));

        let limited = currencies.iter().find(|c| c.currency == "STRM").unwrap();
        assert_eq!(limited.total_supply.as_deref(), Some("3041407378.956867"));
        assert_eq!(
            limited.market_cap,
            Some(Decimal::new(16_365_191_833_448, 8))
        );

        let unlimited = currencies.iter().find(|c| c.currency == "CSCOON").unwrap();
        assert_eq!(unlimited.total_supply.as_deref(), Some("∞"));
        assert_eq!(
            unlimited.market_cap,
            Some(Decimal::new(27_981_273_780_496_945, 10))
        );

        let without_market_cap = currencies.iter().find(|c| c.currency == "GVZ").unwrap();
        assert_eq!(without_market_cap.total_supply.as_deref(), Some("∞"));
        assert_eq!(without_market_cap.market_cap, None);

        assert!(currencies.iter().any(|c| c.currency == "草根文化"));

        let category_of = |name: &str| {
            currencies
                .iter()
                .find(|c| c.currency == name)
                .unwrap()
                .category
                .clone()
                .unwrap()
        };
        assert_eq!(category_of("XU3O8"), [CurrencyCategory::Metals]);
        assert_eq!(category_of("GVZ"), [CurrencyCategory::Indices]);
        assert_eq!(category_of("GBPUSD"), [CurrencyCategory::Forex]);
        assert_eq!(category_of("BZ"), [CurrencyCategory::Commodities]);
        assert_eq!(
            category_of("MCDX"),
            [
                CurrencyCategory::Stocks,
                CurrencyCategory::Unknown("xstocks".to_owned())
            ]
        );
    }
}
