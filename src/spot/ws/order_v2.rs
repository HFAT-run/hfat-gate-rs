//! [`OrderV2`], an element of the data of `spot.orders_v2`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use super::{OrderEvent, OrderPushType, TradeMode};
use crate::spot::enums::{FinishAs, OrderAccount, StpAct, TimeInForce, TradeSide};

/// The state of one order of the account after it was created, filled in part, closed or cancelled,
/// on [`Channel::OrdersV2`](super::Channel::OrdersV2).
///
/// It is an [`Order`](super::Order) without `fee`, `point_fee`, `gt_fee` and `rebated_fee`.
///
/// One push can hold orders of several currency pairs.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#orders-channel-v2-lite>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderV2 {
    /// The id of the order.
    pub id: String,
    /// The user id.
    pub user: Field<u64>,
    /// The information that the user set on the order. Gate's example prints `t-testtext`.
    pub text: Field<String>,
    /// The information that the user set with a change of the order. Gate's example prints `-`.
    pub amend_text: Field<String>,
    /// A key that Gate's table does not list. Its example prints `-`.
    pub biz_info: Field<String>,
    /// What happened to the order.
    pub event: Field<OrderEvent>,
    /// How the order finished. Gate's text also lists `-` as unknown, which reads as
    /// [`FinishAs::Unknown`].
    pub finish_as: Field<FinishAs>,
    /// The currency pair, for example `BTC_USDT`. For a unified order book it is the nominal market,
    /// and `stock` and `money` name the currencies that the order uses.
    pub currency_pair: String,
    /// The base currency that the order uses.
    pub stock: Field<String>,
    /// The quote currency that the order uses.
    pub money: Field<String>,
    /// Which sides of the order are unified.
    pub trade_mode: Field<TradeMode>,
    /// The type of the order.
    pub r#type: Field<OrderPushType>,
    /// The account of the order.
    pub account: Field<OrderAccount>,
    /// Whether the order buys or sells.
    pub side: TradeSide,
    /// The amount of the order. Gate glosses it as "Trade amount".
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub amount: Decimal,
    /// The amount left to fill.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub left: Decimal,
    /// The price of the order.
    pub price: Field<Decimal>,
    /// The time in force.
    pub time_in_force: Field<TimeInForce>,
    /// Gate's "Currency transaction volume".
    pub filled_amount: Field<Decimal>,
    /// The total filled, in the quote currency.
    pub filled_total: Field<Decimal>,
    /// The average price of the fills of the order.
    pub avg_deal_price: Field<Decimal>,
    /// The currency of the fee.
    pub fee_currency: Field<String>,
    /// Whether the fee discount of GT is used. Gate's example lacks the key.
    pub gt_discount: Field<bool>,
    /// The currency of the rebated fee.
    pub rebated_fee_currency: Field<String>,
    /// Whether a margin or cross margin order may borrow the amount that the balance lacks. Gate's
    /// example lacks the key.
    pub auto_borrow: Field<bool>,
    /// Whether a cross margin order repays the loan that its automatic borrowing made. Gate's
    /// example lacks the key.
    pub auto_repay: Field<bool>,
    /// The self-trade prevention group. Orders between users of one group do not trade with each
    /// other.
    pub stp_id: Field<u64>,
    /// The self-trade prevention action.
    pub stp_act: Field<StpAct>,
    /// The largest slippage that a market order accepts, not the slippage that it had.
    ///
    /// - unit: a fraction, so `0.05` is 5 %.
    pub slippage: Field<Decimal>,
    /// The time at which the order was created.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub create_time: Field<u64>,
    /// The time at which the order was created.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub create_time_ms: Field<u64>,
    /// The time at which the order was created, on a connection with
    /// [`with_microsecond_time`](super::SpotWebSocket::with_microsecond_time).
    ///
    /// - none: also on such a connection, when the account is not on Gate's order system OMS 3.0.
    ///   Gate states that no private channel then carries a time in microseconds.
    /// - unit: microseconds since 1970-01-01 UTC.
    pub create_time_us: Field<u64>,
    /// The time of the last change of the order.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub update_time: Field<u64>,
    /// The time of the last change of the order.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub update_time_ms: Field<u64>,
    /// The time of the last change of the order, as for `create_time_us`.
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub update_time_us: Field<u64>,
}
