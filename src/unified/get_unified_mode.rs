//! The mode of the unified account: `GET /api/v4/unified/unified_mode`.

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};
use serde::Deserialize;

use crate::query::Query;
use crate::unified::enums::UnifiedMode;
use crate::unified::{self, Unified};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Unified(unified::EndpointId::GetUnifiedMode),
    Method::GET,
    "/api/v4/unified/unified_mode",
    AuthKind::Signed,
);

/// The mode of the account and its switches, the answer of [`Unified::get_unified_mode`].
///
/// verify: the field names are those of the vendor's model `UnifiedModeSet`, the response table
/// of the operation that queries the mode of the unified account on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#unified-account>. Gate marks `mode` as
/// required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct UnifiedModeSet {
    /// The mode of the account. A classic account answers with [`UnifiedMode::Classic`].
    pub mode: UnifiedMode,
    /// The switches of the unified account.
    pub settings: Option<UnifiedSettings>,
}

/// The switches of the unified account, in [`UnifiedModeSet::settings`].
///
/// verify: the field names are those of `settings` in the response table of the same operation,
/// which marks none of them as required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct UnifiedSettings {
    /// Gate's "USDT futures switch". Gate states that in cross-currency margin mode it can only
    /// be enabled and cannot be disabled.
    pub usdt_futures: Option<bool>,
    /// Gate's "Spot hedging switch".
    pub spot_hedge: Option<bool>,
    /// Gate's "Earn switch": in cross-currency margin mode, whether Earn funds serve as margin.
    pub use_funding: Option<bool>,
    /// Gate's "Options switch". Gate states that in cross-currency margin mode it can only be
    /// enabled and cannot be disabled.
    pub options: Option<bool>,
}

impl<T: Transport<EndpointId>> Unified<'_, T> {
    /// Returns the mode of the account: classic, or one of the three margin modes of the unified
    /// account, with the switches of the unified account.
    ///
    /// - request: `GET /api/v4/unified/unified_mode`, no parameters.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 150 requests per
    ///   10 seconds per account on each private endpoint that no other row names, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#unified-account>, the
    ///   operation that queries the mode of the unified account.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_unified_mode(&self) -> Result<Response<UnifiedModeSet>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests {
    use crate::test_support::signed::signing_client;
    use crate::test_support::{Answer, MockTransport};
    use crate::unified::enums::UnifiedMode;

    /// The answer is built from the response table of Gate's documentation, so its values are
    /// test data. The signed canary replaces it with a recorded answer. The request has no
    /// parameter, so the specification check and the canary coverage check own its method, its
    /// path and its authentication.
    #[tokio::test]
    async fn the_answer_decodes_into_exact_values() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/unified/constructed/get_unified_mode.json"),
            &[],
        ));

        let answer = signing_client(transport)
            .unified()
            .get_unified_mode()
            .await
            .unwrap();

        let mode = answer.data;
        assert_eq!(mode.mode, UnifiedMode::SingleCurrency);
        let settings = mode.settings.unwrap();
        assert_eq!(settings.usdt_futures, Some(true));
        assert_eq!(settings.spot_hedge, Some(false));
    }
}
