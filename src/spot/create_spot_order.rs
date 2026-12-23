//! Places a spot order: `POST /api/v4/spot/orders`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Price, Quantity, SignError, Transport};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::query::Query;
use crate::spot::enums::{ActionMode, OrderAccount, OrderType, StpAct, TimeInForce, TradeSide};
use crate::spot::types::{Order, OrderStopPrices};
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::CreateSpotOrder),
    Method::POST,
    "/api/v4/spot/orders",
    AuthKind::Signed,
);

/// The longest `text` that Gate accepts after its `t-` prefix.
///
/// - unit: bytes.
const TEXT_LIMIT_WITHOUT_PREFIX: usize = 28;

/// The order of [`Spot::create_spot_order`].
///
/// Each order type of Gate has a constructor with the parameters that the type needs:
/// [`limit`](Self::limit), [`market_buy`](Self::market_buy) and [`market_sell`](Self::market_sell).
/// [`raw`](Self::raw) takes only the three parameters that every order needs, and the setters add
/// any other, so a combination that this release does not know can still be sent. A parameter that
/// is not set is not sent, and Gate applies its default.
///
/// The amounts are [`Quantity`] and [`Price`], so a call that swaps the amount and the price does
/// not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateSpotOrder {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    currency_pair: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    trade_quote: Option<String>,
    side: TradeSide,
    amount: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    price: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    r#type: Option<OrderType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    account: Option<OrderAccount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_in_force: Option<TimeInForce>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stp_act: Option<StpAct>,
    #[serde(skip_serializing_if = "Option::is_none")]
    iceberg: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_borrow: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_repay: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop_profit: Option<OrderStopPrices>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop_loss: Option<OrderStopPrices>,
    #[serde(skip_serializing_if = "Option::is_none")]
    slippage: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    action_mode: Option<ActionMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    use_earn: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rpi_taker_access: Option<bool>,
}

impl CreateSpotOrder {
    /// A limit order that buys or sells `amount` of the base currency of `currency_pair` at
    /// `price`, with `type` `limit`.
    ///
    /// `currency_pair` is written `BASE_QUOTE`, for example `BTC_USDT`. `price` is in the quote
    /// currency. Gate's default time in force is `gtc`, and [`time_in_force`](Self::time_in_force)
    /// sets another.
    #[must_use]
    pub fn limit(
        currency_pair: impl Into<String>,
        side: TradeSide,
        amount: Quantity,
        price: Price,
    ) -> Self {
        Self::raw(currency_pair, side, amount)
            .r#type(OrderType::Limit)
            .price(price)
    }

    /// A market order that buys with `amount` of the quote currency of `currency_pair`, with
    /// `type` `market` and no price.
    ///
    /// Gate states that a market buy counts `amount` in the quote currency, for example `USDT` in
    /// `BTC_USDT`, and that a market order supports only the time in force `ioc` and `fok`. Gate's
    /// default time in force is `gtc`, so the constructor takes it.
    #[must_use]
    pub fn market_buy(
        currency_pair: impl Into<String>,
        amount: Quantity,
        time_in_force: TimeInForce,
    ) -> Self {
        Self::raw(currency_pair, TradeSide::Buy, amount)
            .r#type(OrderType::Market)
            .time_in_force(time_in_force)
    }

    /// A market order that sells `amount` of the base currency of `currency_pair`, with `type`
    /// `market` and no price.
    ///
    /// Gate states that a market sell counts `amount` in the base currency, for example `BTC` in
    /// `BTC_USDT`, and that a market order supports only the time in force `ioc` and `fok`. Gate's
    /// default time in force is `gtc`, so the constructor takes it.
    #[must_use]
    pub fn market_sell(
        currency_pair: impl Into<String>,
        amount: Quantity,
        time_in_force: TimeInForce,
    ) -> Self {
        Self::raw(currency_pair, TradeSide::Sell, amount)
            .r#type(OrderType::Market)
            .time_in_force(time_in_force)
    }

    /// An order with only the three parameters that Gate requires on every order. It sends no
    /// `type`, and Gate's default type is `limit`.
    ///
    /// Gate states that `amount` is in the base currency on a limit order and on a market sell,
    /// and in the quote currency on a market buy.
    #[must_use]
    pub fn raw(currency_pair: impl Into<String>, side: TradeSide, amount: Quantity) -> Self {
        Self {
            body: Body {
                currency_pair: currency_pair.into(),
                trade_quote: None,
                side,
                amount: amount.get(),
                price: None,
                r#type: None,
                account: None,
                time_in_force: None,
                text: None,
                stp_act: None,
                iceberg: None,
                auto_borrow: None,
                auto_repay: None,
                stop_profit: None,
                stop_loss: None,
                slippage: None,
                action_mode: None,
                use_earn: None,
                rpi_taker_access: None,
            },
        }
    }

    /// Sets the price, in the quote currency. Gate requires it on a limit order and takes none on
    /// a market order.
    #[must_use]
    pub fn price(mut self, price: Price) -> Self {
        self.body.price = Some(price.get());
        self
    }

    /// Sets the order type. Gate's default is `limit`.
    #[must_use]
    pub fn r#type(mut self, order_type: OrderType) -> Self {
        self.body.r#type = Some(order_type);
        self
    }

    /// Names the account that the order draws on.
    #[must_use]
    pub fn account(mut self, account: OrderAccount) -> Self {
        self.body.account = Some(account);
        self
    }

    /// Sets the time in force. Gate's default is `gtc`, and a market order supports only `ioc` and
    /// `fok`.
    #[must_use]
    pub fn time_in_force(mut self, time_in_force: TimeInForce) -> Self {
        self.body.time_in_force = Some(time_in_force);
        self
    }

    /// Sets the custom id of the order, which Gate echoes in `text` and which finds an open order
    /// in place of its id.
    ///
    /// Gate states the rules: the text starts with `t-`, holds at most 28 bytes after `t-`, and
    /// holds only `0-9`, `A-Z`, `a-z`, `_`, `-` and `.`. The client checks the length before it
    /// sends, and Gate checks the rest.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.body.text = Some(text.into());
        self
    }

    /// Sets the self-trade prevention action, `cn`, `co` or `cb`. Gate states that an account
    /// outside every self-trade prevention group gets an error when it sends this parameter.
    #[must_use]
    pub fn stp_act(mut self, stp_act: StpAct) -> Self {
        self.body.stp_act = Some(stp_act);
        self
    }

    /// Sets the amount that an iceberg order displays, in the unit of the order amount. Gate does
    /// not support hiding the whole amount.
    #[must_use]
    pub fn iceberg(mut self, iceberg: Quantity) -> Self {
        self.body.iceberg = Some(iceberg.get());
        self
    }

    /// Lets a margin or cross margin order borrow the amount that the balance lacks.
    #[must_use]
    pub fn auto_borrow(mut self, auto_borrow: bool) -> Self {
        self.body.auto_borrow = Some(auto_borrow);
        self
    }

    /// Lets a cross margin order repay the loan that its automatic borrowing made. Gate's default
    /// is off.
    #[must_use]
    pub fn auto_repay(mut self, auto_repay: bool) -> Self {
        self.body.auto_repay = Some(auto_repay);
        self
    }

    /// Sets the take profit of a limit order.
    #[must_use]
    pub fn stop_profit(mut self, stop_profit: OrderStopPrices) -> Self {
        self.body.stop_profit = Some(stop_profit);
        self
    }

    /// Sets the stop loss of a limit order.
    #[must_use]
    pub fn stop_loss(mut self, stop_loss: OrderStopPrices) -> Self {
        self.body.stop_loss = Some(stop_loss);
        self
    }

    /// Sets the largest slippage of a market order, as a fraction of the latest price when the
    /// order is placed. `0.03` is 3 %.
    #[must_use]
    pub fn slippage(mut self, slippage: Decimal) -> Self {
        self.body.slippage = Some(slippage);
        self
    }

    /// Sets how much of the order the answer carries. Gate's default is `FULL`, and `ACK` returns
    /// only the key fields of the order.
    #[must_use]
    pub fn action_mode(mut self, action_mode: ActionMode) -> Self {
        self.body.action_mode = Some(action_mode);
        self
    }

    /// Sets whether Gate redeems Simple Earn funds to place the order. Gate's text: "Redeem Simple
    /// Earn funds when placing an order". The field is optional and nullable in Gate's schema, and
    /// Gate's changelog adds it in API version 4.106.168 (sourced 2026-10-28).
    ///
    /// Gate does not publish what an order without this parameter does, so the client sends the
    /// parameter only when this setter is called.
    #[must_use]
    pub fn use_earn(mut self, use_earn: bool) -> Self {
        self.body.use_earn = Some(use_earn);
        self
    }

    /// Sets the quote currency of the trade. Gate's text is "Actual quote currency used for the
    /// trade; can be specified only in a unified market".
    #[must_use]
    pub fn trade_quote(mut self, trade_quote: impl Into<String>) -> Self {
        self.body.trade_quote = Some(trade_quote.into());
        self
    }

    /// Sets "Whether to request RPI taker eligibility for this order through Speed Bump". Gate's
    /// default is `false`, which keeps the existing behaviour of the order. With `true` the order
    /// accepts a wait that the platform sets, initially 20 ms. Gate states that this "is not total
    /// request latency and does not guarantee a fill".
    ///
    /// Gate states that only an order whose effective time in force is `ioc` or `fok` is
    /// supported, that the time in force of an order without one is `ioc` for a market order and
    /// `gtc` for a limit order, that the latter cannot use `true`, and that the parameter is for
    /// single orders only. The client does not check these rules.
    #[must_use]
    pub fn rpi_taker_access(mut self, rpi_taker_access: bool) -> Self {
        self.body.rpi_taker_access = Some(rpi_taker_access);
        self
    }

    /// The length check of `text`, the one documented hard limit of the body.
    ///
    /// The part after a leading `t-` is counted, and the whole text when it lacks the prefix,
    /// which Gate then refuses on its own rule.
    fn check_text(&self) -> Result<(), Error> {
        let Some(text) = &self.body.text else {
            return Ok(());
        };
        let without_prefix = text.strip_prefix("t-").unwrap_or(text);
        if without_prefix.len() > TEXT_LIMIT_WITHOUT_PREFIX {
            return Err(Error::Limit {
                field: "text",
                limit: TEXT_LIMIT_WITHOUT_PREFIX,
                actual: without_prefix.len(),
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

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Places a spot order and returns it as Gate recorded it, with the fills that happened at
    /// placement.
    ///
    /// - request: `POST /api/v4/spot/orders`, with the parameters of [`CreateSpotOrder`] as a JSON
    ///   body.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 10 requests per
    ///   second per account and market for placement, batch placement and amendment together, and
    ///   a separate rule lowers the limit of an account whose fill ratio is low.
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that creates an order.
    ///
    /// # Errors
    ///
    /// - [`Error::Limit`](hfat_core::Error::Limit): `text` holds more than 28 bytes after its `t-`
    ///   prefix, and nothing was sent.
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the order can have
    ///   reached Gate. After an answer that says it is unknown, such as the label
    ///   [`DuplicateRequest`](crate::Label::DuplicateRequest), query the order by its `text`
    ///   before sending it again.
    pub async fn create_spot_order(
        &self,
        request: CreateSpotOrder,
    ) -> Result<Response<Order>, Error> {
        request.check_text()?;
        let body = request.body_bytes()?;
        self.call_with_body(&ENDPOINT, ENDPOINT.path_template, Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
