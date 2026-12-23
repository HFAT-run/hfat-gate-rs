//! The rebate information of the user: `GET /api/v4/rebate/user/info`.

use std::fmt;

use hfat_core::http::Method;
use hfat_core::lenient::option_whole_number_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use serde::de::value::{MapAccessDeserializer, SeqAccessDeserializer};
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::query::Query;
use crate::rebate::{self, Rebate};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Rebate(rebate::EndpointId::GetRebateUserInfo),
    Method::GET,
    "/api/v4/rebate/user/info",
    AuthKind::Signed,
);

/// The rebate information of the user, in the answer of [`Rebate::get_rebate_user_info`].
///
/// verify: the field names are those of the vendor's model `RebateUserInfo`, the response table of
/// the operation `rebateUserInfo` in the vendor's `OpenAPI` document
/// <https://github.com/gate/gateapi-go/blob/master/openapi.yaml>. Gate marks no field as
/// required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct RebateUserInfo {
    /// Gate's "My inviter's UID".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub invite_uid: Option<u64>,
}

/// The answer of [`Rebate::get_rebate_user_info`]: one [`RebateUserInfo`] object, or an array of
/// them.
///
/// Gate documents the route both ways. Its `OpenAPI` document gives the answer as `items` of
/// `RebateUserInfo`, which is the form of an array, and its example of the answer is one bare
/// object. The variant follows the JSON shape of the answer, so either form decodes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RebateUserInfoAnswer {
    /// The bare object of Gate's example.
    Object(RebateUserInfo),
    /// The array of Gate's `OpenAPI` schema. The crate keeps the array as Gate sent it and checks
    /// neither its length nor its order.
    Array(Vec<RebateUserInfo>),
}

impl RebateUserInfoAnswer {
    /// The objects of the answer: the one object of [`Object`](Self::Object), or every element of
    /// [`Array`](Self::Array).
    #[must_use]
    pub fn items(&self) -> &[RebateUserInfo] {
        match self {
            Self::Object(info) => std::slice::from_ref(info),
            Self::Array(infos) => infos,
        }
    }
}

impl<'de> Deserialize<'de> for RebateUserInfoAnswer {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(RebateUserInfoAnswerVisitor)
    }
}

struct RebateUserInfoAnswerVisitor;

impl<'de> Visitor<'de> for RebateUserInfoAnswerVisitor {
    type Value = RebateUserInfoAnswer;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a rebate information object or an array of them")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<RebateUserInfoAnswer, A::Error> {
        RebateUserInfo::deserialize(MapAccessDeserializer::new(map))
            .map(RebateUserInfoAnswer::Object)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, sequence: A) -> Result<RebateUserInfoAnswer, A::Error> {
        Vec::<RebateUserInfo>::deserialize(SeqAccessDeserializer::new(sequence))
            .map(RebateUserInfoAnswer::Array)
    }
}

impl<T: Transport<EndpointId>> Rebate<'_, T> {
    /// Returns the rebate information of the user, which holds the UID of the user's inviter.
    ///
    /// - request: `GET /api/v4/rebate/user/info`, no parameters.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule has no row that names
    ///   this route. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the rebate section, the
    ///   operation with which the user obtains rebate information.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_rebate_user_info(&self) -> Result<Response<RebateUserInfoAnswer>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, Query::new())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
