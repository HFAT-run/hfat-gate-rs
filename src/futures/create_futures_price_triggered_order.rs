//! Creates a futures price-triggered order: `POST /api/v4/futures/{settle}/price_orders`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Price, Quantity, SignError, Transport};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::futures::enums::{
    AutoSize, CreatePriceOrderType, PositionMarginMode, PriceOrderTimeInForce,
    PriceTriggerPriceType, PriceTriggerRule, PriceTriggerStrategyType,
};
use crate::futures::types::FuturesPriceTriggeredOrder;
use crate::futures::{self, Futures, OrderSide};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::CreateFuturesPriceTriggeredOrder),
    Method::POST,
    "/api/v4/futures/{settle}/price_orders",
    AuthKind::Signed,
);

/// The price-triggered order of [`Futures::create_futures_price_triggered_order`]: a contract, a
/// trigger, and the order that Gate places when the trigger fires.
///
/// The trigger is a [`CreateFuturesPriceTrigger`] and the order is a
/// [`CreateFuturesInitialOrder`], so the parameters that Gate requires are arguments of their
/// constructors, and a request without one of them does not compile. A parameter that is not set
/// is not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateFuturesPriceTriggeredOrder {
    body: Body,
}

/// The JSON body, in the order of Gate's request table. The members that Gate fills itself are
/// not sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    initial: InitialBody,
    trigger: TriggerBody,
    #[serde(skip_serializing_if = "Option::is_none")]
    order_type: Option<CreatePriceOrderType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pos_margin_mode: Option<PositionMarginMode>,
}

/// The `initial` object: the contract, then the order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct InitialBody {
    contract: String,
    #[serde(flatten)]
    order: OrderBody,
}

impl CreateFuturesPriceTriggeredOrder {
    /// A price-triggered order on `contract`, written like `BTC_USDT`.
    #[must_use]
    pub fn new(
        contract: impl Into<String>,
        trigger: CreateFuturesPriceTrigger,
        initial: CreateFuturesInitialOrder,
    ) -> Self {
        Self {
            body: Body {
                initial: InitialBody {
                    contract: contract.into(),
                    order: initial.body,
                },
                trigger: trigger.body,
                order_type: None,
                pos_margin_mode: None,
            },
        }
    }

    /// Sets the kind of take-profit or stop-loss.
    #[must_use]
    pub fn order_type(mut self, order_type: CreatePriceOrderType) -> Self {
        self.body.order_type = Some(order_type);
        self
    }

    /// Sets the margin mode of the position. Gate states that the server returns it in the simple
    /// split position mode.
    #[must_use]
    pub fn pos_margin_mode(mut self, pos_margin_mode: PositionMarginMode) -> Self {
        self.body.pos_margin_mode = Some(pos_margin_mode);
        self
    }

    fn body_bytes(&self) -> Result<Bytes, Error> {
        serde_json::to_vec(&self.body)
            .map(Bytes::from)
            .map_err(|error| Error::Sign(SignError::new(error)))
    }
}

/// The trigger of a [`CreateFuturesPriceTriggeredOrder`]: Gate places the order when the
/// reference price meets `rule` against `price`.
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateFuturesPriceTrigger {
    body: TriggerBody,
}

/// The `trigger` object, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct TriggerBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    strategy_type: Option<PriceTriggerStrategyType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    price_type: Option<PriceTriggerPriceType>,
    price: Decimal,
    rule: PriceTriggerRule,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration: Option<u64>,
}

impl CreateFuturesPriceTrigger {
    /// A trigger that fires when the reference price meets `rule` against `price`, in the quote
    /// currency of the contract.
    #[must_use]
    pub fn new(price: Decimal, rule: PriceTriggerRule) -> Self {
        Self {
            body: TriggerBody {
                strategy_type: None,
                price_type: None,
                price,
                rule,
                expiration: None,
            },
        }
    }

    /// Sets the strategy of the trigger. Gate's text states "Currently only supports 0", which is
    /// [`PriceTriggerStrategyType::Price`].
    #[must_use]
    pub fn strategy_type(mut self, strategy_type: PriceTriggerStrategyType) -> Self {
        self.body.strategy_type = Some(strategy_type);
        self
    }

    /// Sets the reference price that the trigger compares: the latest trade price, the mark price
    /// or the index price.
    #[must_use]
    pub fn price_type(mut self, price_type: PriceTriggerPriceType) -> Self {
        self.body.price_type = Some(price_type);
        self
    }

    /// Sets the longest time that the trigger waits, in seconds. Gate cancels the price-triggered
    /// order when the time runs out.
    #[must_use]
    pub fn expiration(mut self, seconds: u64) -> Self {
        self.body.expiration = Some(seconds);
        self
    }
}

/// The order that a [`CreateFuturesPriceTrigger`] places, Gate's `initial`.
///
/// Each kind of order has a constructor: [`limit`](Self::limit), [`market`](Self::market), and
/// the full close of a position, [`close`](Self::close) in one-way mode and
/// [`close_long`](Self::close_long) and [`close_short`](Self::close_short) in hedge mode. A
/// parameter that is not set is not sent.
///
/// The size is a number of contracts. The constructors take an unsigned [`Quantity`] and an
/// [`OrderSide`], and send the quantity in `amount`, positive on a buy and negative on a sell.
/// Gate types `size` as a whole number and states that `amount` carries a decimal size and takes
/// precedence. Gate states that a full close sends `size` `0` with `close` or `auto_size`, so
/// only the close constructors send those, and they send no `amount`. The size and the price are
/// [`Quantity`] and [`Price`], so a call that swaps them does not compile.
///
/// Gate states that a market order, `price` `0`, supports only the time in force `ioc`. So
/// [`market`](Self::market) and the full closes send `ioc`, and only [`limit`](Self::limit) takes
/// a time in force.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateFuturesInitialOrder {
    body: OrderBody,
}

/// The members of `initial` after `contract`, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct OrderBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<Decimal>,
    price: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    close: Option<bool>,
    tif: PriceOrderTimeInForce,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reduce_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_size: Option<AutoSize>,
}

impl OrderBody {
    fn new(price: Decimal, tif: PriceOrderTimeInForce) -> Self {
        Self {
            size: None,
            amount: None,
            price,
            close: None,
            tif,
            text: None,
            reduce_only: None,
            auto_size: None,
        }
    }
}

impl CreateFuturesInitialOrder {
    /// A limit order that buys or sells `size` contracts at `price`, in the quote currency of the
    /// contract, with the time in force `tif`.
    ///
    /// Gate takes a fractional size only on a contract whose `enable_decimal` is set.
    #[must_use]
    pub fn limit(
        order_side: OrderSide,
        size: Quantity,
        price: Price,
        tif: PriceOrderTimeInForce,
    ) -> Self {
        let mut body = OrderBody::new(price.get(), tif);
        body.amount = Some(order_side.signed(size));
        Self { body }
    }

    /// A market order that buys or sells `size` contracts. It sends `price` `0` and `tif` `ioc`.
    #[must_use]
    pub fn market(order_side: OrderSide, size: Quantity) -> Self {
        Self::limit(
            order_side,
            size,
            Price::new(Decimal::ZERO),
            PriceOrderTimeInForce::Ioc,
        )
    }

    /// A market order that closes the whole position of an account in one-way mode.
    ///
    /// It sends `size` `0`, `price` `0`, `tif` `ioc` and `close` `true`. Gate states that a full
    /// close in one-way mode must set `close` to `true`.
    #[must_use]
    pub fn close() -> Self {
        let mut order = Self::full_close();
        order.body.close = Some(true);
        order
    }

    /// A market order that closes the whole long position of an account in hedge mode.
    ///
    /// It sends `size` `0`, `price` `0`, `tif` `ioc` and `auto_size` `close_long`. Gate states
    /// that a full close in hedge mode must set `auto_size`.
    #[must_use]
    pub fn close_long() -> Self {
        Self::dual_close(AutoSize::CloseLong)
    }

    /// A market order that closes the whole short position of an account in hedge mode.
    ///
    /// It sends `size` `0`, `price` `0`, `tif` `ioc` and `auto_size` `close_short`, as
    /// [`close_long`](Self::close_long) does for the long position.
    #[must_use]
    pub fn close_short() -> Self {
        Self::dual_close(AutoSize::CloseShort)
    }

    fn dual_close(auto_size: AutoSize) -> Self {
        let mut order = Self::full_close();
        order.body.auto_size = Some(auto_size);
        order
    }

    fn full_close() -> Self {
        let mut body = OrderBody::new(Decimal::ZERO, PriceOrderTimeInForce::Ioc);
        body.size = Some(0);
        Self { body }
    }

    /// Makes the order reduce only. Gate's text is "Set to true to ensure that the order will not
    /// open a new position, and is only used to close or reduce positions".
    #[must_use]
    pub fn reduce_only(mut self, reduce_only: bool) -> Self {
        self.body.reduce_only = Some(reduce_only);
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

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Creates a price-triggered order in the settlement currency of this view and returns it.
    /// Gate places the order of `initial` when the reference price meets the trigger.
    ///
    /// - request: `POST /api/v4/futures/{settle}/price_orders`, with the parameters of
    ///   [`CreateFuturesPriceTriggeredOrder`] as a JSON body. `amount` and the prices are sent as
    ///   JSON strings, and `strategy_type`, `price_type` and `rule` as JSON integers.
    /// - answer: a [`FuturesPriceTriggeredOrder`]. Its `id` is the `order_id` of
    ///   [`GetFuturesPriceTriggeredOrder`](crate::futures::GetFuturesPriceTriggeredOrder) and of
    ///   [`CancelFuturesPriceTriggeredOrder`](crate::futures::CancelFuturesPriceTriggeredOrder).
    ///   Gate documents HTTP 201 with only `id` and `id_string`. A recorded answer was HTTP 200
    ///   with the whole order, in which `position_mode` was empty where a later read of the same
    ///   order carried `dual` (sourced 2026-10-30). The type reads both answers, and a field that
    ///   the answer leaves out is `None`.
    /// - rate limit: Gate publishes no weight, and its frequency limit rule names no route of the
    ///   price-triggered orders. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that creates a price-triggered order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the order can have
    ///   reached Gate. Gate documents no custom id for a price-triggered order, so after an
    ///   answer that says the outcome is unknown, list the open price-triggered orders of the
    ///   contract with [`Futures::list_futures_price_triggered_orders`] before sending it again.
    pub async fn create_futures_price_triggered_order(
        &self,
        request: CreateFuturesPriceTriggeredOrder,
    ) -> Result<Response<FuturesPriceTriggeredOrder>, Error> {
        let body = request.body_bytes()?;
        self.call_with_body(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
