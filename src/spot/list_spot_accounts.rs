//! The balances of the spot account: `GET /api/v4/spot/accounts`.

use hfat_core::http::Method;
use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::query::Query;
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::ListSpotAccounts),
    Method::GET,
    "/api/v4/spot/accounts",
    AuthKind::Signed,
);

/// The parameters of [`Spot::list_spot_accounts`].
///
/// A parameter that is not set is not sent, and Gate returns every currency of the account.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListSpotAccounts {
    currency: Option<String>,
}

impl ListSpotAccounts {
    /// Asks for the balance of every currency of the spot account.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the balance of one currency only, for example `USDT`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency", self.currency.as_ref());
        query
    }
}

/// The balance of one currency of the spot account, an element of the answer of
/// [`Spot::list_spot_accounts`].
///
/// verify: the field names are those of the response table of the operation that lists the spot
/// accounts on the vendor's page <https://www.gate.com/docs/developers/apiv4/en/>, the spot
/// section. Gate marks `currency`, `available` and `locked` as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct SpotAccount {
    /// The currency, for example `USDT`.
    pub currency: String,
    /// The amount that the account can use.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub available: Decimal,
    /// The amount that open orders and pending withdrawals hold.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub locked: Decimal,
    /// Gate's version number of the balance.
    ///
    /// none: Gate marks the field optional, and recorded answers carried only `currency`,
    /// `available` and `locked` on every row (sourced 2026-08-18).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_id: Option<u64>,
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the balance of each currency of the spot account, or of the one currency that
    /// [`ListSpotAccounts::currency`] names.
    ///
    /// - request: `GET /api/v4/spot/accounts`, with the parameters of [`ListSpotAccounts`] in the
    ///   query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private spot endpoint, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that lists the spot accounts.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn list_spot_accounts(
        &self,
        request: ListSpotAccounts,
    ) -> Result<Response<Vec<SpotAccount>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests {
    use rust_decimal::Decimal;

    use super::ListSpotAccounts;
    use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
    use crate::test_support::{Answer, MockTransport};

    /// The answer is built from the response table of Gate's documentation, so its values are
    /// test data. The signed canary replaces it with a recorded answer.
    #[tokio::test]
    async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/spot/constructed/list_spot_accounts.json"),
            &[],
        ));

        let answer = signing_client(transport.clone())
            .spot()
            .list_spot_accounts(ListSpotAccounts::new().currency("USDT"))
            .await
            .unwrap();

        assert_signed_get(
            &transport.only_request(),
            "https://api.gateio.ws/api/v4/spot/accounts?currency=USDT",
            Signature::Masked,
        );
        let accounts = answer.data;
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].currency, "USDT");
        assert_eq!(accounts[0].available, Decimal::new(12_504_975, 4));
        assert_eq!(accounts[0].locked, Decimal::new(205, 1));
        assert_eq!(accounts[0].update_id, Some(17));
    }
}
