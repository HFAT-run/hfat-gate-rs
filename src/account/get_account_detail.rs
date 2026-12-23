//! The account information of the user: `GET /api/v4/account/detail`.

use std::fmt;

use hfat_core::http::Method;
use hfat_core::lenient::option_whole_number_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use serde::Deserialize;

use crate::account::enums::{CopyTradingRole, KeyMode};
use crate::account::{self, Account};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Account(account::EndpointId::GetAccountDetail),
    Method::GET,
    "/api/v4/account/detail",
    AuthKind::Signed,
);

/// The account information of the user, the answer of [`Account::get_account_detail`].
///
/// `Debug` prints `ip_whitelist` as `<redacted>`, because an IP allowlist is key material. The
/// field itself holds the addresses as Gate sent them.
///
/// verify: the field names are those of the vendor's model `AccountDetail`, the response table of
/// the operation `getAccountDetail` in the vendor's `OpenAPI` document
/// <https://github.com/gate/gateapi-go/blob/master/openapi.yaml>. Gate marks no field as
/// required. A live answer also carried `tier_expire_time` and `spot_copy_trading_role`
/// (sourced 2026-10-30), `is_v3_engine_user` (sourced 2026-11-17) and `uta_type`
/// (sourced 2026-12-23), which that document does not list.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AccountDetail {
    /// Gate's "IP Whitelist".
    pub ip_whitelist: Option<Vec<String>>,
    /// Gate's "Trading pair whitelist", for example `USDT_BTC`.
    pub currency_pairs: Option<Vec<String>>,
    /// Gate's "User ID".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user_id: Option<u64>,
    /// Gate's "User VIP level".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub tier: Option<u64>,
    /// A key that Gate's table of the account does not list. A live answer carried a JSON string
    /// in it beside `tier` (sourced 2026-10-30). Gate states neither its format nor its meaning,
    /// so the crate keeps the text.
    pub tier_expire_time: Option<String>,
    /// Gate's "API Key details".
    pub key: Option<AccountDetailKey>,
    /// The copy trading role of the user.
    pub copy_trading_role: Option<CopyTradingRole>,
    /// A key that Gate's table of the account does not list. A live answer carried a JSON number
    /// in it beside `copy_trading_role` (sourced 2026-10-30). Gate states no value set for it, so
    /// the crate does not read it as a [`CopyTradingRole`] and keeps the whole number.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub spot_copy_trading_role: Option<u64>,
    /// A key that Gate's table of the account does not list. A live answer carried a JSON boolean
    /// in it, `false` (sourced 2026-11-17). Gate states neither a meaning nor a value set for it,
    /// so the crate keeps the boolean and says nothing about what it means.
    pub is_v3_engine_user: Option<bool>,
    /// A key that the schema of the account in Gate's `OpenAPI` document does not state. A live
    /// answer carried the JSON string `3.0` in it (sourced 2026-12-23). The crate keeps the text.
    pub uta_type: Option<String>,
}

impl fmt::Debug for AccountDetail {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AccountDetail")
            .field(
                "ip_whitelist",
                &self.ip_whitelist.as_ref().map(|_| Redacted),
            )
            .field("currency_pairs", &self.currency_pairs)
            .field("user_id", &self.user_id)
            .field("tier", &self.tier)
            .field("tier_expire_time", &self.tier_expire_time)
            .field("key", &self.key)
            .field("copy_trading_role", &self.copy_trading_role)
            .field("spot_copy_trading_role", &self.spot_copy_trading_role)
            .field("is_v3_engine_user", &self.is_v3_engine_user)
            .field("uta_type", &self.uta_type)
            .finish()
    }
}

/// Prints `<redacted>` in place of a value.
struct Redacted;

impl fmt::Debug for Redacted {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("<redacted>")
    }
}

/// The API key details of an [`AccountDetail`], in `key`.
///
/// verify: the field names are those of the object `key` of the operation `getAccountDetail` in
/// the vendor's `OpenAPI` document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AccountDetailKey {
    /// The mode of the API key. Gate's text: "Mode: 1 - Classic mode, 2 - Legacy unified mode".
    pub mode: Option<KeyMode>,
}

impl<T: Transport<EndpointId>> Account<'_, T> {
    /// Returns the account information of the user: the user id, the VIP level, the copy trading
    /// role, the IP whitelist, the trading pair whitelist and the API key details.
    ///
    /// - request: `GET /api/v4/account/detail`, no parameters.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule has no row that names
    ///   this route. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the account section, the
    ///   operation that retrieves the user account information.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_account_detail(&self) -> Result<Response<AccountDetail>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
