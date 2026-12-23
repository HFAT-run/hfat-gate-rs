//! The spot price-triggered order, as the routes under `/api/v4/spot/price_orders` return it.

use hfat_core::lenient::{
    option_decimal_from_str_or_number, option_whole_number_from_str_or_number,
};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::spot::enums::{
    OrderType, PriceOrderAccount, PriceOrderStatus, PriceOrderTimeInForce, PriceTriggerRule,
    TradeSide,
};

/// One price-triggered order: a trigger, and the order that Gate places when the trigger fires.
///
/// [`Spot::list_spot_price_triggered_orders`](crate::spot::Spot::list_spot_price_triggered_orders),
/// [`Spot::get_spot_price_triggered_order`](crate::spot::Spot::get_spot_price_triggered_order),
/// [`Spot::cancel_spot_price_triggered_order`](crate::spot::Spot::cancel_spot_price_triggered_order)
/// and
/// [`Spot::cancel_all_spot_price_triggered_orders`](crate::spot::Spot::cancel_all_spot_price_triggered_orders)
/// return it.
///
/// - unit: `ctime` and `ftime` are seconds since 1970-01-01 UTC. Gate's text names no unit, and
///   its example is a 10-digit count of seconds.
///
/// verify: the field names are those of the model `SpotPriceTriggeredOrder` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the operations on
/// price-triggered orders. Gate marks `trigger`, `put` and `market` as required. No field is
/// required here, because the crate's tests hold no recorded answer of these routes, and a
/// required field that one order leaves out would fail every order of a list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct SpotPriceTriggeredOrder {
    /// The trigger.
    pub trigger: Option<SpotPriceTrigger>,
    /// The order that Gate places when the trigger fires.
    pub put: Option<SpotPricePutOrder>,
    /// The id of the price-triggered order. Gate types it as an integer, while a spot order
    /// writes its id as text, so this id is not the id of an [`Order`](super::Order).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The user id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user: Option<u64>,
    /// The currency pair, written `BASE_QUOTE`.
    pub market: Option<String>,
    /// The time the price-triggered order was created.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub ctime: Option<u64>,
    /// The time the price-triggered order ended.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub ftime: Option<u64>,
    /// The id of the order that Gate placed when the trigger fired. Gate types it as an integer,
    /// while [`Order::id`](super::Order::id) is text, so compare it as `fired_order_id.to_string()`.
    ///
    /// none: Gate's printed example carries `0`, and Gate's text does not say what `0` means.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub fired_order_id: Option<u64>,
    /// The state of the price-triggered order.
    pub status: Option<PriceOrderStatus>,
    /// Gate's additional description of how the price-triggered order was completed.
    pub reason: Option<String>,
}

/// The trigger of a price-triggered order, in `trigger` of a [`SpotPriceTriggeredOrder`].
///
/// verify: the field names are those of the `trigger` rows of the model `SpotPriceTriggeredOrder`
/// on the vendor's page <https://www.gate.com/docs/developers/apiv4/en/>, the spot section. Gate
/// marks `price` and `rule` as required, and no field is required here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct SpotPriceTrigger {
    /// The trigger price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// How the market price is compared with [`price`](Self::price).
    pub rule: Option<PriceTriggerRule>,
    /// The longest time that the trigger waits. Gate cancels the price-triggered order when the
    /// time runs out.
    ///
    /// - unit: seconds.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub expiration: Option<u64>,
}

/// The order that a price trigger places, in `put` of a [`SpotPriceTriggeredOrder`].
///
/// verify: the field names are those of the `put` rows of the model `SpotPriceTriggeredOrder` on
/// the vendor's page <https://www.gate.com/docs/developers/apiv4/en/>, the spot section. Gate marks
/// `side`, `price`, `amount`, `account` and `time_in_force` as required, and no field is required
/// here. `use_earn` is the one field that the model does not list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct SpotPricePutOrder {
    /// The order type. Gate's default is `limit`.
    pub r#type: Option<OrderType>,
    /// Whether the order buys or sells.
    pub side: Option<TradeSide>,
    /// The order price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// The amount of the order.
    ///
    /// - unit: the currency that is traded, for example `BTC` in `BTC_USDT`, as Gate states.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub amount: Option<Decimal>,
    /// The account of the order.
    pub account: Option<PriceOrderAccount>,
    /// The time in force of the order.
    pub time_in_force: Option<PriceOrderTimeInForce>,
    /// Whether the order borrows automatically.
    pub auto_borrow: Option<bool>,
    /// Whether the order repays the loan automatically.
    pub auto_repay: Option<bool>,
    /// The source of the order. Gate names `web`, `api` and `app`.
    pub text: Option<String>,
    /// A key that Gate's model of the order to place does not list. A live answer of the list
    /// route carried a JSON boolean in it, `false` (sourced 2026-11-17).
    ///
    /// Gate declares a key of this name on the spot order, [`Order::use_earn`](super::Order::use_earn),
    /// and states no meaning for this one, so the crate keeps the boolean and does not read it as
    /// the same field.
    pub use_earn: Option<bool>,
}
