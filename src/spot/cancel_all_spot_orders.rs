//! Cancels every open order of the spot account that matches the parameters:
//! `DELETE /api/v4/spot/orders`.

use hfat_core::http::Method;
use hfat_core::lenient::option_decimal_from_str_or_number;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::query::Query;
use crate::spot::enums::{
    ActionMode, FinishAs, OrderAccount, OrderStatus, OrderType, StpAct, TimeInForce, TradeSide,
};
use crate::spot::{self, Spot};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::option_whole_number_from_str_or_number;

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::CancelAllSpotOrders),
    Method::DELETE,
    "/api/v4/spot/orders",
    AuthKind::Signed,
);

/// The parameters of [`Spot::cancel_all_spot_orders`].
///
/// A parameter that is not set is not sent. Gate states that a request without `currency_pair`
/// cancels the open orders of every pair, and that a request without `account` cancels those of
/// the spot, unified and isolated margin accounts, so [`new`](Self::new) alone cancels every open
/// spot order of the account.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CancelAllSpotOrders {
    currency_pair: Option<String>,
    side: Option<String>,
    account: Option<String>,
    trade_quote: Option<String>,
    action_mode: Option<ActionMode>,
}

impl CancelAllSpotOrders {
    /// Cancels every open order of every currency pair and every account.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Cancels only the orders of `currency_pair`, written `BASE_QUOTE`, for example `BTC_USDT`.
    #[must_use]
    pub fn currency_pair(mut self, currency_pair: impl Into<String>) -> Self {
        self.currency_pair = Some(currency_pair.into());
        self
    }

    /// Cancels only the bids or only the asks. Gate's text names no value for the parameter, and
    /// both sides are cancelled when it is not set.
    #[must_use]
    pub fn side(mut self, side: impl Into<String>) -> Self {
        self.side = Some(side.into());
        self
    }

    /// Names the account. Gate states that a unified account sends `unified`, and that a classic
    /// account cancels in all its accounts when the parameter is not set.
    #[must_use]
    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = Some(account.into());
        self
    }

    /// Cancels only the orders that trade against the quote currency `trade_quote`. Gate states
    /// that the parameter applies only in a unified market.
    #[must_use]
    pub fn trade_quote(mut self, trade_quote: impl Into<String>) -> Self {
        self.trade_quote = Some(trade_quote.into());
        self
    }

    /// Sets how much of each order the answer carries. Gate's default is `FULL`, and `ACK`
    /// returns only the key fields of each order.
    #[must_use]
    pub fn action_mode(mut self, action_mode: ActionMode) -> Self {
        self.action_mode = Some(action_mode);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency_pair", self.currency_pair.as_ref());
        query.push_option("side", self.side.as_ref());
        query.push_option("account", self.account.as_ref());
        query.push_option("trade_quote", self.trade_quote.as_ref());
        query.push_option("action_mode", self.action_mode.as_ref());
        query
    }
}

/// The result of the cancellation of one order, an element of the answer of
/// [`Spot::cancel_all_spot_orders`].
///
/// Gate states that the success of the request is read from this list. A cancelled order has
/// `succeeded` `true` and an empty `label` and `message`. An order that Gate did not cancel has
/// `succeeded` `false` and the label and the message of the refusal.
///
/// - unit: `create_time` and `update_time` are seconds, `create_time_ms` and `update_time_ms`
///   are milliseconds, all since 1970-01-01 UTC.
///
/// verify: the field names are those of the response table of the operation that cancels all
/// open orders in a currency pair on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, and of its printed example.
/// Gate marks `currency_pair`, `side` and `amount` as required, and no field is required here,
/// because the crate's tests hold no recorded answer of this route.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderCancellation {
    /// The id of the order. Gate writes it as text, and it can exceed the integers that a 64-bit
    /// float holds exactly.
    pub id: Option<String>,
    /// The custom information of the order. A value that the user set starts with `t-`.
    pub text: Option<String>,
    /// The custom data that the user remarked when amending the order.
    pub amend_text: Option<String>,
    /// Whether Gate cancelled this order.
    pub succeeded: Option<bool>,
    /// The label of the refusal of this order, empty when it succeeded.
    /// [`Label::from`](crate::Label) reads a label that is not empty.
    pub label: Option<String>,
    /// The message of the refusal of this order, empty when it succeeded.
    pub message: Option<String>,
    /// The time the order was created, in seconds.
    ///
    /// Gate types it as text and does not state that it is a whole number, so it is a `Decimal`
    /// and a fraction decodes. Gate's example carries whole seconds as text, and `create_time_ms`
    /// carries the part below a second.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The time the order was last changed, in seconds.
    ///
    /// Gate types it as text and does not state that it is a whole number, so it is a `Decimal`
    /// and a fraction decodes. `update_time_ms` carries the part below a second.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub update_time: Option<Decimal>,
    /// The time the order was created, in milliseconds.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub create_time_ms: Option<u64>,
    /// The time the order was last changed, in milliseconds.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_time_ms: Option<u64>,
    /// The state of the order.
    pub status: Option<OrderStatus>,
    /// The currency pair, written `BASE_QUOTE`.
    pub currency_pair: Option<String>,
    /// The type of the order.
    pub r#type: Option<OrderType>,
    /// The account of the order.
    pub account: Option<OrderAccount>,
    /// Whether the order buys or sells.
    pub side: Option<TradeSide>,
    /// The amount of the order.
    ///
    /// unit: the base currency on a limit order and on a market sell, and the quote currency on a
    /// market buy.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub amount: Option<Decimal>,
    /// The price of the order.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// The time in force of the order.
    pub time_in_force: Option<TimeInForce>,
    /// The amount that an iceberg order displays.
    ///
    /// none: Gate states that a normal order carries `null` or `0`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub iceberg: Option<Decimal>,
    /// Whether a margin or cross margin order may borrow the amount that the balance lacks.
    pub auto_borrow: Option<bool>,
    /// Whether a cross margin order repays the loan that its automatic borrowing made.
    pub auto_repay: Option<bool>,
    /// The amount left to fill.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub left: Option<Decimal>,
    /// The amount filled.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub filled_amount: Option<Decimal>,
    /// The total filled in the quote currency. Gate marks the field deprecated in favour of
    /// [`filled_total`](Self::filled_total).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fill_price: Option<Decimal>,
    /// The total filled in the quote currency.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub filled_total: Option<Decimal>,
    /// The average fill price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub avg_deal_price: Option<Decimal>,
    /// The fee deducted, in [`fee_currency`](Self::fee_currency).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fee: Option<Decimal>,
    /// The currency of [`fee`](Self::fee).
    pub fee_currency: Option<String>,
    /// The points used to deduct the fee.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point_fee: Option<Decimal>,
    /// The GT used to deduct the fee.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub gt_fee: Option<Decimal>,
    /// The GT used to deduct the maker fee.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub gt_maker_fee: Option<Decimal>,
    /// The GT used to deduct the taker fee.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub gt_taker_fee: Option<Decimal>,
    /// Whether the GT fee deduction is enabled.
    pub gt_discount: Option<bool>,
    /// The rebated fee, in [`rebated_fee_currency`](Self::rebated_fee_currency).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub rebated_fee: Option<Decimal>,
    /// The currency of [`rebated_fee`](Self::rebated_fee).
    pub rebated_fee_currency: Option<String>,
    /// The self-trade prevention group of the order. Two orders with the same non-zero
    /// `stp_id` do not trade with each other.
    ///
    /// none: Gate states that an order outside every group carries `0`.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub stp_id: Option<u64>,
    /// The self-trade prevention action of the order.
    pub stp_act: Option<StpAct>,
    /// How the order finished.
    pub finish_as: Option<FinishAs>,
    /// The processing mode of the request. Gate states that the field is valid only in the
    /// request and is not part of the answer.
    pub action_mode: Option<ActionMode>,
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Cancels every open order of the spot account that matches [`CancelAllSpotOrders`], and
    /// returns one result for each order.
    ///
    /// An answer without an error says that Gate received the request. Whether each order was
    /// cancelled is in [`OrderCancellation::succeeded`].
    ///
    /// - request: `DELETE /api/v4/spot/orders`, with the parameters of [`CancelAllSpotOrders`] in
    ///   the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   second per account for the cancellation of one order and of a batch together, and does
    ///   not name this route. [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that cancels all open orders in a currency pair.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn cancel_all_spot_orders(
        &self,
        request: CancelAllSpotOrders,
    ) -> Result<Response<Vec<OrderCancellation>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
