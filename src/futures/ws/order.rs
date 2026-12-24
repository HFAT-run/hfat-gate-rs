//! [`Order`], an element of the data of `futures.orders`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{
    FinishAs, OrderStatus, PositionMarginMode, StpAct, TimeInForce, TradeRole,
};

/// The state of one order of the account after it was placed, updated or finished, on
/// [`Channel::Orders`](super::Channel::Orders).
///
/// - unit: a price is in the quote currency, and `size`, `left` and `iceberg` are numbers of
///   contracts.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#orders-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Order {
    /// The id of the order.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The id of the order, as text.
    pub id_string: Field<String>,
    /// The user id.
    pub user: Field<String>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The size of the order. It is positive for a bid and negative for an ask.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// The size left to be traded.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub left: Decimal,
    /// The size that an iceberg order displays. Gate states that it is `0` for any other order, and
    /// that the hidden size pays the taker fee.
    pub iceberg: Field<Decimal>,
    /// The price of the order. Gate states that it is `0` for a market order, which has `tif` `ioc`.
    pub price: Field<Decimal>,
    /// The fill price of the order.
    pub fill_price: Field<Decimal>,
    /// The state of the order.
    pub status: Field<OrderStatus>,
    /// How the order finished.
    pub finish_as: Field<FinishAs>,
    /// The time in force.
    pub tif: Field<TimeInForce>,
    /// The information that the user set on the order. Gate's example prints `api`.
    pub text: Field<String>,
    /// The information that the user set with a change of the order. Gate's example prints `-`.
    pub amend_text: Field<String>,
    /// Gate's "Users can annotate this modification with information". Its example prints `-`.
    pub biz_info: Field<String>,
    /// Whether the order closes the position.
    pub is_close: Field<bool>,
    /// Whether the order only reduces a position.
    pub is_reduce_only: Field<bool>,
    /// Whether the order is for a liquidation.
    pub is_liq: Field<bool>,
    /// Whether the order is a voucher order.
    pub is_voucher: Field<bool>,
    /// Whether the order was the maker or the taker.
    pub role: Field<TradeRole>,
    /// The fee.
    pub fee: Field<Decimal>,
    /// The fee in points.
    pub point_fee: Field<Decimal>,
    /// Gate's "Maker fee". Its example prints `-0.00025`, which is a rate.
    pub mkfr: Field<Decimal>,
    /// Gate's "Taker fee". Its example prints `0.0005`, which is a rate.
    pub tkfr: Field<Decimal>,
    /// The user id of the referrer.
    pub refu: Field<u64>,
    /// A value that Gate does not describe. Its example prints `0`.
    pub refr: Field<Decimal>,
    /// The self-trade prevention group. Two orders with the same id other than `0` do not trade with
    /// each other. Gate states that an order outside every group carries `0`.
    pub stp_id: Field<u64>,
    /// The self-trade prevention action.
    pub stp_act: Field<StpAct>,
    /// The option of a BBO order. Gate lists no values, and its example prints `-`.
    pub bbo: Field<String>,
    /// The margin mode of the position.
    pub pos_margin_mode: Field<PositionMarginMode>,
    /// The leverage.
    pub leverage: Field<Decimal>,
    /// The largest slippage that a market order accepts, not the slippage that it had.
    ///
    /// - unit: a fraction, so `0.03` is 3 %.
    pub market_order_slip_ratio: Field<Decimal>,
    /// The take-profit price.
    ///
    /// - none: Gate's example prints an empty string.
    pub stop_profit_price: Field<Decimal>,
    /// The stop-loss price.
    ///
    /// - none: Gate's example prints an empty string.
    pub stop_loss_price: Field<Decimal>,
    /// Gate's "Take-profit extension (`tp`/`op`/`type`)", as the JSON that Gate sent, because Gate
    /// does not describe these keys. No example prints it.
    pub stop_profit: Option<serde_json::Value>,
    /// Gate's "Stop-loss extension (`tp`/`op`/`type`)", as for `stop_profit`.
    pub stop_loss: Option<serde_json::Value>,
    /// The id of the update.
    pub update_id: Field<u64>,
    /// The time of the update.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub update_time: Field<u64>,
    /// The time of the update, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub update_time_us: Field<u64>,
    /// The time at which the order was created. Gate marks the field deprecated.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub create_time: Field<u64>,
    /// The time at which the order was created.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub create_time_ms: Field<u64>,
    /// The time at which the order was created, as for `update_time_us`.
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub create_time_us: Field<u64>,
    /// The time at which the order finished. Gate states that it is `0` for an unfinished order.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub finish_time: Field<u64>,
    /// The time at which the order finished. Gate states that it is `0` for an unfinished order.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub finish_time_ms: Field<u64>,
    /// The time at which the order finished, as for `update_time_us`.
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub finish_time_us: Field<u64>,
}
