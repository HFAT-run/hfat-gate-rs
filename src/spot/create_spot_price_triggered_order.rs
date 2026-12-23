//! Creates a spot price-triggered order: `POST /api/v4/spot/price_orders`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::lenient::option_whole_number_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Price, Quantity, SignError, Transport};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::query::Query;
use crate::spot::enums::{
    OrderType, PriceOrderAccount, PriceOrderTimeInForce, PriceTriggerRule, TradeSide,
};
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::CreateSpotPriceTriggeredOrder),
    Method::POST,
    "/api/v4/spot/price_orders",
    AuthKind::Signed,
);

/// The price-triggered order of [`Spot::create_spot_price_triggered_order`]: a currency pair, a
/// trigger, and the order that Gate places when the trigger fires.
///
/// The trigger is a [`CreateSpotPriceTrigger`] and the order is a [`CreateSpotPricePutOrder`], so
/// the parameters that Gate requires are arguments of their constructors, and a request without
/// one of them does not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateSpotPriceTriggeredOrder {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    trigger: TriggerBody,
    put: PutBody,
    market: String,
}

impl CreateSpotPriceTriggeredOrder {
    /// A price-triggered order on `market`, the currency pair written `BASE_QUOTE`, for example
    /// `BTC_USDT`.
    #[must_use]
    pub fn new(
        market: impl Into<String>,
        trigger: CreateSpotPriceTrigger,
        put: CreateSpotPricePutOrder,
    ) -> Self {
        Self {
            body: Body {
                trigger: trigger.body,
                put: put.body,
                market: market.into(),
            },
        }
    }

    fn body_bytes(&self) -> Result<Bytes, Error> {
        serde_json::to_vec(&self.body)
            .map(Bytes::from)
            .map_err(|error| Error::Sign(SignError::new(error)))
    }
}

/// The trigger of a [`CreateSpotPriceTriggeredOrder`]: Gate places the order when the market
/// price meets `rule` against `price`.
///
/// A parameter that is not set is not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateSpotPriceTrigger {
    body: TriggerBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct TriggerBody {
    price: Decimal,
    rule: PriceTriggerRule,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration: Option<u64>,
}

impl CreateSpotPriceTrigger {
    /// A trigger that fires when the market price meets `rule` against `price`, in the quote
    /// currency.
    #[must_use]
    pub fn new(price: Decimal, rule: PriceTriggerRule) -> Self {
        Self {
            body: TriggerBody {
                price,
                rule,
                expiration: None,
            },
        }
    }

    /// Sets the longest time that the trigger waits, in seconds. Gate cancels the price-triggered
    /// order when the time runs out.
    #[must_use]
    pub fn expiration(mut self, seconds: u64) -> Self {
        self.body.expiration = Some(seconds);
        self
    }
}

/// The order that a [`CreateSpotPriceTrigger`] places, Gate's `put`.
///
/// Gate requires the side, the price, the amount, the account and the time in force on every
/// order to place, so each constructor takes them. [`limit`](Self::limit) and
/// [`market`](Self::market) send `type`. [`raw`](Self::raw) sends none, and Gate's default type is
/// `limit`. A parameter that is not set is not sent.
///
/// Gate counts `amount` in the currency that is traded, for example `BTC` in `BTC_USDT`, for every
/// order to place. The amount and the price are [`Quantity`] and [`Price`], so a call that swaps
/// them does not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateSpotPricePutOrder {
    body: PutBody,
}

/// The `put` object, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct PutBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    r#type: Option<OrderType>,
    side: TradeSide,
    price: Decimal,
    amount: Decimal,
    account: PriceOrderAccount,
    time_in_force: PriceOrderTimeInForce,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_borrow: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_repay: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

impl CreateSpotPricePutOrder {
    /// A limit order that buys or sells `amount` at `price`, in the quote currency, with `type`
    /// `limit`.
    #[must_use]
    pub fn limit(
        side: TradeSide,
        amount: Quantity,
        price: Price,
        account: PriceOrderAccount,
        time_in_force: PriceOrderTimeInForce,
    ) -> Self {
        Self::raw(side, amount, price, account, time_in_force).r#type(OrderType::Limit)
    }

    /// A market order that buys or sells `amount`, with `type` `market`.
    ///
    /// Gate requires a price on every order to place, the market order included, and its text
    /// does not say how a market order uses it.
    #[must_use]
    pub fn market(
        side: TradeSide,
        amount: Quantity,
        price: Price,
        account: PriceOrderAccount,
        time_in_force: PriceOrderTimeInForce,
    ) -> Self {
        Self::raw(side, amount, price, account, time_in_force).r#type(OrderType::Market)
    }

    /// An order with only the parameters that Gate requires. It sends no `type`, and Gate's
    /// default type is `limit`.
    #[must_use]
    pub fn raw(
        side: TradeSide,
        amount: Quantity,
        price: Price,
        account: PriceOrderAccount,
        time_in_force: PriceOrderTimeInForce,
    ) -> Self {
        Self {
            body: PutBody {
                r#type: None,
                side,
                price: price.get(),
                amount: amount.get(),
                account,
                time_in_force,
                auto_borrow: None,
                auto_repay: None,
                text: None,
            },
        }
    }

    /// Sets the order type. Gate's default is `limit`.
    #[must_use]
    pub fn r#type(mut self, order_type: OrderType) -> Self {
        self.body.r#type = Some(order_type);
        self
    }

    /// Sets whether the order borrows automatically. Gate's default is off.
    #[must_use]
    pub fn auto_borrow(mut self, auto_borrow: bool) -> Self {
        self.body.auto_borrow = Some(auto_borrow);
        self
    }

    /// Sets whether the order repays the loan automatically. Gate's default is off.
    #[must_use]
    pub fn auto_repay(mut self, auto_repay: bool) -> Self {
        self.body.auto_repay = Some(auto_repay);
        self
    }

    /// Sets `text`, which Gate's text describes as the source of the order and for which it names
    /// `web`, `api` and `app`. Gate states no length rule for it on this route.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.body.text = Some(text.into());
        self
    }
}

/// The answer of [`Spot::create_spot_price_triggered_order`]: the id of the new price-triggered
/// order, in two forms.
///
/// verify: the field names are those of the response table of the operation that creates a
/// price-triggered order on the vendor's page <https://www.gate.com/docs/developers/apiv4/en/>, the
/// spot section. Gate marks neither as required, and its printed example carries only `id`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PriceTriggeredOrderId {
    /// The id of the price-triggered order, the `order_id` of
    /// [`GetSpotPriceTriggeredOrder`](crate::spot::GetSpotPriceTriggeredOrder) and of
    /// [`CancelSpotPriceTriggeredOrder`](crate::spot::CancelSpotPriceTriggeredOrder).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The same id as decimal text. Gate states that it avoids the loss of precision of a 64-bit
    /// integer in JavaScript.
    pub id_string: Option<String>,
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Creates a price-triggered order and returns its id. Gate places the order of `put` when
    /// the market price meets the trigger.
    ///
    /// - request: `POST /api/v4/spot/price_orders`, with the parameters of
    ///   [`CreateSpotPriceTriggeredOrder`] as a JSON body.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that creates a price-triggered order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the order can have
    ///   reached Gate. Gate documents no custom id for a price-triggered order, so after an
    ///   answer that says the outcome is unknown, list the open price-triggered orders of the
    ///   pair with [`Spot::list_spot_price_triggered_orders`] before sending it again.
    pub async fn create_spot_price_triggered_order(
        &self,
        request: CreateSpotPriceTriggeredOrder,
    ) -> Result<Response<PriceTriggeredOrderId>, Error> {
        let body = request.body_bytes()?;
        self.call_with_body(&ENDPOINT, ENDPOINT.path_template, Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
