//! The account section of Gate, at the spot host group, `https://api.gateio.ws` by default.
//!
//! [`GateClient::account`] returns the view [`Account`], and each endpoint of the account section
//! of Gate's documentation is a method of the view. Gate documents the section as one list of
//! operations without subsections, so the endpoint files sit directly in this module, and the
//! value sets of the fields are in [`enums`]. Every endpoint of this version is signed, so the
//! client needs credentials.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the account section.

use hfat_core::bytes::Bytes;
use hfat_core::{ClockSync, Endpoint, SyncedClock, Transport};
use serde::de::DeserializeOwned;

use crate::query::Query;
use crate::{Error, GateClient, Response};

pub mod enums;
mod get_account_detail;
mod get_account_main_keys;

pub use get_account_detail::{AccountDetail, AccountDetailKey};
pub use get_account_main_keys::{
    AccountKeyInfo, AccountKeyInfoAnswer, AccountKeyInfoKey, AccountKeyInfoKeyObject, KeyPermission,
};

/// Identifies one endpoint of the account section. It is the payload of [`crate::EndpointId::Account`],
/// and that type's documentation says how a [`Transport`] matches it.
///
/// The enum is deliberately not `#[non_exhaustive]`. A release that adds an endpoint adds a
/// variant, which is a minor release while the crate is `0.x`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndpointId {
    /// `GET /api/v4/account/detail`, read by [`Account::get_account_detail`]. It is signed.
    GetAccountDetail,
    /// `GET /api/v4/account/main_keys`, read by [`Account::get_account_main_keys`]. It is signed.
    GetAccountMainKeys,
}

/// The endpoints of the account section. Get it from [`GateClient::account`].
///
/// The view borrows the client, so a call is `client.account().sync_clock(&clock).await`.
pub struct Account<'client, T: Transport<crate::EndpointId>> {
    client: &'client GateClient<T>,
}

impl<T: Transport<crate::EndpointId>> std::fmt::Debug for Account<'_, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Account").finish_non_exhaustive()
    }
}

impl<T: Transport<crate::EndpointId>> GateClient<T> {
    /// The account section of this client.
    #[must_use]
    pub fn account(&self) -> Account<'_, T> {
        Account { client: self }
    }
}

impl<T: Transport<crate::EndpointId>> Account<'_, T> {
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
