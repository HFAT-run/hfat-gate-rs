//! The spot order, as the order reads of the spot market return it.

use hfat_core::Price;
use hfat_core::lenient::option_decimal_from_str_or_number;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::spot::enums::{
    ActionMode, FinishAs, OrderAccount, OrderStatus, OrderType, StpAct, TimeInForce, TradeSide,
};
use hfat_core::lenient::option_whole_number_from_str_or_number;

/// One spot order, as [`Spot::get_spot_order`](crate::spot::Spot::get_spot_order),
/// [`Spot::list_spot_orders`](crate::spot::Spot::list_spot_orders),
/// [`Spot::list_spot_open_orders`](crate::spot::Spot::list_spot_open_orders),
/// [`Spot::create_spot_order`](crate::spot::Spot::create_spot_order) and
/// [`Spot::cancel_spot_order`](crate::spot::Spot::cancel_spot_order) return it.
///
/// - unit: `create_time` and `update_time` are seconds, `create_time_ms` and `update_time_ms`
///   are milliseconds, all since 1970-01-01 UTC.
///
/// verify: the field names are those of the response table of the spot order on the vendor's
/// page <https://www.gate.com/docs/developers/apiv4/en/>, the spot section. Gate marks `id`,
/// `currency_pair`, `side` and `amount` as required. Only `id` is required here, because the
/// crate's tests hold no recorded answer of these routes, and a required field that one order
/// leaves out would fail every order of a list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Order {
    /// The id of the order. Gate writes it as text, and it can exceed the integers that a 64-bit
    /// float holds exactly.
    pub id: String,
    /// The custom information of the order. A value that the user set starts with `t-`.
    ///
    /// Gate also writes reserved values that say how the order was created, for example `101`
    /// for the Android app, `3` for the web and `api` for the API.
    pub text: Option<String>,
    /// The custom data that the user remarked when amending the order.
    pub amend_text: Option<String>,
    /// The time the order was created, in seconds.
    ///
    /// Gate types it as text and does not state that it is a whole number, so it is a `Decimal`
    /// and a fraction decodes. `create_time_ms` carries the part below a second.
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
    /// The quote currency that the trade used. Gate states that it can be set only in a unified
    /// market.
    pub trade_quote: Option<String>,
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
    /// The price of the order. A market order carries `0`.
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
    ///
    /// none: Gate leaves the key out while the order is open, so `None` says nothing about how
    /// the order ends.
    pub finish_as: Option<FinishAs>,
    /// The processing mode of the request that placed the order. Gate states that the field is
    /// valid only in the request and is not part of the answer.
    pub action_mode: Option<ActionMode>,
    /// The largest slippage of a market order, as a fraction of the latest price when the order
    /// was placed. `0.03` is 3 %.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub slippage: Option<Decimal>,
    /// The take profit of a limit order.
    pub stop_profit: Option<OrderStopPrices>,
    /// The stop loss of a limit order.
    pub stop_loss: Option<OrderStopPrices>,
    /// Whether Gate redeems Simple Earn funds to place the order. Gate's text: "Redeem Simple Earn
    /// funds when placing an order".
    ///
    /// none: Gate's schema marks the field optional and nullable, and its changelog adds it in API
    /// version 4.106.168 (sourced 2026-10-28). `None` is a missing key or `null`, and says nothing
    /// about whether Earn funds were used.
    pub use_earn: Option<bool>,
}

/// The take profit or the stop loss of a limit order, in `stop_profit` and `stop_loss` of an
/// [`Order`] and of a [`CreateSpotOrder`](crate::spot::CreateSpotOrder).
///
/// A request sends only the prices that are set, so [`new`](Self::new) alone sends `{}`. Gate
/// states that the `trigger_price` of a take profit lies above the order price on a buy and below
/// it on a sell, and the reverse for a stop loss.
///
/// verify: the field names are those of the `stop_profit` and `stop_loss` rows of the response
/// table of the order on the vendor's page <https://www.gate.com/docs/developers/apiv4/en/>, the
/// spot section. Gate marks none of them as required.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderStopPrices {
    /// The price that triggers the order.
    #[serde(
        default,
        deserialize_with = "option_decimal_from_str_or_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub trigger_price: Option<Decimal>,
    /// The price of the order that the trigger places.
    #[serde(
        default,
        deserialize_with = "option_decimal_from_str_or_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub order_price: Option<Decimal>,
}

impl OrderStopPrices {
    /// A take profit or a stop loss with no price set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the price that triggers the order.
    #[must_use]
    pub fn trigger_price(mut self, trigger_price: Decimal) -> Self {
        self.trigger_price = Some(trigger_price);
        self
    }

    /// Sets the price of the order that the trigger places.
    #[must_use]
    pub fn order_price(mut self, order_price: Price) -> Self {
        self.order_price = Some(order_price.get());
        self
    }
}
