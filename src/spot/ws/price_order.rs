//! [`PriceOrder`], the data of `spot.priceorders`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::spot::enums::{OrderType, PriceTriggerRule, TradeSide};

/// The state of one price-triggered order of the account, on
/// [`Channel::Priceorders`](super::Channel::Priceorders).
///
/// Gate's table repeats the name of most fields and explains none, so a doc below says no more than
/// the name and the example do. No field states whether the order is open.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#priceorders-channel>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PriceOrder {
    /// The id of the price-triggered order. It is not the id of an [`Order`](super::Order).
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The user id.
    pub uid: Field<u64>,
    /// The currency pair, for example `BTC_USDT`.
    pub market: String,
    /// Gate's "currency type". Its example prints the base currency of `market`.
    pub currency_type: Field<String>,
    /// Gate's "exchange type". Its example prints the quote currency of `market`.
    pub exchange_type: Field<String>,
    /// Whether the order buys or sells.
    pub side: TradeSide,
    /// The amount of the order.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub amount: Decimal,
    /// The price of the order.
    pub price: Field<Decimal>,
    /// The type of the order. Gate lists no values, and its example prints `limit`.
    pub order_type: Field<OrderType>,
    /// The trigger price.
    pub trigger_price: Field<Decimal>,
    /// How the market price is compared with `trigger_price`. Gate lists no values, and its example
    /// prints `<=`.
    pub trigger_rule: Field<PriceTriggerRule>,
    /// How long the trigger waits.
    ///
    /// - unit: Gate names none here. Its example prints `900`.
    pub trigger_expiration: Field<u64>,
    /// The id of the order that Gate placed when the trigger fired. Gate's example prints `0`.
    pub fired_order_id: Field<u64>,
    /// Gate's "instant cancel".
    pub instant_cancel: Field<bool>,
    /// Gate's "reason". Its example prints an empty string.
    pub reason: Field<String>,
    /// The text of an error. Gate's example prints an empty string.
    pub err_msg: Field<String>,
    /// Gate's "source". Its example prints an empty string.
    pub source: Field<String>,
    /// The type of the engine. Gate lists no values, and its example prints `normal`.
    pub engine_type: Field<String>,
    /// Whether the order is a stop order. Gate does not say what that is here.
    pub is_stop_order: Field<bool>,
    /// The trigger price of the stop order.
    ///
    /// - none: Gate's example prints an empty string.
    pub stop_trigger_price: Field<Decimal>,
    /// The trigger rule of the stop order.
    ///
    /// - none: Gate's example prints an empty string.
    pub stop_trigger_rule: Field<PriceTriggerRule>,
    /// The price of the stop order.
    ///
    /// - none: Gate's example prints an empty string.
    pub stop_price: Field<Decimal>,
    /// Gate's "ctime".
    ///
    /// - unit: Gate names none. Its example prints `1691517983131`, which reads as milliseconds since
    ///   1970-01-01 UTC.
    pub ctime: Field<i64>,
    /// Gate's "ftime", in the unit of `ctime`. Its example prints `-62135596800000`, the first moment
    /// of the year 1.
    pub ftime: Field<i64>,
}
