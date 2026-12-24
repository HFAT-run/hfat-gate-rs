//! [`OrderV2`], an element of the data of `futures.orders_v2`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::unknown_token_enum;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{OrderStatus, PositionMarginMode, StpAct, TimeInForce};

/// The state of one order of the account at the matching engine, before the clearing, on
/// [`Channel::OrdersV2`](super::Channel::OrdersV2).
///
/// Gate sends no liquidation order here. The settled fee and the role are only in an
/// [`Order`](super::Order).
///
/// - unit: a price is in the quote currency, and `size`, `left` and `iceberg` are numbers of
///   contracts.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#orders-v2-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct OrderV2 {
    /// The id of the order.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The id of the order, as text.
    pub id_string: Field<String>,
    /// The user id.
    pub user: Field<String>,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The size of the order. It is positive for a buy and negative for a sell.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// The remaining size of the order.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub left: Decimal,
    /// The size that an iceberg order displays. Gate states that it is `0` for a regular order.
    pub iceberg: Field<Decimal>,
    /// The price of the order. Gate states that it is `0` for a market order.
    pub price: Field<Decimal>,
    /// The fill price of the order.
    pub fill_price: Field<Decimal>,
    /// The state of the order.
    pub status: Field<OrderStatus>,
    /// Why Gate sent the message, or how the order finished.
    pub finish_as: Field<OrderV2FinishAs>,
    /// The time in force.
    pub tif: Field<TimeInForce>,
    /// The information that the user set on the order. Gate's example prints `api`.
    pub text: Field<String>,
    /// The information that the user set with a change of the order. Gate's example prints `-`.
    pub amend_text: Field<String>,
    /// Gate's "Business information attached to the order update". Its example prints `-`.
    pub biz_info: Field<String>,
    /// Whether the order closes a position.
    pub is_close: Field<bool>,
    /// Whether the order only reduces a position.
    pub is_reduce_only: Field<bool>,
    /// Whether the order is for a liquidation. Gate states that it is always `false` here.
    pub is_liq: Field<bool>,
    /// Whether the order is a voucher order.
    pub is_voucher: Field<bool>,
    /// The maker fee rate, not the amount of a settled fee.
    pub mkfr: Field<Decimal>,
    /// The self-trade prevention group. Gate states that it is `0` for an order without one.
    pub stp_id: Field<u64>,
    /// The self-trade prevention action.
    pub stp_act: Field<StpAct>,
    /// The option of a BBO order. Gate states that it is `-` for an order without one.
    pub bbo: Field<String>,
    /// The margin mode of the position.
    pub pos_margin_mode: Field<PositionMarginMode>,
    /// The leverage.
    ///
    /// - none: Gate states that it writes an empty string when the order names no leverage.
    pub leverage: Field<Decimal>,
    /// The largest slippage that a market order accepts, not the slippage that it had.
    ///
    /// - unit: a fraction, so `0.03` is 3 %.
    pub market_order_slip_ratio: Field<Decimal>,
    /// The take-profit price.
    ///
    /// - none: Gate states that it writes an empty string for an order without one.
    pub stop_profit_price: Field<Decimal>,
    /// The stop-loss price, as for `stop_profit_price`.
    pub stop_loss_price: Field<Decimal>,
    /// The id of the update.
    pub update_id: Field<u64>,
    /// The time at which the matching engine received a new order or updated an order.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub update_time_ms: Field<u64>,
    /// The time of the update, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub update_time_us: Field<u64>,
    /// The time at which the order was created.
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
    /// The time of the entry in Gate's event log. Gate states that it is not the time at which the
    /// clearing ended.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub finish_time: Field<u64>,
    /// The time of the same entry. Gate states that it is not the time of the matching engine.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub finish_time_ms: Field<u64>,
    /// The time of the same entry, as for `update_time_us`.
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub finish_time_us: Field<u64>,
}

unknown_token_enum! {
    /// The `finish_as` of an [`OrderV2`].
    ///
    /// It holds two words for an open order beside those of
    /// [`FinishAs`](crate::futures::enums::FinishAs), whose variants say what the shared words mean.
    ///
    /// verify: the row `finish_as` of the table that [`OrderV2`] names. It names some reasons and
    /// refers to the channel `futures.orders` for the others.
    pub enum OrderV2FinishAs {
        /// The order was created, and it is open.
        New = "_new",
        /// The order was updated, and it is open.
        Update = "_update",
        /// The order is fully filled.
        Filled = "filled",
        /// The user cancelled the order.
        Cancelled = "cancelled",
        /// As for [`FinishAs::Liquidated`](crate::futures::enums::FinishAs::Liquidated).
        Liquidated = "liquidated",
        /// As for [`FinishAs::Ioc`](crate::futures::enums::FinishAs::Ioc).
        Ioc = "ioc",
        /// As for [`FinishAs::AutoDeleveraged`](crate::futures::enums::FinishAs::AutoDeleveraged).
        AutoDeleveraged = "auto_deleveraged",
        /// As for [`FinishAs::ReduceOnly`](crate::futures::enums::FinishAs::ReduceOnly).
        ReduceOnly = "reduce_only",
        /// As for [`FinishAs::PositionClosed`](crate::futures::enums::FinishAs::PositionClosed).
        PositionClosed = "position_closed",
        /// As for [`FinishAs::ReduceOut`](crate::futures::enums::FinishAs::ReduceOut).
        ReduceOut = "reduce_out",
        /// As for [`FinishAs::Stp`](crate::futures::enums::FinishAs::Stp).
        Stp = "stp",
        /// As for [`FinishAs::Fok`](crate::futures::enums::FinishAs::Fok).
        Fok = "fok",
        /// As for [`FinishAs::Poc`](crate::futures::enums::FinishAs::Poc).
        Poc = "poc",
        /// As for
        /// [`FinishAs::PriceRateProteced`](crate::futures::enums::FinishAs::PriceRateProteced).
        PriceRateProteced = "price_rate_proteced",
    }
}
