//! The changes that the user made to one futures trail order:
//! `GET /api/v4/futures/{settle}/autoorder/v1/trail/change_log`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::lenient::{
    option_decimal_from_str_or_number, option_whole_number_from_str_or_number,
};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::TrailOrderPriceType;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetFuturesTrailOrderChangeLog),
    Method::GET,
    "/api/v4/futures/{settle}/autoorder/v1/trail/change_log",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_futures_trail_order_change_log`].
///
/// A page parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetFuturesTrailOrderChangeLog {
    id: u64,
    page_num: Option<u32>,
    page_size: Option<u32>,
}

impl GetFuturesTrailOrderChangeLog {
    /// Asks for the changes of the trail order `id`, the id that
    /// [`Futures::create_futures_trail_order`] returned. Gate's table marks `id` as required and
    /// types it as an integer.
    #[must_use]
    pub fn new(id: u64) -> Self {
        Self {
            id,
            page_num: None,
            page_size: None,
        }
    }

    /// Sets the page, from 1. Gate's default is 1.
    #[must_use]
    pub fn page_num(mut self, page_num: u32) -> Self {
        self.page_num = Some(page_num);
        self
    }

    /// Sets the number of changes per page. Gate's default is 20.
    #[must_use]
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("id", self.id);
        query.push_option("page_num", self.page_num.as_ref());
        query.push_option("page_size", self.page_size.as_ref());
        query
    }
}

/// The answer of [`Futures::get_futures_trail_order_change_log`]: Gate's envelope around the
/// changes.
///
/// The client returns this type only when `code` is `0`, Gate's success. Any other code is
/// [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code).
///
/// verify: Gate's document shows the answer without the envelope, as the model
/// `TrailOrderChangeLogResponse`. The envelope is inferred from the list and the stop routes,
/// which Gate's document also shows bare and which answered with the envelope
/// (sourced 2026-10-30). Gate names no model for the envelope, so the name is the crate's. No
/// field but `code` is required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailOrderChangeLogAnswer {
    /// Gate's "Status code, 0 means success".
    pub code: i64,
    /// Gate's "Response message".
    pub message: Option<String>,
    /// The changes.
    pub data: Option<TrailOrderChangeLogResponse>,
    /// The time of the answer.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub timestamp: Option<u64>,
}

/// The `data` of a [`TrailOrderChangeLogAnswer`].
///
/// verify: the field name is that of the model `TrailOrderChangeLogResponse` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, the operation
/// that gets the modification records of a trail order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailOrderChangeLogResponse {
    /// The changes of the page.
    pub change_log: Option<Vec<TrailChangeLog>>,
}

/// One change of a trail order: the creation, or a change through
/// [`Futures::update_futures_trail_order`].
///
/// - unit: `amount` is a number of contracts, signed: positive buys and negative sells. A price is
///   in the quote currency of the contract.
///
/// verify: the field names are those of the model `TrailChangeLog` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section. Gate marks no
/// field as required, so every field is an `Option`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailChangeLog {
    /// The time of the change.
    ///
    /// - unit: Gate states none.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub updated_at: Option<u64>,
    /// The size in contracts, positive on a buy and negative on a sell.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub amount: Option<Decimal>,
    /// Gate's "true: activate when market price >= activation price, false: <= activation price".
    pub is_gte: Option<bool>,
    /// The activation price. Gate states that `0` means that the order is active at once.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub activation_price: Option<Decimal>,
    /// The reference price of the activation.
    pub price_type: Option<TrailOrderPriceType>,
    /// Gate's "Callback ratio or price distance, e.g., `0.1` or `0.1%`". Gate states no unit.
    /// It stays text, because the text can end with `%`.
    pub price_offset: Option<String>,
    /// Gate's "true - order creation, false - order modification".
    pub is_create: Option<bool>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the changes that the user made to one trail order of the settlement currency of
    /// this view, its creation included.
    ///
    /// - request: `GET /api/v4/futures/{settle}/autoorder/v1/trail/change_log`, with the
    ///   parameters of [`GetFuturesTrailOrderChangeLog`] in the query.
    /// - answer: the envelope is inferred, not recorded, as [`TrailOrderChangeLogAnswer`] says. A
    ///   bare answer is [`Error::Decode`](hfat_core::Error::Decode) with `acceptance_stated`
    ///   `false`.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   trail orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that gets the modification records of a trail order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code): Gate
    ///   answered a `code` other than `0`.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_futures_trail_order_change_log(
        &self,
        request: GetFuturesTrailOrderChangeLog,
    ) -> Result<Response<TrailOrderChangeLogAnswer>, Error> {
        self.call_enveloped(
            &ENDPOINT,
            &self.settle_path(&ENDPOINT),
            request.query(),
            Bytes::new(),
        )
        .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
