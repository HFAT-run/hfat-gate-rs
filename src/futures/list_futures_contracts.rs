//! Every contract of one settlement currency: `GET /api/v4/futures/{settle}/contracts`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};

use crate::futures::types::Contract;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::ListFuturesContracts),
    Method::GET,
    "/api/v4/futures/{settle}/contracts",
    AuthKind::Public,
);

/// The parameters of [`Futures::list_futures_contracts`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListFuturesContracts {
    limit: Option<u32>,
    offset: Option<u32>,
}

impl ListFuturesContracts {
    /// Asks for the contracts with Gate's defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the largest number of contracts in one answer. Gate documents 1 as the minimum and
    /// 1000 as the maximum.
    ///
    /// Gate documents a default of 100. Its answers without `limit` carried every contract, 1065 of
    /// them for `usdt` (sourced 2026-10-28).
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

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the contracts of the settlement currency of this view, with their sizes, their
    /// leverage window, their funding settings and their fee rates.
    ///
    /// - request: `GET /api/v4/futures/{settle}/contracts`, with the parameters of
    ///   [`ListFuturesContracts`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists all futures contracts.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn list_futures_contracts(
        &self,
        request: ListFuturesContracts,
    ) -> Result<Response<Vec<Contract>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::ListFuturesContracts;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::futures::enums::{ContractCategory, ContractStatus, ContractType, MarkType};
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt` without parameters, sourced
    /// 2026-10-28, trimmed to seven of its 1065 contracts. The seven carry the rarest value forms of
    /// the full answer: a voucher leverage, a market order maximum of `0`, a stock contract, a
    /// disabled bonus, a pre-market contract and decimal sizes.
    #[tokio::test]
    async fn the_recorded_answer_decodes_every_value_form_as_it_was_sent() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/futures/contracts_usdt__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793192435"),
            ],
        ));
        let client = GateClient::builder(transport.clone())
            .futures_base_url("https://futures.example")
            .build();

        let answer = client
            .futures(Settle::Usdt)
            .list_futures_contracts(ListFuturesContracts::new())
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://futures.example/api/v4/futures/usdt/contracts"
        );
        assert_eq!(answer.rate_limits.requests_remain, Some(199));
        let contracts = answer.data;
        assert_eq!(contracts.len(), 7);

        let with_voucher = &contracts[0];
        assert_eq!(with_voucher.name, "4_USDT");
        assert_eq!(with_voucher.voucher_leverage, Some(Decimal::new(2, 0)));
        assert_eq!(with_voucher.contract_type, Some(ContractCategory::Empty));
        assert_eq!(with_voucher.funding_interval, 14_400);

        let stock = &contracts[1];
        assert_eq!(stock.contract_type, Some(ContractCategory::Stocks));
        assert_eq!(stock.launch_time, Some(1_782_885_600));
        assert_eq!(stock.create_time, Some(Decimal::new(1_782_879_321, 0)));

        assert_eq!(contracts[2].market_order_size_max, Some(Decimal::ZERO));
        assert_eq!(contracts[3].enable_bonus, Some(false));
        assert_eq!(contracts[4].is_pre_market, Some(true));

        let ether = &contracts[6];
        assert_eq!(ether.name, "ETH_USDT");
        assert_eq!(ether.r#type, ContractType::Direct);
        assert_eq!(ether.mark_type, MarkType::Index);
        assert_eq!(ether.status, ContractStatus::Trading);
        assert_eq!(ether.enable_decimal, Some(true));
        assert_eq!(ether.order_size_min, Decimal::new(1, 1));
        assert_eq!(ether.trade_size, Some(Decimal::new(1_869_861_335_607, 1)));
        assert_eq!(ether.maker_fee_rate, Decimal::new(-1, 4));
        assert_eq!(ether.delisting_time, None);
    }

    /// Each setter sets its own parameter, the parameters go in the order of Gate's table, and the
    /// view writes its settlement currency into the path.
    #[tokio::test]
    async fn every_parameter_and_the_settlement_currency_are_sent() {
        let transport = MockTransport::replying(Answer::json("[]", &[]));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Btc)
            .list_futures_contracts(ListFuturesContracts::new().limit(2).offset(4))
            .await
            .unwrap();

        assert_eq!(answer.data, []);
        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/btc/contracts?limit=2&offset=4"
        );
    }
}
