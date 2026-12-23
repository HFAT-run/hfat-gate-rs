//! Places a futures order: `POST /api/v4/futures/{settle}/orders`.

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Price, Quantity, SignError, Transport};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::futures::enums::{ActionMode, AutoSize, PositionMarginMode, StpAct, TimeInForce};
use crate::futures::types::FuturesOrder;
use crate::futures::{self, Futures};
use crate::query::Query;
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::CreateFuturesOrder),
    Method::POST,
    "/api/v4/futures/{settle}/orders",
    AuthKind::Signed,
);

/// The longest `text` that Gate accepts after its `t-` prefix.
///
/// - unit: bytes.
const TEXT_LIMIT_WITHOUT_PREFIX: usize = 28;

/// The length check of the custom id `text` of a futures order and of a trail order, the one
/// documented hard limit of their bodies.
///
/// The part after a leading `t-` is counted, and the whole text when it lacks the prefix, which
/// Gate then refuses on its own rule.
pub(super) fn check_text(text: Option<&str>) -> Result<(), Error> {
    let Some(text) = text else {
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

/// Whether a futures order buys or sells.
///
/// Gate's futures order has no side parameter. The sign of `size` carries the side: positive buys
/// and negative sells. A [`CreateFuturesOrder`] and a
/// [`CreateFuturesInitialOrder`](super::CreateFuturesInitialOrder) take the side and an unsigned
/// [`Quantity`] and write the signed size themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderSide {
    /// Buys: `size` is positive.
    Buy,
    /// Sells: `size` is negative, and `0` for a zero quantity.
    Sell,
}

impl OrderSide {
    /// `size` with the sign of this side. A sell of a zero quantity is `0`.
    ///
    /// why: the negation of a zero `Decimal` sets its sign bit, and the body would send `-0`.
    pub(super) fn signed(self, size: Quantity) -> Decimal {
        let size = size.get();
        match self {
            Self::Sell if !size.is_zero() => -size,
            Self::Buy | Self::Sell => size,
        }
    }
}

/// The order of [`Futures::create_futures_order`].
///
/// Each kind of order that Gate documents has a constructor: [`limit`](Self::limit),
/// [`market`](Self::market), and the full close of a position, [`close`](Self::close) in one-way
/// mode and [`close_long`](Self::close_long) and [`close_short`](Self::close_short) in hedge mode.
/// The setters add the optional parameters. A parameter that is not set is not sent, and Gate
/// applies its default.
///
/// `size` is a number of contracts. The constructors take an unsigned [`Quantity`] and an
/// [`OrderSide`], and send the quantity positive on a buy and negative on a sell. Gate states
/// that a full close sends `size` `0` with `close` or `auto_size`, so only the close constructors
/// send those two parameters, and they always send `size` `0`. The amounts are [`Quantity`] and
/// [`Price`], so a call that swaps the size and the price does not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateFuturesOrder {
    body: Body,
}

/// The JSON body, in the order of Gate's request table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Body {
    contract: String,
    size: Decimal,
    price: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    tif: Option<TimeInForce>,
    #[serde(skip_serializing_if = "Option::is_none")]
    iceberg: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    close: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reduce_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_size: Option<AutoSize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stp_act: Option<StpAct>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pid: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    market_order_slip_ratio: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pos_margin_mode: Option<PositionMarginMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    action_mode: Option<ActionMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tpsl_tp_trigger_price: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tpsl_sl_trigger_price: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tpsl_tp_bbo_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tpsl_sl_bbo_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rpi_taker_access: Option<bool>,
}

impl Body {
    fn new(contract: String, size: Decimal, price: Decimal) -> Self {
        Self {
            contract,
            size,
            price,
            tif: None,
            iceberg: None,
            close: None,
            reduce_only: None,
            text: None,
            auto_size: None,
            stp_act: None,
            pid: None,
            market_order_slip_ratio: None,
            pos_margin_mode: None,
            action_mode: None,
            tpsl_tp_trigger_price: None,
            tpsl_sl_trigger_price: None,
            tpsl_tp_bbo_type: None,
            tpsl_sl_bbo_type: None,
            rpi_taker_access: None,
        }
    }
}

impl CreateFuturesOrder {
    /// A limit order that buys or sells `size` contracts of `contract` at `price`.
    ///
    /// `contract` is written like `BTC_USDT`. `size` is a number of contracts, and Gate takes a
    /// fraction only on a contract whose `enable_decimal` is set. `price` is in the quote currency
    /// of the contract. Gate's default time in force is `gtc`, and [`tif`](Self::tif) sets another.
    #[must_use]
    pub fn limit(
        contract: impl Into<String>,
        order_side: OrderSide,
        size: Quantity,
        price: Price,
    ) -> Self {
        Self {
            body: Body::new(contract.into(), order_side.signed(size), price.get()),
        }
    }

    /// A market order that buys or sells `size` contracts of `contract`.
    ///
    /// Gate states that a price of `0` with the time in force `ioc` is a market order, so the
    /// order sends `price` `0` and `tif` `ioc`.
    #[must_use]
    pub fn market(contract: impl Into<String>, order_side: OrderSide, size: Quantity) -> Self {
        Self::limit(contract, order_side, size, Price::new(Decimal::ZERO)).tif(TimeInForce::Ioc)
    }

    /// A market order that closes the whole position in `contract` of an account in one-way mode.
    ///
    /// The order sends `size` `0`, `price` `0`, `tif` `ioc` and `close` `true`, as Gate's example
    /// of a full close in single mode does. Gate states that `close` closes the position with
    /// `size` set to `0`.
    #[must_use]
    pub fn close(contract: impl Into<String>) -> Self {
        let mut order = Self::full_close(contract);
        order.body.close = Some(true);
        order
    }

    /// A market order that closes the whole long position in `contract` of an account in hedge
    /// mode.
    ///
    /// The order sends `size` `0`, `price` `0`, `tif` `ioc`, `auto_size` `close_long` and
    /// `reduce_only` `true`, as Gate's example of a full close in dual mode does. Gate states that
    /// `auto_size` needs `size` set to `0`.
    #[must_use]
    pub fn close_long(contract: impl Into<String>) -> Self {
        Self::dual_close(contract, AutoSize::CloseLong)
    }

    /// A market order that closes the whole short position in `contract` of an account in hedge
    /// mode.
    ///
    /// The order sends `size` `0`, `price` `0`, `tif` `ioc`, `auto_size` `close_short` and
    /// `reduce_only` `true`, as [`close_long`](Self::close_long) does for the long position.
    #[must_use]
    pub fn close_short(contract: impl Into<String>) -> Self {
        Self::dual_close(contract, AutoSize::CloseShort)
    }

    fn dual_close(contract: impl Into<String>, auto_size: AutoSize) -> Self {
        let mut order = Self::full_close(contract);
        order.body.auto_size = Some(auto_size);
        order.body.reduce_only = Some(true);
        order
    }

    fn full_close(contract: impl Into<String>) -> Self {
        let mut order = Self {
            body: Body::new(contract.into(), Decimal::ZERO, Decimal::ZERO),
        };
        order.body.tif = Some(TimeInForce::Ioc);
        order
    }

    /// Sets the time in force. Gate's default is `gtc`. A market order is `ioc`, so another time
    /// in force on a market order or a close makes it an order at the price `0`.
    #[must_use]
    pub fn tif(mut self, tif: TimeInForce) -> Self {
        self.body.tif = Some(tif);
        self
    }

    /// Sets the size that an iceberg order displays, in contracts. Gate states that the hidden
    /// part is charged the taker fee.
    #[must_use]
    pub fn iceberg(mut self, iceberg: Quantity) -> Self {
        self.body.iceberg = Some(iceberg.get());
        self
    }

    /// Makes the order reduce only. Gate's text is "set as `true` to be reduce-only order".
    #[must_use]
    pub fn reduce_only(mut self, reduce_only: bool) -> Self {
        self.body.reduce_only = Some(reduce_only);
        self
    }

    /// Sets the custom id of the order, which Gate echoes in `text` and which finds the order in
    /// place of its id.
    ///
    /// Gate states the rules: the text starts with `t-`, holds at most 28 bytes after `t-`, and
    /// holds only `0-9`, `A-Z`, `a-z`, `_`, `-` and `.`. The client checks the length before it
    /// sends, and Gate checks the rest. Gate reserves other values of `text`, such as `web`, `api`
    /// and `liquidation`, for the orders that it marks or places itself.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.body.text = Some(text.into());
        self
    }

    /// Sets the self-trade prevention action. Gate states that an account outside every
    /// self-trade prevention group gets an error when it sends this parameter, and that an account
    /// in a group that does not send it gets `cn`.
    #[must_use]
    pub fn stp_act(mut self, stp_act: StpAct) -> Self {
        self.body.stp_act = Some(stp_act);
        self
    }

    /// Sets the id of the position that the order belongs to.
    #[must_use]
    pub fn pid(mut self, pid: u64) -> Self {
        self.body.pid = Some(pid);
        self
    }

    /// Sets the largest slippage of a market order, as a fraction. Gate states that without it the
    /// setting of the contract applies.
    #[must_use]
    pub fn market_order_slip_ratio(mut self, market_order_slip_ratio: Decimal) -> Self {
        self.body.market_order_slip_ratio = Some(market_order_slip_ratio);
        self
    }

    /// Sets the margin mode of the position. Gate states that the parameter is passed only in the
    /// simple split position mode.
    #[must_use]
    pub fn pos_margin_mode(mut self, pos_margin_mode: PositionMarginMode) -> Self {
        self.body.pos_margin_mode = Some(pos_margin_mode);
        self
    }

    /// Sets how much of the order the answer carries. Gate's default is `FULL`, `RESULT` leaves
    /// out the clearing information, and `ACK` returns only the key fields of the order.
    #[must_use]
    pub fn action_mode(mut self, action_mode: ActionMode) -> Self {
        self.body.action_mode = Some(action_mode);
        self
    }

    /// Sets the take-profit trigger price that the order carries, in the quote currency of the
    /// contract.
    #[must_use]
    pub fn tpsl_tp_trigger_price(mut self, tpsl_tp_trigger_price: Decimal) -> Self {
        self.body.tpsl_tp_trigger_price = Some(tpsl_tp_trigger_price);
        self
    }

    /// Sets the stop-loss trigger price that the order carries, in the quote currency of the
    /// contract.
    #[must_use]
    pub fn tpsl_sl_trigger_price(mut self, tpsl_sl_trigger_price: Decimal) -> Self {
        self.body.tpsl_sl_trigger_price = Some(tpsl_sl_trigger_price);
        self
    }

    /// Sets the best-bid-offer type of the take profit. Gate's text is "Take profit BBO type" and
    /// names no value set, so the client sends the text as it is.
    #[must_use]
    pub fn tpsl_tp_bbo_type(mut self, tpsl_tp_bbo_type: impl Into<String>) -> Self {
        self.body.tpsl_tp_bbo_type = Some(tpsl_tp_bbo_type.into());
        self
    }

    /// Sets the best-bid-offer type of the stop loss. Gate's text is "Stop loss BBO type" and
    /// names no value set, so the client sends the text as it is.
    #[must_use]
    pub fn tpsl_sl_bbo_type(mut self, tpsl_sl_bbo_type: impl Into<String>) -> Self {
        self.body.tpsl_sl_bbo_type = Some(tpsl_sl_bbo_type.into());
        self
    }

    /// Sets "Whether to request RPI taker eligibility for this order through Speed Bump". Gate's
    /// default is `false`, which keeps the existing behaviour of the order. With `true` the order
    /// accepts a wait that the platform sets, initially 20 ms. Gate states that this "is not total
    /// request latency and does not guarantee a fill".
    ///
    /// Gate states that only an order with `tif` `ioc` or `fok` is supported, that a market order
    /// (`price` `0`) must use `ioc`, that a limit order without [`tif`](Self::tif) is `gtc` and
    /// cannot use `true`, and that the parameter is for single orders only. The client does not
    /// check these rules.
    #[must_use]
    pub fn rpi_taker_access(mut self, rpi_taker_access: bool) -> Self {
        self.body.rpi_taker_access = Some(rpi_taker_access);
        self
    }

    fn body_bytes(&self) -> Result<Bytes, Error> {
        serde_json::to_vec(&self.body)
            .map(Bytes::from)
            .map_err(|error| Error::Sign(SignError::new(error)))
    }
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Places a futures order in the settlement currency of this view, and returns it as Gate
    /// recorded it.
    ///
    /// - request: `POST /api/v4/futures/{settle}/orders`, with the parameters of
    ///   [`CreateFuturesOrder`] as a JSON body. `size` and the decimal values are sent as JSON
    ///   strings.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 100 requests per
    ///   second per account for the placement and the amendment of futures orders together, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that creates a futures order.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing was
    ///   sent.
    /// - [`Error::Limit`](hfat_core::Error::Limit): `text` holds more than 28 bytes after its `t-`
    ///   prefix, and nothing was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the order can have
    ///   reached Gate. After an answer that says it is unknown, such as the label
    ///   [`DuplicateRequest`](crate::Label::DuplicateRequest), query the order by its `text`
    ///   before sending it again.
    pub async fn create_futures_order(
        &self,
        request: CreateFuturesOrder,
    ) -> Result<Response<FuturesOrder>, Error> {
        check_text(request.body.text.as_deref())?;
        let body = request.body_bytes()?;
        self.call_with_body(&ENDPOINT, &self.settle_path(&ENDPOINT), Query::new(), body)
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
