//! The fee rates of the futures contracts: `GET /api/v4/futures/{settle}/fee`.

use std::collections::BTreeMap;

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesFees),
    Method::GET,
    "/api/v4/futures/{settle}/fee",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_futures_fees`].
///
/// A parameter that is not set is not sent, and Gate then answers the rates of every contract.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetFuturesFees {
    contract: Option<String>,
}

impl GetFuturesFees {
    /// Asks for the rates of every contract of the settlement currency.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the rates of one contract, for example `BTC_USDT`.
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

/// The fee rates of one contract, a value of the answer of [`Futures::get_futures_fees`].
///
/// Gate writes each rate as decimal text. A rate can be negative: Gate's futures fee schedule
/// gives the maker a negative rate, which is a rebate.
///
/// verify: the field names are the two names of the values of the answer map in the response
/// table of the operation that queries the futures fee rates on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>. Gate marks neither as required.
/// `rpi_maker_fee` is not in that table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesFee {
    /// The taker fee rate of the contract.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub taker_fee: Option<Decimal>,
    /// The maker fee rate of the contract.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub maker_fee: Option<Decimal>,
    /// A key that Gate's table of this route does not list. A live answer carried decimal text in
    /// it (sourced 2026-10-30). Gate states no meaning for it on this route.
    ///
    /// none: a text that is empty reads as `None`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub rpi_maker_fee: Option<Decimal>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the fee rates of the account for the contracts of the settlement currency of this
    /// view, keyed by the name of the contract, for example `BTC_USDT`.
    ///
    /// Gate states the rates of the account per contract. It does not state which of them a given
    /// fill is charged. A contract that is not a key is a contract that Gate did not report.
    ///
    /// - request: `GET /api/v4/futures/{settle}/fee`, with the parameters of [`GetFuturesFees`]
    ///   in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that queries the futures fee rates.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_futures_fees(
        &self,
        request: GetFuturesFees,
    ) -> Result<Response<BTreeMap<String, FuturesFee>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
