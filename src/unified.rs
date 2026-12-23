//! The unified account section of Gate, at the spot host group, `https://api.gateio.ws` by default.
//!
//! [`GateClient::unified`] returns the view [`Unified`], and each endpoint of the unified account
//! section of Gate's documentation is a method of the view. Gate documents the section as one list
//! of operations without subsections, so the endpoint files sit directly in this module, and the
//! value sets of the fields are in [`enums`]. Every endpoint of this version is signed, so the
//! client needs credentials.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#unified-account>, the unified account section.

use hfat_core::bytes::Bytes;
use hfat_core::{ClockSync, Endpoint, SyncedClock, Transport};
use serde::de::DeserializeOwned;

use crate::query::Query;
use crate::{Error, GateClient, Response};

pub mod enums;
mod get_unified_accounts;
mod get_unified_mode;

pub use get_unified_accounts::{GetUnifiedAccounts, UnifiedAccount, UnifiedBalance};
pub use get_unified_mode::{UnifiedModeSet, UnifiedSettings};

/// Identifies one endpoint of the unified account section. It is the payload of [`crate::EndpointId::Unified`],
/// and that type's documentation says how a [`Transport`] matches it.
///
/// The enum is deliberately not `#[non_exhaustive]`. A release that adds an endpoint adds a
/// variant, which is a minor release while the crate is `0.x`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndpointId {
    /// `GET /api/v4/unified/accounts`, read by [`Unified::get_unified_accounts`]. It is signed.
    GetUnifiedAccounts,
    /// `GET /api/v4/unified/unified_mode`, read by [`Unified::get_unified_mode`]. It is signed.
    GetUnifiedMode,
}

/// The endpoints of the unified account section. Get it from [`GateClient::unified`].
///
/// The view borrows the client, so a call is `client.unified().sync_clock(&clock).await`.
pub struct Unified<'client, T: Transport<crate::EndpointId>> {
    client: &'client GateClient<T>,
}

impl<T: Transport<crate::EndpointId>> std::fmt::Debug for Unified<'_, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Unified").finish_non_exhaustive()
    }
}

impl<T: Transport<crate::EndpointId>> GateClient<T> {
    /// The unified account section of this client.
    #[must_use]
    pub fn unified(&self) -> Unified<'_, T> {
        Unified { client: self }
    }
}

impl<T: Transport<crate::EndpointId>> Unified<'_, T> {
    /// Reads the server time and applies the offset to the local clock to `clock`.
    ///
    /// Gate serves this section on the host of the spot group, and a signed request is checked
    /// against the clock of that host. The call needs no credentials.
    ///
    /// Pass the [`SyncedClock`] that the client was built with, and call this again from time to
    /// time, because a local clock drifts. A clock that has drifted draws the label
    /// [`Label::RequestExpired`](crate::Label::RequestExpired).
    ///
    /// - request: `GET /api/v4/spot/time`, no parameters, sent to the spot base URL.
    /// - security: none.
    ///
    /// # Errors
    ///
    /// - [`Error`]: the call for the server time failed, and the offset stays as it was.
    /// - [`Error::Decode`](hfat_core::Error::Decode): the server time is outside the range of
    ///   times that this platform represents.
    pub async fn sync_clock(&self, clock: &SyncedClock) -> Result<ClockSync, Error> {
        self.client.sync_clock_from_spot_time(clock).await
    }

    /// Sends a request without a body to the spot base URL. `path` is the path of the request with
    /// every parameter filled in.
    async fn call<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<crate::EndpointId>,
        path: &str,
        query: Query,
    ) -> Result<Response<R>, Error> {
        self.client
            .call(
                endpoint,
                self.client.spot_base_url(),
                path,
                query,
                Bytes::new(),
            )
            .await
    }
}
