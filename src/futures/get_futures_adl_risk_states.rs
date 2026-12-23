//! The auto-deleveraging risk states of the contracts: `GET /api/v4/futures/{settle}/adl_risk_states`.

use std::collections::BTreeMap;

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};
use serde::Deserialize;

use crate::futures::enums::AdlRiskState;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesAdlRiskStates),
    Method::GET,
    "/api/v4/futures/{settle}/adl_risk_states",
    AuthKind::Public,
);

/// The answer of [`Futures::get_futures_adl_risk_states`]: the state of every contract of one
/// settlement currency.
///
/// verify: the field names are those of the response of the operation `listFuturesADLRiskStates` in
/// the vendor's `OpenAPI` document <https://github.com/gate/gateapi-go/blob/master/openapi.yaml>.
/// Gate marks `settle` and `states` as required, and the recorded answer of the crate's tests
/// carries both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AdlRiskStates {
    /// The settlement currency, for example `usdt`.
    pub settle: String,
    /// The state of each contract, keyed by the name of the contract, for example `BTC_USDT`.
    pub states: BTreeMap<String, ContractAdlRiskState>,
}

/// The auto-deleveraging risk state of one contract, a value of [`AdlRiskStates::states`].
///
/// - unit: `calculated_at_ms` is milliseconds since 1970-01-01 UTC.
///
/// verify: the field names are those of the entries of `states` in the vendor's `OpenAPI`
/// document, which marks both as required. The recorded answer of the crate's tests carries both
/// on every entry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct ContractAdlRiskState {
    /// The state of the contract.
    pub state: AdlRiskState,
    /// The time at which Gate calculated the state.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub calculated_at_ms: u64,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the auto-deleveraging risk state of every contract of the settlement currency of
    /// this view.
    ///
    /// The state belongs to the contract. It says nothing about the auto-deleveraging rank of the
    /// account of the caller.
    ///
    /// - request: `GET /api/v4/futures/{settle}/adl_risk_states`, with no parameter.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none. The vendor's `OpenAPI` document declares the operation public.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists the market-level ADL risk states.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate.
    pub async fn get_futures_adl_risk_states(&self) -> Result<Response<AdlRiskStates>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new())
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::ContractAdlRiskState;
    use crate::GateClient;
    use crate::futures::Settle;
    use crate::futures::enums::AdlRiskState;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` for `usdt`, sourced 2026-10-28. It is
    /// whole and not trimmed, because the answer is a map and not an array. Every one of its 1065
    /// contracts was in the state `normal`.
    #[tokio::test]
    async fn the_recorded_answer_decodes_every_contract_of_the_map() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/futures/adl_risk_states__2026-10-28.json"),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793194355"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .futures(Settle::Usdt)
            .get_futures_adl_risk_states()
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/futures/usdt/adl_risk_states"
        );
        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_194_355));
        assert_eq!(answer.data.settle, "usdt");
        assert_eq!(answer.data.states.len(), 1065);
        assert_eq!(
            answer.data.states["BTC_USDT"],
            ContractAdlRiskState {
                state: AdlRiskState::Normal,
                calculated_at_ms: 1_793_194_355_388,
            }
        );
    }
}
