//! One contract of one settlement currency: `GET /api/v4/futures/{settle}/contracts/{contract}`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::Contract;
use crate::futures::{self, Futures};
use crate::query::{Query, path_segment};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesContract),
    Method::GET,
    "/api/v4/futures/{settle}/contracts/{contract}",
    AuthKind::Public,
);

/// The parameters of [`Futures::get_futures_contract`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetFuturesContract {
    contract: String,
}

impl GetFuturesContract {
    /// Asks for the contract `contract`, for example `BTC_USDT`.
    ///
    /// The client sends the name percent-encoded as one segment of the path.
    #[must_use]
    pub fn new(contract: impl Into<String>) -> Self {
        Self {
            contract: contract.into(),
        }
    }

    fn path<T: Transport<EndpointId>>(&self, view: &Futures<'_, T>) -> String {
        view.settle_path(&ENDPOINT)
            .replace("{contract}", &path_segment(&self.contract))
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns one contract of the settlement currency of this view, the same object as an element
    /// of [`Futures::list_futures_contracts`].
    ///
    /// - request: `GET /api/v4/futures/{settle}/contracts/{contract}`, with the contract of
    ///   [`GetFuturesContract`] in the path.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that queries a single contract.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. Gate answers a contract that it does not list with a label, for example
    /// `CONTRACT_NOT_FOUND`.
    pub async fn get_futures_contract(
        &self,
        request: GetFuturesContract,
    ) -> Result<Response<Contract>, Error> {
        self.call(&ENDPOINT, &request.path(self), Query::new())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::GetFuturesContract;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt` and `BTC_USDT`, sourced
    /// 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_into_exact_values() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/futures/contract_btc_usdt__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793192438"),
            ],
        ));
        let client = GateClient::new(transport);

        let answer = client
            .futures(Settle::Usdt)
            .get_futures_contract(GetFuturesContract::new("BTC_USDT"))
            .await
            .unwrap();

        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_192_438));
        let contract = answer.data;
        assert_eq!(contract.name, "BTC_USDT");
        assert_eq!(contract.quanto_multiplier, Decimal::new(1, 4));
        assert_eq!(contract.leverage_max, Decimal::new(200, 0));
        assert_eq!(contract.funding_next_apply, Decimal::new(1_793_203_200, 0));
        assert_eq!(contract.funding_offset, Some(Decimal::ZERO));
        assert_eq!(contract.short_users, Some(Decimal::new(13_236, 0)));
        assert_eq!(contract.orders_limit, 100);
        assert_eq!(contract.trade_id, 862_074_037);
        assert_eq!(contract.orderbook_id, 129_228_480_644);
        assert_eq!(contract.position_size, Decimal::new(283_422_380, 0));
        assert_eq!(contract.taker_fee_rate, Decimal::new(75, 5));
    }

    /// A contract name outside ASCII goes as UTF-8 percent-encoding, as a pair name does (sourced
    /// 2026-10-28). The body is not under test here.
    #[tokio::test]
    async fn a_contract_name_outside_ascii_is_sent_percent_encoded_in_the_path() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/futures/contract_btc_usdt__2026-10-28.json"),
            &[],
        ));
        let client = GateClient::new(transport.clone());

        client
            .futures(Settle::Usdt)
            .get_futures_contract(GetFuturesContract::new("币安人生_USDT"))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/usdt/contracts/%E5%B8%81%E5%AE%89%E4%BA%BA%E7%94%9F_USDT"
        );
    }
}
