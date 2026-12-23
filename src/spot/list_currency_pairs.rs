//! Every currency pair of the spot market: `GET /api/v4/spot/currency_pairs`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::query::Query;
use crate::spot::types::CurrencyPair;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListCurrencyPairs),
    Method::GET,
    "/api/v4/spot/currency_pairs",
    AuthKind::Public,
);

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns every currency pair that Gate lists on the spot market, with its minimum and
    /// maximum amounts, its precision and its trading status.
    ///
    /// - request: `GET /api/v4/spot/currency_pairs`, no parameters.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that lists all currency pairs.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn list_currency_pairs(&self) -> Result<Response<Vec<CurrencyPair>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, Query::new())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use crate::GateClient;
    use crate::spot::enums::TradeStatus;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws`, sourced 2026-10-28, trimmed to six of
    /// its 2183 pairs. The six carry every optional key and every value form that the full answer
    /// held: a scheduled removal, a maximum base amount, a non-empty `trade_quotes`, an
    /// `untradable` pair, a pair name outside ASCII and a market order maximum of `0`.
    #[tokio::test]
    async fn the_recorded_answer_decodes_every_optional_key_as_it_was_sent() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/spot/currency_pairs__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793187299"),
            ],
        ));
        let client = GateClient::new(transport);

        let answer = client.spot().list_currency_pairs().await.unwrap();

        assert_eq!(answer.rate_limits.requests_remain, Some(199));
        let pairs = answer.data;
        assert_eq!(pairs.len(), 6);

        let scheduled_for_removal = &pairs[0];
        assert_eq!(scheduled_for_removal.id, "WAG_USDT");
        assert_eq!(scheduled_for_removal.delisting_time, Some(1_794_366_000));
        assert!(scheduled_for_removal.st_tag);
        assert_eq!(scheduled_for_removal.max_base_amount, None);

        let untradable = &pairs[2];
        assert_eq!(untradable.trade_status, TradeStatus::Untradable);
        assert_eq!(untradable.max_base_amount, Some(Decimal::new(5_000_000, 0)));
        assert_eq!(untradable.delisting_time, None);

        let bitcoin = &pairs[3];
        assert_eq!(bitcoin.id, "BTC_USDT");
        assert_eq!(bitcoin.min_base_amount, Decimal::new(1, 6));
        assert_eq!(bitcoin.amount_precision, 6);
        assert_eq!(bitcoin.precision, 1);
        assert_eq!(bitcoin.trade_quotes, Some(Vec::new()));

        let unified = &pairs[4];
        assert_eq!(
            unified.trade_quotes,
            Some(vec![
                "RLUSD".to_owned(),
                "USD".to_owned(),
                "USD1".to_owned(),
                "USDC".to_owned()
            ])
        );

        let no_market_order_limit = &pairs[5];
        assert_eq!(
            no_market_order_limit.market_order_max_stock,
            Some(Decimal::ZERO)
        );
    }
}
