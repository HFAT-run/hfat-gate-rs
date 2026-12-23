//! One currency pair of the spot market: `GET /api/v4/spot/currency_pairs/{currency_pair}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::{Query, path_segment};
use crate::spot::types::CurrencyPair;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::GetCurrencyPair),
    Method::GET,
    "/api/v4/spot/currency_pairs/{currency_pair}",
    AuthKind::Public,
);

/// The parameters of [`Spot::get_currency_pair`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCurrencyPair {
    currency_pair: String,
}

impl GetCurrencyPair {
    /// Asks for the currency pair `currency_pair`, written `BASE_QUOTE`, for example `BTC_USDT`.
    ///
    /// The client sends the name percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(currency_pair: impl Into<String>) -> Self {
        Self {
            currency_pair: currency_pair.into(),
        }
    }

    fn path(&self) -> String {
        ENDPOINT
            .path_template
            .replace("{currency_pair}", &path_segment(&self.currency_pair))
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns one currency pair of the spot market, the same object as an element of
    /// [`Spot::list_currency_pairs`].
    ///
    /// - request: `GET /api/v4/spot/currency_pairs/{currency_pair}`, with the pair of
    ///   [`GetCurrencyPair`] in the path.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that returns the details of one currency pair.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. Gate answers a pair that it does not list with a label, for example
    /// `INVALID_CURRENCY`.
    pub async fn get_currency_pair(
        &self,
        request: GetCurrencyPair,
    ) -> Result<Response<CurrencyPair>, Error> {
        self.call(&ENDPOINT, &request.path(), Query::new()).await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::GetCurrencyPair;
    use crate::GateClient;
    use crate::spot::enums::{CurrencyPairType, TradeStatus};
    use crate::test_support::{Answer, MockTransport};

    const BTC_USDT: &str =
        include_str!("../../tests/fixtures/spot/currency_pair_btc_usdt__2026-10-28.json");

    /// The answer of a live call to `https://api.gateio.ws`, sourced 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_values() {
        let transport = MockTransport::replying(Answer::json(
            BTC_USDT,
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793187302"),
            ],
        ));
        let client = GateClient::new(transport);

        let answer = client
            .spot()
            .get_currency_pair(GetCurrencyPair::new("BTC_USDT"))
            .await
            .unwrap();

        assert_eq!(answer.rate_limits.limit, Some(200));
        let pair = answer.data;
        assert_eq!(pair.id, "BTC_USDT");
        assert_eq!(pair.fee, Decimal::new(2, 1));
        assert_eq!(pair.max_base_amount, Some(Decimal::new(100, 0)));
        assert_eq!(pair.trade_status, TradeStatus::Tradable);
        assert_eq!(pair.r#type, CurrencyPairType::Normal);
        assert_eq!(pair.sell_start, 0);
        assert_eq!(pair.slippage, Decimal::new(3, 2));
        assert_eq!(pair.market_order_max_stock, Some(Decimal::new(61, 0)));
    }

    /// A pair name outside ASCII goes as UTF-8 percent-encoding, the form that Gate answered with
    /// the pair (sourced 2026-10-28). The body is not under test here.
    #[tokio::test]
    async fn a_pair_name_outside_ascii_is_sent_percent_encoded_in_the_path() {
        let transport = MockTransport::replying(Answer::json(BTC_USDT, &[]));
        let client = GateClient::new(transport.clone());

        client
            .spot()
            .get_currency_pair(GetCurrencyPair::new("牛来_USDT"))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/currency_pairs/%E7%89%9B%E6%9D%A5_USDT"
        );
    }
}
