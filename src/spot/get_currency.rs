//! One currency of the spot market: `GET /api/v4/spot/currencies/{currency}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::{Query, path_segment};
use crate::spot::types::Currency;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::GetCurrency),
    Method::GET,
    "/api/v4/spot/currencies/{currency}",
    AuthKind::Public,
);

/// The parameters of [`Spot::get_currency`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCurrency {
    currency: String,
}

impl GetCurrency {
    /// Asks for the currency `currency`, written in upper case, for example `BTC` or `USDT`.
    ///
    /// The client sends the name percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(currency: impl Into<String>) -> Self {
        Self {
            currency: currency.into(),
        }
    }

    fn path(&self) -> String {
        ENDPOINT
            .path_template
            .replace("{currency}", &path_segment(&self.currency))
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns one currency of the spot market, the same object as an element of
    /// [`Spot::list_currencies`].
    ///
    /// - request: `GET /api/v4/spot/currencies/{currency}`, with the currency of [`GetCurrency`]
    ///   in the path.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that returns the details of one currency.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. Gate answers a currency that it does not know with a label, for example
    /// `INVALID_CURRENCY`.
    pub async fn get_currency(&self, request: GetCurrency) -> Result<Response<Currency>, Error> {
        self.call(&ENDPOINT, &request.path(), Query::new()).await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::GetCurrency;
    use crate::GateClient;
    use crate::spot::types::CurrencyChain;
    use crate::test_support::{Answer, MockTransport};

    const BTC: &str = include_str!("../../tests/fixtures/spot/currency_btc__2026-10-28.json");

    /// The answer of a live call to `https://api.gateio.ws`, sourced 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_values() {
        let transport = MockTransport::replying(Answer::json(
            BTC,
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793190110"),
            ],
        ));
        let client = GateClient::new(transport);

        let answer = client
            .spot()
            .get_currency(GetCurrency::new("BTC"))
            .await
            .unwrap();

        assert_eq!(answer.rate_limits.requests_remain, Some(199));
        let currency = answer.data;
        assert_eq!(currency.currency, "BTC");
        assert_eq!(currency.name.as_deref(), Some("Bitcoin"));
        assert!(!currency.delisted);
        assert_eq!(currency.withdraw_delayed, Some(false));
        assert_eq!(currency.fixed_rate, None);
        assert_eq!(currency.chain.as_deref(), Some("BTC"));
        assert_eq!(currency.total_supply.as_deref(), Some("21000000"));
        assert_eq!(
            currency.market_cap,
            Some(Decimal::new(16_391_184_246_064_001, 4))
        );
        assert_eq!(currency.category, Some(Vec::new()));
        let chains = currency.chains.unwrap();
        assert_eq!(chains.len(), 2);
        assert_eq!(
            chains[1],
            CurrencyChain {
                name: Some("BSC".to_owned()),
                addr: Some("0x7130d2a12b9bcbfae4f2634d864a1ee1ce3ead9c".to_owned()),
                withdraw_disabled: Some(false),
                withdraw_delayed: Some(false),
                deposit_disabled: Some(false),
            }
        );
        assert_eq!(chains[0].addr.as_deref(), Some(""));
    }

    /// A currency name outside ASCII goes as UTF-8 percent-encoding, as a pair name does (sourced
    /// 2026-10-28). The body is not under test here.
    #[tokio::test]
    async fn a_currency_name_outside_ascii_is_sent_percent_encoded_in_the_path() {
        let transport = MockTransport::replying(Answer::json(BTC, &[]));
        let client = GateClient::new(transport.clone());

        client
            .spot()
            .get_currency(GetCurrency::new("草根文化"))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/currencies/%E8%8D%89%E6%A0%B9%E6%96%87%E5%8C%96"
        );
    }
}
