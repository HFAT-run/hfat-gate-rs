//! Changes a futures trail order: `POST /api/v4/futures/{settle}/autoorder/v1/trail/update`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Quantity, SignError, Transport};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::futures::enums::CreateTrailOrderPriceType;
use crate::futures::types::TrailOrderDetailResponse;
use crate::futures::{self, Futures, OrderSide};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::UpdateFuturesTrailOrder),
    Method::POST,
    "/api/v4/futures/{settle}/autoorder/v1/trail/update",
    AuthKind::Signed,
);

/// The change of [`Futures::update_futures_trail_order`].
///
/// [`new`](Self::new) takes the id, which Gate's table marks as required, and each setter changes
/// one value. A value that is not set is not sent, and Gate states for each value that leaving it
/// out leaves it unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateFuturesTrailOrder {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    activation_price: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_gte_str: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    price_type: Option<CreateTrailOrderPriceType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    price_offset: Option<String>,
}

impl UpdateFuturesTrailOrder {
    /// A change of the trail order `id`, the id that [`Futures::create_futures_trail_order`]
    /// returned.
    #[must_use]
    pub fn new(id: u64) -> Self {
        Self {
            body: Body {
                id,
                amount: None,
                activation_price: None,
                is_gte_str: None,
                price_type: None,
                price_offset: None,
            },
        }
    }

    /// Sets the size to `amount` contracts, sent positive on a buy and negative on a sell, because
    /// Gate has no side parameter.
    ///
    /// Gate states that `0` leaves the size unchanged, so a zero `amount` changes nothing.
    #[must_use]
    pub fn amount(mut self, order_side: OrderSide, amount: Quantity) -> Self {
        self.body.amount = Some(order_side.signed(amount));
        self
    }

    /// Sets the activation price, in the quote currency of the contract. Gate states that `0`
    /// triggers at once.
    #[must_use]
    pub fn activation_price(mut self, activation_price: Decimal) -> Self {
        self.body.activation_price = Some(activation_price);
        self
    }

    /// Sets the direction of the activation. Gate's text is "true: activate when market price >=
    /// activation price, false: <= activation price".
    ///
    /// Gate types `is_gte_str` as a string, so the client sends `"true"` or `"false"`.
    #[must_use]
    pub fn is_gte_str(mut self, is_gte: bool) -> Self {
        self.body.is_gte_str = Some(if is_gte { "true" } else { "false" });
        self
    }

    /// Sets the reference price that the activation compares.
    ///
    /// Gate's table adds `0` to the three prices and states that `0` leaves the value unchanged,
    /// as leaving the setter out does, so the setter takes the three prices only.
    #[must_use]
    pub fn price_type(mut self, price_type: CreateTrailOrderPriceType) -> Self {
        self.body.price_type = Some(price_type);
        self
    }

    /// Sets the callback. Gate's text is "Callback ratio or price distance, e.g., `0.1` or
    /// `0.1%`", and it states no unit. The client sends the text as it is.
    #[must_use]
    pub fn price_offset(mut self, price_offset: impl Into<String>) -> Self {
        self.body.price_offset = Some(price_offset.into());
        self
    }

    fn body_bytes(&self) -> Result<Bytes, Error> {
        serde_json::to_vec(&self.body)
            .map(Bytes::from)
            .map_err(|error| Error::Sign(SignError::new(error)))
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Changes one trail order of the settlement currency of this view, and returns it as Gate
    /// recorded it.
    ///
    /// - request: `POST /api/v4/futures/{settle}/autoorder/v1/trail/update`, with the parameters
    ///   of [`UpdateFuturesTrailOrder`] as a JSON body. `amount` and the activation price are sent
    ///   as JSON strings.
    /// - answer: the envelope is inferred, not recorded. Gate's document shows the answer as a
    ///   bare `{"order": {...}}` in its schema and as a bare order in its example. The stop route,
    ///   which Gate's document shows the same way, answered with the envelope
    ///   (sourced 2026-10-30), so the answer type is [`TrailOrderDetailResponse`]. A bare answer
    ///   is [`Error::Decode`](hfat_core::Error::Decode) with `acceptance_stated` `false`, because
    ///   nothing in it states the outcome.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   trail orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that updates a trail order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code): Gate
    ///   answered a `code` other than `0`. Gate states no meaning for any such code, so the
    ///   outcome is unknown. Read the order with [`Futures::get_futures_trail_order_detail`], or
    ///   its changes with [`Futures::get_futures_trail_order_change_log`], to learn whether the
    ///   change applied.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn update_futures_trail_order(
        &self,
        request: UpdateFuturesTrailOrder,
    ) -> Result<Response<TrailOrderDetailResponse>, Error> {
        let body = request.body_bytes()?;
        self.call_enveloped(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
