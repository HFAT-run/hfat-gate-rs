//! [`Order`], an element of the data of `spot.orders`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::unknown_token_enum;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use super::TradeMode;
use crate::spot::enums::{FinishAs, OrderAccount, StpAct, TimeInForce, TradeSide};

/// The state of one order of the account after it was created, filled in part, closed or cancelled,
/// on [`Channel::Orders`](super::Channel::Orders).
///
/// One push can hold orders of several currency pairs.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#orders-channel>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Order {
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
    /// The fee deducted, in `fee_currency`.
    pub fee: Field<Decimal>,
    /// The currency of `fee`.
    pub fee_currency: Field<String>,
    /// The points used to deduct the fee.
    pub point_fee: Field<Decimal>,
    /// The GT used to deduct the fee.
    pub gt_fee: Field<Decimal>,
    /// Whether the fee discount of GT is used. Gate's example lacks the key.
    pub gt_discount: Field<bool>,
    /// The rebated fee, in `rebated_fee_currency`.
    pub rebated_fee: Field<Decimal>,
    /// The currency of `rebated_fee`.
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

unknown_token_enum! {
    /// What happened to an [`Order`].
    ///
    /// verify: the row `event` of the table that [`Order`] names.
    pub enum OrderEvent {
        /// "order creation".
        Put = "put",
        /// "order fill update".
        Update = "update",
        /// "order closed or cancelled".
        Finish = "finish",
    }
}

unknown_token_enum! {
    /// The `type` of an [`Order`].
    ///
    /// The set is larger than [`OrderType`](crate::spot::enums::OrderType), the types that an order
    /// request over REST takes. A loan and its repayment happen in the unified account.
    ///
    /// verify: the rows `type` of the section "Enumerated Values" below the table that [`Order`]
    /// names.
    pub enum OrderPushType {
        /// A limit order.
        Limit = "limit",
        /// A market order.
        Market = "market",
        /// A limit order whose fill starts a repayment.
        LimitRepay = "limit_repay",
        /// A market order whose fill starts a repayment.
        MarketRepay = "market_repay",
        /// A limit order for which Gate borrows what the balance lacks.
        LimitBorrow = "limit_borrow",
        /// A market order for which Gate borrows what the balance lacks.
        MarketBorrow = "market_borrow",
        /// A limit order with both the loan and the repayment.
        LimitBorrowRepay = "limit_borrow_repay",
        /// A market order with both the loan and the repayment.
        MarketBorrowRepay = "market_borrow_repay",
    }
}
