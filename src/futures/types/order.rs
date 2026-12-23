//! The futures order, as the order reads and writes of the futures market return it.

use hfat_core::lenient::option_decimal_from_str_or_number;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{
    ActionMode, AutoSize, FinishAs, OrderStatus, PositionMarginMode, StpAct, TimeInForce,
};
use hfat_core::lenient::{option_whole_number_from_str_or_number, whole_number_from_str_or_number};

/// One futures order, as [`Futures::get_futures_order`](crate::futures::Futures::get_futures_order),
/// [`Futures::list_futures_orders`](crate::futures::Futures::list_futures_orders),
/// [`Futures::create_futures_order`](crate::futures::Futures::create_futures_order),
/// [`Futures::cancel_futures_order`](crate::futures::Futures::cancel_futures_order) and
/// [`Futures::cancel_all_futures_orders`](crate::futures::Futures::cancel_all_futures_orders)
/// return it.
///
/// - unit: a time is a count of seconds since 1970-01-01 UTC with a fraction, a price is in the
///   quote currency, and `size`, `left` and `iceberg` are numbers of contracts.
///
/// `size` and `left` are signed: positive on a buy and negative on a sell. The filled size is
/// `|size - left|`. Gate states that a price of `0` with `tif` `ioc` is a market order. The
/// flags that describe the order are [`is_close`](Self::is_close) and
/// [`is_reduce_only`](Self::is_reduce_only). [`close`](Self::close) and
/// [`reduce_only`](Self::reduce_only) carry the names of the request.
///
/// verify: the field names are those of the vendor's model `FuturesOrder`, the response table of
/// the futures order on the vendor's page <https://www.gate.com/docs/developers/apiv4/en/#futures>.
/// Gate marks `id`, `contract`, `size` and `price` as required. Only `id` is required here,
/// because the crate's tests hold no recorded answer of these routes, and a required field that
/// one order leaves out would fail every order of a list. An answer of `action_mode` `ACK`
/// carries only the key fields of the order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesOrder {
    /// The id of the order. Gate writes it as a JSON integer, and it can exceed the integers that
    /// a 64-bit float holds exactly. The client also reads it from text.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The user id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user: Option<u64>,
    /// The time the order was created.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The time the order was last changed.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub update_time: Option<Decimal>,
    /// The time the order finished.
    ///
    /// none: Gate leaves the key out while the order is open.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub finish_time: Option<Decimal>,
    /// How the order finished.
    ///
    /// none: Gate leaves the key out while the order is open, so `None` says nothing about how
    /// the order ends.
    pub finish_as: Option<FinishAs>,
    /// The state of the order.
    pub status: Option<OrderStatus>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The size of the order, positive on a buy and negative on a sell. Gate states that an
    /// order that closes a position carries `0`.
    ///
    /// Gate writes it as text, fractional on a contract with `enable_decimal` set.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub size: Option<Decimal>,
    /// The size that an iceberg order displays. Gate states that a normal order carries `0`, and
    /// that the hidden part is charged the taker fee.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub iceberg: Option<Decimal>,
    /// The price of the order. A market order carries `0`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// The request field that closes the position with `size` `0`. Gate lists it in its table of
    /// the order, and [`is_close`](Self::is_close) says whether the order closes a position.
    pub close: Option<bool>,
    /// Whether the order closes a position.
    pub is_close: Option<bool>,
    /// The request field that makes the order reduce only. Gate lists it in its table of the
    /// order, and [`is_reduce_only`](Self::is_reduce_only) says whether the order reduces only.
    pub reduce_only: Option<bool>,
    /// Whether the order only reduces a position.
    pub is_reduce_only: Option<bool>,
    /// Whether the order comes from a liquidation.
    pub is_liq: Option<bool>,
    /// The time in force of the order.
    pub tif: Option<TimeInForce>,
    /// The size left to fill, with the sign of [`size`](Self::size).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub left: Option<Decimal>,
    /// The fill price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fill_price: Option<Decimal>,
    /// The custom information of the order. A value that the user set starts with `t-`.
    ///
    /// Gate also writes reserved values that say how the order was created, for example `web`,
    /// `api` and `app`, and values such as `auto_deleveraging`, `liquidation`, `liq-xxx`,
    /// `hedge-liq-xxx`, `pm_liquidate`, `comb_margin_liquidate`, `scm_liquidate`, `insurance` and
    /// `clear` for the orders that Gate places itself.
    pub text: Option<String>,
    /// The taker fee rate.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub tkfr: Option<Decimal>,
    /// The maker fee rate.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub mkfr: Option<Decimal>,
    /// The user id of the referrer.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub refu: Option<u64>,
    /// The side of a position in hedge mode that the order closes, with `size` `0`.
    pub auto_size: Option<AutoSize>,
    /// The self-trade prevention group of the order. Two orders with the same non-zero `stp_id`
    /// do not trade with each other.
    ///
    /// none: Gate states that an order outside every group carries `0`.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub stp_id: Option<u64>,
    /// The self-trade prevention action of the order.
    pub stp_act: Option<StpAct>,
    /// The custom data that the user remarked when amending the order.
    pub amend_text: Option<String>,
    /// A key that Gate's table of the order does not list. A live answer carried a JSON string in
    /// it (sourced 2026-10-30), and Gate states no meaning for it.
    ///
    /// Observed, and not documented by Gate: for an order sent with a Channel ID, the answer of
    /// [`Futures::create_futures_order`](crate::futures::Futures::create_futures_order) carried
    /// `ch:<Channel ID>,` followed by more text in it (sourced 2026-11-09).
    pub biz_info: Option<String>,
    /// A key that Gate's table of the order does not list. A live answer carried a whole number
    /// in it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_id: Option<u64>,
    /// A key that Gate's table of the order does not list. A live answer carried decimal text in
    /// it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl: Option<Decimal>,
    /// As for [`pnl`](Self::pnl).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_margin: Option<Decimal>,
    /// A key that Gate's table of the order does not list. A live answer carried a JSON string in
    /// it (sourced 2026-10-30). Gate lists no value set for it in this table, so the crate keeps
    /// the text.
    pub bbo: Option<String>,
    /// A key that Gate's table of the order does not list. A live answer carried decimal text in
    /// it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub leverage: Option<Decimal>,
    /// The id of the position.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub pid: Option<u64>,
    /// The largest slippage of a market order. Gate states that without it the setting of the
    /// contract applies.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub market_order_slip_ratio: Option<Decimal>,
    /// The margin mode of the position. Gate states that the field is passed only in the simple
    /// split position mode.
    pub pos_margin_mode: Option<PositionMarginMode>,
    /// The processing mode of the request that placed the order.
    pub action_mode: Option<ActionMode>,
    /// The take-profit trigger price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub tpsl_tp_trigger_price: Option<Decimal>,
    /// The stop-loss trigger price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub tpsl_sl_trigger_price: Option<Decimal>,
    /// The best-bid-offer type of the take profit. Gate's text names no value set.
    pub tpsl_tp_bbo_type: Option<String>,
    /// The best-bid-offer type of the stop loss. Gate's text names no value set.
    pub tpsl_sl_bbo_type: Option<String>,
    /// A value that Gate's table of the order does not list. Gate's examples of the order routes
    /// print it, for example `64112.2099000000005`, with no gloss.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub order_value: Option<Decimal>,
    /// As for [`order_value`](Self::order_value).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub trade_value: Option<Decimal>,
}
