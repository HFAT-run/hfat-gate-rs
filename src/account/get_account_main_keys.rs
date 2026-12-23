//! The API keys of the main account: `GET /api/v4/account/main_keys`.

use std::fmt;

use hfat_core::http::Method;
use hfat_core::lenient::option_whole_number_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use serde::de::value::{MapAccessDeserializer, SeqAccessDeserializer};
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::account::enums::{KeyMode, KeyPermissionName, KeyState};
use crate::account::{self, Account};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Account(account::EndpointId::GetAccountMainKeys),
    Method::GET,
    "/api/v4/account/main_keys",
    AuthKind::Signed,
);

/// The information of one API key of the main account, in the answer of
/// [`Account::get_account_main_keys`].
///
/// `Debug` prints `key` and `ip_whitelist` as `<redacted>`, because the key and an IP allowlist are
/// key material. The fields hold the values as Gate sent them.
///
/// Gate's `OpenAPI` document and the example inside it disagree on three points, sourced 2026-10-29
/// from the document version 4.106.161:
///
/// - `key`: the schema types it as an object with `mode`, and the example prints a masked string.
///   [`AccountKeyInfoKey`] reads both.
/// - the time of the last update: the schema names it `updated_at`, and the example writes
///   `update_at`. The struct has a field for each spelling. An answer fills the one that it
///   carries.
/// - the times `created_at`, `updated_at` and `last_access`: the schema types them as text, and
///   the example prints numbers. Each field reads a number and a text of digits.
///
/// verify: the field names are those of the vendor's model `AccountKeyInfo`, the response table of
/// the operation `getAccountMainKeys` in the vendor's `OpenAPI` document
/// <https://github.com/gate/gateapi-go/blob/master/openapi.yaml>, and `update_at` is the spelling
/// of the example of that operation. Gate marks no field as required.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AccountKeyInfo {
    /// Gate's "API key status".
    pub state: Option<KeyState>,
    /// Gate's "User mode".
    pub mode: Option<KeyMode>,
    /// Gate's "API Key Remark".
    pub name: Option<String>,
    /// Gate's "Trading Pair Whitelist, Maximum 30 Pairs", for example `BTC_USD`.
    pub currency_pairs: Option<Vec<String>>,
    /// Gate's "User ID".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user_id: Option<u64>,
    /// Gate's "IP Whitelist".
    pub ip_whitelist: Option<Vec<String>>,
    /// The permissions of the key.
    pub perms: Option<Vec<KeyPermission>>,
    /// Gate's "API Key details".
    pub key: Option<AccountKeyInfoKey>,
    /// Gate's "Created time".
    ///
    /// - unit: Gate's table states none. The example prints ten-digit numbers, which are seconds
    ///   since 1970-01-01 UTC. `updated_at`, `update_at` and `last_access` have the same unit.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub created_at: Option<u64>,
    /// Gate's "Last Update Time", under the key that the schema names. The example of the route
    /// writes the key `update_at`, which is the next field.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub updated_at: Option<u64>,
    /// Gate's "Last Update Time", under the key that the example of the route writes. The schema
    /// names the key `updated_at`, which is the previous field.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_at: Option<u64>,
    /// Gate's "Last Access Time".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub last_access: Option<u64>,
}

impl fmt::Debug for AccountKeyInfo {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AccountKeyInfo")
            .field("state", &self.state)
            .field("mode", &self.mode)
            .field("name", &self.name)
            .field("currency_pairs", &self.currency_pairs)
            .field("user_id", &self.user_id)
            .field(
                "ip_whitelist",
                &self.ip_whitelist.as_ref().map(|_| Redacted),
            )
            .field("perms", &self.perms)
            .field("key", &self.key.as_ref().map(|_| Redacted))
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .field("update_at", &self.update_at)
            .field("last_access", &self.last_access)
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

/// One permission of an [`AccountKeyInfo`], an element of `perms`.
///
/// verify: the field names are those of the items of `perms` in the vendor's model
/// `AccountKeyInfo`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct KeyPermission {
    /// Gate's "Permission function name".
    pub name: Option<KeyPermissionName>,
    /// Gate's "Read Only".
    pub read_only: Option<bool>,
}

/// The `key` of an [`AccountKeyInfo`]: an object, or a masked string.
///
/// Gate's `OpenAPI` schema types `key` as an object with `mode`, and the example of the route
/// prints a masked string such as `"c5dcfbf1f3a7*****"`.
/// The variant follows the JSON type of the value, so either form decodes.
///
/// - sourced 2026-10-29 from the document version 4.106.161.
///
/// `Debug` prints the masked string as `<redacted>`, because the beginning of an API key is key
/// material. The string stays readable through [`Masked`](Self::Masked).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccountKeyInfoKey {
    /// The object of Gate's schema.
    Object(AccountKeyInfoKeyObject),
    /// The masked key of Gate's example, as Gate wrote it.
    Masked(String),
}

impl fmt::Debug for AccountKeyInfoKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Object(object) => formatter.debug_tuple("Object").field(object).finish(),
            Self::Masked(_) => formatter.debug_tuple("Masked").field(&Redacted).finish(),
        }
    }
}

impl<'de> Deserialize<'de> for AccountKeyInfoKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(AccountKeyInfoKeyVisitor)
    }
}

struct AccountKeyInfoKeyVisitor;

impl<'de> Visitor<'de> for AccountKeyInfoKeyVisitor {
    type Value = AccountKeyInfoKey;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an API key details object or a masked key string")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<AccountKeyInfoKey, A::Error> {
        AccountKeyInfoKeyObject::deserialize(MapAccessDeserializer::new(map))
            .map(AccountKeyInfoKey::Object)
    }

    fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<AccountKeyInfoKey, E> {
        Ok(AccountKeyInfoKey::Masked(text.to_owned()))
    }
}

/// The object form of the `key` of an [`AccountKeyInfo`].
///
/// verify: the field names are those of the object `key` in the vendor's model `AccountKeyInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AccountKeyInfoKeyObject {
    /// The mode of the API key. Gate's text: "Mode: 1 - Classic mode, 2 - Legacy unified mode".
    pub mode: Option<KeyMode>,
}

/// The answer of [`Account::get_account_main_keys`]: one [`AccountKeyInfo`], or an array of them.
///
/// Gate's `OpenAPI` schema gives the answer as one object, and the example of the answer is an
/// array of objects, which matches the summary "Query All Main Account Key Information".
/// The variant follows the JSON shape of the answer, so either form decodes.
///
/// - sourced 2026-10-29 from the document version 4.106.161.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[allow(
    clippy::large_enum_variant,
    reason = "the answer is decoded once and read in place, and a box would make every reader of the object form dereference it"
)]
pub enum AccountKeyInfoAnswer {
    /// The one object of Gate's schema.
    Object(AccountKeyInfo),
    /// The array of Gate's example. The crate keeps the array as Gate sent it and checks neither
    /// its length nor its order. Gate does not state which element is the key that signed the
    /// call.
    Array(Vec<AccountKeyInfo>),
}

impl AccountKeyInfoAnswer {
    /// The keys of the answer: the one key of [`Object`](Self::Object), or every element of
    /// [`Array`](Self::Array).
    #[must_use]
    pub fn items(&self) -> &[AccountKeyInfo] {
        match self {
            Self::Object(info) => std::slice::from_ref(info),
            Self::Array(infos) => infos,
        }
    }
}

impl<'de> Deserialize<'de> for AccountKeyInfoAnswer {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(AccountKeyInfoAnswerVisitor)
    }
}

struct AccountKeyInfoAnswerVisitor;

impl<'de> Visitor<'de> for AccountKeyInfoAnswerVisitor {
    type Value = AccountKeyInfoAnswer;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an API key information object or an array of them")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<AccountKeyInfoAnswer, A::Error> {
        AccountKeyInfo::deserialize(MapAccessDeserializer::new(map))
            .map(AccountKeyInfoAnswer::Object)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, sequence: A) -> Result<AccountKeyInfoAnswer, A::Error> {
        Vec::<AccountKeyInfo>::deserialize(SeqAccessDeserializer::new(sequence))
            .map(AccountKeyInfoAnswer::Array)
    }
}

impl<T: Transport<EndpointId>> Account<'_, T> {
    /// Returns the information of the API keys of the main account: the status, the mode, the
    /// remark, the permissions, the IP whitelist, the trading pair whitelist and the times of each
    /// key. Gate's title of the route is "Query All Main Account Key Information".
    ///
    /// - request: `GET /api/v4/account/main_keys`, no parameters.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule has no row that names
    ///   this route. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`. Gate does not state
    ///   whether a key that may only read can call this route.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the account section, the
    ///   operation "Query All Main Account Key Information".
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_account_main_keys(&self) -> Result<Response<AccountKeyInfoAnswer>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
