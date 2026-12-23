//! The futures trail order, and the envelope in which the routes under
//! `/api/v4/futures/{settle}/autoorder/v1/trail` return one order.

use hfat_core::lenient::{
    option_decimal_from_str_or_number, option_whole_number_from_str_or_number,
};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{
    OrderStatus, PositionMarginMode, PositionMode, TrailOrderPriceType, TrailOrderStatusCode,
};

/// The answer of
/// [`Futures::get_futures_trail_order_detail`](crate::futures::Futures::get_futures_trail_order_detail),
/// of [`Futures::stop_futures_trail_order`](crate::futures::Futures::stop_futures_trail_order) and
/// of
/// [`Futures::update_futures_trail_order`](crate::futures::Futures::update_futures_trail_order):
/// Gate's envelope around one [`TrailOrder`].
///
/// The client returns this type only when `code` is `0`, Gate's success. Any other code is
/// [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code).
///
/// verify: the field names are those of the model `TrailOrderDetailResponse` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, the operation
/// that gets the details of a trail order. Gate's document shows the answers of the stop route and
/// of the update route without the envelope, as the model `TrailOrderResponse`. A recorded answer
/// of the stop route carried the envelope (sourced 2026-10-30), and no answer of the update route
/// is recorded. No field but `code` is required, because Gate marks none as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailOrderDetailResponse {
    /// Gate's "Status code, 0 means success".
    pub code: i64,
    /// Gate's "Response message". A recorded success carried `ok` (sourced 2026-10-30).
    pub message: Option<String>,
    /// The order.
    pub data: Option<TrailOrderResponse>,
    /// The time of the answer.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub timestamp: Option<u64>,
}

/// The `data` of a [`TrailOrderDetailResponse`].
///
/// verify: the field name is that of the model `TrailOrderResponse` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailOrderResponse {
    /// Gate's "Trail order details".
    pub order: Option<TrailOrder>,
}

/// The answer of
/// [`Futures::list_futures_trail_orders`](crate::futures::Futures::list_futures_trail_orders) and
/// of
/// [`Futures::stop_all_futures_trail_orders`](crate::futures::Futures::stop_all_futures_trail_orders):
/// Gate's envelope around a list of [`TrailOrder`].
///
/// The client returns this type only when `code` is `0`, Gate's success. Any other code is
/// [`Error::Api`](hfat_core::Error::Api) with [`ApiError::Code`](crate::ApiError::Code).
///
/// verify: Gate's document shows the answers of the list route and of the stop-all route without
/// the envelope, as the model `TrailOrderListResponse`. A recorded answer of the list route
/// carried the envelope of `TrailOrderDetailResponse` with the list in `data`
/// (sourced 2026-10-30), and no answer of the stop-all route is recorded. Gate names no model for
/// the envelope of a list, so the name is the crate's. No field but `code` is required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailOrderListAnswer {
    /// Gate's "Status code, 0 means success".
    pub code: i64,
    /// Gate's "Response message".
    pub message: Option<String>,
    /// The orders.
    pub data: Option<TrailOrderListResponse>,
    /// The time of the answer.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub timestamp: Option<u64>,
}

/// The `data` of a [`TrailOrderListAnswer`].
///
/// verify: the field name is that of the model `TrailOrderListResponse` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, the operations
/// that list the trail orders and that stop them all.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailOrderListResponse {
    /// The trail orders: the orders of the page of a list, or the orders that a stop-all stopped.
    pub orders: Option<Vec<TrailOrder>>,
}

/// One futures trail order: an order that Gate places when the price moves back by
/// `price_offset` from its extremum after the activation price.
///
/// The detail, stop, update, list and stop-all routes return it.
///
/// - unit: `amount` is a number of contracts, signed: positive buys and negative sells. A price is
///   in the quote currency of the contract.
/// - unit: Gate states no unit for the integer times (`created_at`, `create_time` and the others).
///   Gate states that the `_precise` texts are seconds and microseconds.
///
/// Gate types the times and the ids as integers, and a recorded answer wrote each of them as a
/// JSON string of digits (sourced 2026-10-30), so they read through a reader that takes both.
/// `finished_at` and `finish_time` are `0` while the order is not finished.
///
/// verify: the field names are those of the model `TrailOrder` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, the trail order
/// operations, plus `default_leverage`, which a recorded answer carried and Gate's table does not
/// list (sourced 2026-10-30). Gate marks no field as required, so every field is an `Option`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TrailOrder {
    /// The id of the trail order. It is not the id of a
    /// [`FuturesOrder`](super::FuturesOrder).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The user id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user_id: Option<u64>,
    /// The user id, as in [`user_id`](Self::user_id).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user: Option<u64>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The settlement currency.
    pub settle: Option<String>,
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
    /// The custom id of the order.
    pub text: Option<String>,
    /// Whether the order is reduce only.
    pub reduce_only: Option<bool>,
    /// Gate's "Whether bound to position".
    pub position_related: Option<bool>,
    /// The creation time.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub created_at: Option<u64>,
    /// The activation time.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub activated_at: Option<u64>,
    /// The end time. `0` while the order is not finished.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub finished_at: Option<u64>,
    /// The creation time, as Gate writes it in a second field.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub create_time: Option<u64>,
    /// The activation time, as Gate writes it in a second field.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub active_time: Option<u64>,
    /// The end time, as Gate writes it in a second field. `0` while the order is not finished.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub finish_time: Option<u64>,
    /// Gate's "End reason". A recorded answer carried the empty string (sourced 2026-10-30).
    pub reason: Option<String>,
    /// Gate's "Sub-order text field".
    pub suborder_text: Option<String>,
    /// Gate's "Whether dual position mode when creating order".
    pub is_dual_mode: Option<bool>,
    /// Gate's "Trigger price". It stays text, because a recorded answer carried a value that is
    /// not a number (sourced 2026-10-30).
    pub trigger_price: Option<String>,
    /// The id of the order that Gate placed when the trail order triggered.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub suborder_id: Option<u64>,
    /// Gate's "Order direction label: long/short/open long/open short/close long/close short", a
    /// display text such as `Open Long`.
    pub side_label: Option<String>,
    /// Gate's "Order status", a number. Gate publishes no list of its values, and its examples
    /// print `1` beside the state `open` and `4` beside the state `finished`.
    pub original_status: Option<i64>,
    /// Gate's "Simplified order status: open/finished".
    pub status: Option<OrderStatus>,
    /// Gate's "Same as `side_label`, client requires consistency with other order types".
    pub position_side_output: Option<String>,
    /// The update time.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub updated_at: Option<u64>,
    /// Gate's "Extremum price", the extremum from which the price moves back.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub extremum_price: Option<Decimal>,
    /// The state of the order as a code.
    pub status_code: Option<TrailOrderStatusCode>,
    /// The creation time as text. Gate states the form seconds.microseconds.
    pub created_at_precise: Option<String>,
    /// The end time as text. Gate states the form seconds.microseconds, and a recorded answer
    /// carried text that is not a number while the order was open (sourced 2026-10-30).
    pub finished_at_precise: Option<String>,
    /// The activation time as text. Gate states the form seconds.microseconds.
    pub activated_at_precise: Option<String>,
    /// Gate's "Status internationalization label (translated status text)", such as
    /// `Pending Activation`.
    pub status_label: Option<String>,
    /// The margin mode of the position.
    pub pos_margin_mode: Option<PositionMarginMode>,
    /// The position mode.
    pub position_mode: Option<PositionMode>,
    /// Gate's "Error label". A recorded answer carried the empty string (sourced 2026-10-30).
    pub error_label: Option<String>,
    /// Gate's "Leverage". It stays text, because a recorded answer carried a value that is not a
    /// number (sourced 2026-10-30).
    pub leverage: Option<String>,
    /// A text that Gate's table does not list and a recorded answer carried, with a value that is
    /// not a number (sourced 2026-10-30).
    pub default_leverage: Option<String>,
}
