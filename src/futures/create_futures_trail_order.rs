//! Places a futures trail order: `POST /api/v4/futures/{settle}/autoorder/v1/trail/create`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::lenient::option_whole_number_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Quantity, SignError, Transport};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::futures::create_futures_order::check_text;
use crate::futures::enums::{CreateTrailOrderPriceType, PositionMarginMode, PositionMode};
use crate::futures::{self, Futures, OrderSide};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::CreateFuturesTrailOrder),
    Method::POST,
    "/api/v4/futures/{settle}/autoorder/v1/trail/create",
    AuthKind::Signed,
);

/// The trail order of [`Futures::create_futures_trail_order`].
///
/// [`new`](Self::new) takes the parameters that Gate marks as required, and the setters add the
/// optional ones. A parameter that is not set is not sent, and Gate applies its default.
///
/// `amount` is a number of contracts. The constructor takes an unsigned [`Quantity`] and an
/// [`OrderSide`], and sends the quantity positive on a buy and negative on a sell, because Gate
/// has no side parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateFuturesTrailOrder {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    contract: String,
    amount: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    activation_price: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_gte: Option<bool>,
    price_type: CreateTrailOrderPriceType,
    #[serde(skip_serializing_if = "Option::is_none")]
    price_offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reduce_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position_related: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pos_margin_mode: Option<PositionMarginMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position_mode: Option<PositionMode>,
}

impl CreateFuturesTrailOrder {
    /// A trail order that buys or sells `amount` contracts of `contract`.
    ///
    /// `contract` is written like `BTC_USDT`, and `price_type` is the reference price that the
    /// activation compares. Gate's `OpenAPI` document marks `contract`, `amount` and
    /// `price_type` as the required parameters.
    #[must_use]
    pub fn new(
        contract: impl Into<String>,
        order_side: OrderSide,
        amount: Quantity,
        price_type: CreateTrailOrderPriceType,
    ) -> Self {
        Self {
            body: Body {
                contract: contract.into(),
                amount: order_side.signed(amount),
                activation_price: None,
                is_gte: None,
                price_type,
                price_offset: None,
                reduce_only: None,
                position_related: None,
                text: None,
                pos_margin_mode: None,
                position_mode: None,
            },
        }
    }

    /// Sets the activation price, in the quote currency of the contract. Gate's default is `0`,
    /// and Gate states that `0` triggers at once.
    #[must_use]
    pub fn activation_price(mut self, activation_price: Decimal) -> Self {
        self.body.activation_price = Some(activation_price);
        self
    }

    /// Sets the direction of the activation. Gate's text is "true: activate when market price >=
    /// activation price, false: <= activation price".
    #[must_use]
    pub fn is_gte(mut self, is_gte: bool) -> Self {
        self.body.is_gte = Some(is_gte);
        self
    }

    /// Sets the callback. Gate's text is "Callback ratio or price distance, e.g., `0.1` or
    /// `0.1%`", and it states no unit. The client sends the text as it is.
    #[must_use]
    pub fn price_offset(mut self, price_offset: impl Into<String>) -> Self {
        self.body.price_offset = Some(price_offset.into());
        self
    }

    /// Makes the order reduce only. Gate's default is `false`.
    #[must_use]
    pub fn reduce_only(mut self, reduce_only: bool) -> Self {
        self.body.reduce_only = Some(reduce_only);
        self
    }

    /// Binds the order to the position. Gate's default is `false`.
    ///
    /// Gate states that `position_related` `true` requires `reduce_only` `true`, and Gate's
    /// default of `reduce_only` is `false`. So the client refuses a request with
    /// `position_related(true)` and without [`reduce_only(true)`](Self::reduce_only), and sends
    /// nothing.
    #[must_use]
    pub fn position_related(mut self, position_related: bool) -> Self {
        self.body.position_related = Some(position_related);
        self
    }

    /// Sets the custom id of the order, which Gate echoes in `text`. Gate's default is `apiv4`.
    ///
    /// Gate states the rules: a custom id starts with `t-`, holds at most 28 bytes after `t-`, and
    /// holds only numbers, letters, `_`, `-` and `.`. The client checks the length before it
    /// sends, and Gate checks the rest.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.body.text = Some(text.into());
        self
    }

    /// Sets the margin mode of the position.
    #[must_use]
    pub fn pos_margin_mode(mut self, pos_margin_mode: PositionMarginMode) -> Self {
        self.body.pos_margin_mode = Some(pos_margin_mode);
        self
    }

    /// Sets the position mode.
    #[must_use]
    pub fn position_mode(mut self, position_mode: PositionMode) -> Self {
        self.body.position_mode = Some(position_mode);
        self
    }

    /// Refuses `position_related` `true` without `reduce_only` `true`, the combination that Gate
    /// states it does not take.
    fn check_position_related(&self) -> Result<(), Error> {
        if self.body.position_related == Some(true) && self.body.reduce_only != Some(true) {
            return Err(Error::Unsupported {
                what: "`position_related` `true` without `reduce_only` `true`",
            });
        }
        Ok(())
    }

    fn body_bytes(&self) -> Result<Bytes, Error> {
        serde_json::to_vec(&self.body)
            .map(Bytes::from)
            .map_err(|error| Error::Sign(SignError::new(error)))
    }
}

/// The answer of [`Futures::create_futures_trail_order`]: Gate's envelope around the id of the
/// new order.
///
/// The client returns this type only when `code` is `0`, Gate's success. Any other code is
/// [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code).
///
/// verify: the field names are those of the model `CreateTrailOrderResponse` on the vendor's
/// page <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, the
/// operation that creates a trail order. No field but `code` is required, because Gate marks none
/// as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct CreateTrailOrderResponse {
    /// Gate's "Status code, 0 means success".
    pub code: i64,
    /// Gate's "Response message".
    pub message: Option<String>,
    /// The id of the new order.
    pub data: Option<CreateTrailOrderResult>,
    /// The time of the answer.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub timestamp: Option<u64>,
}

/// The `data` of a [`CreateTrailOrderResponse`].
///
/// verify: the field name is that of the model `CreateTrailOrderResult` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct CreateTrailOrderResult {
    /// The id of the new trail order, which
    /// [`GetFuturesTrailOrderDetail`](super::GetFuturesTrailOrderDetail) and
    /// [`StopFuturesTrailOrder`](super::StopFuturesTrailOrder) take. Gate types it as a string
    /// here and as an integer in the order, so it reads from both.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Places a futures trail order in the settlement currency of this view, and returns its id.
    ///
    /// - request: `POST /api/v4/futures/{settle}/autoorder/v1/trail/create`, with the parameters
    ///   of [`CreateFuturesTrailOrder`] as a JSON body. `amount` and the activation price are sent
    ///   as JSON strings.
    /// - answer: Gate's envelope, whose `code` states the outcome. Gate answers a refusal with
    ///   HTTP 200 and a `code` other than `0`.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   trail orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that creates a trail order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Limit`](hfat_core::Error::Limit): `text` holds more than 28 bytes after its `t-`
    ///   prefix, and nothing was sent.
    /// - [`Error::Unsupported`](hfat_core::Error::Unsupported): the request sets
    ///   `position_related` `true` without `reduce_only` `true`, and nothing was sent.
    /// - [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code): Gate
    ///   answered a `code` other than `0`. Gate states no meaning for any such code, so the
    ///   outcome is unknown. Read the orders with [`Futures::list_futures_trail_orders`] before
    ///   sending the order again.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the order can have
    ///   reached Gate.
    pub async fn create_futures_trail_order(
        &self,
        request: CreateFuturesTrailOrder,
    ) -> Result<Response<CreateTrailOrderResponse>, Error> {
        check_text(request.body.text.as_deref())?;
        request.check_position_related()?;
        let body = request.body_bytes()?;
        self.call_enveloped(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
