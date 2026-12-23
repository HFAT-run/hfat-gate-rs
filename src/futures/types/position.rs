//! The futures position, as the position reads of the futures market return it.

use hfat_core::lenient::{decimal_from_str_or_number, option_decimal_from_str_or_number};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{HedgeStatus, PositionMarginMode, PositionSide};
use hfat_core::lenient::option_whole_number_from_str_or_number;

/// One position of one contract, as
/// [`Futures::list_futures_positions`](crate::futures::Futures::list_futures_positions) and
/// [`Futures::get_futures_position`](crate::futures::Futures::get_futures_position) return it.
///
/// - unit: a price is in the quote currency, an amount of margin or profit is in the settlement
///   currency, and `size` is a number of contracts.
///
/// A row exists for every contract that the account has ever traded, and a flat one carries
/// `size` `0` (sourced 2026-10-28). Several fields carry a sentinel and not a value: `leverage`
/// `0` in cross margin, `liq_price` `0` without a liquidation level, `adl_ranking` `6` and
/// `open_time` `0` without an open position. The field docs say which, and the crate keeps the
/// sentinel as Gate sent it.
///
/// verify: the field names are those of the vendor's model `Position`, the response table of the
/// operations that list the positions and query a single position on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>. Only `size` is required here, because
/// it is the one field that Gate's model marks as required, and a required field that one row
/// leaves out would fail every position of the list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Position {
    /// A key that Gate's table of the position does not list. A live answer carried a whole
    /// number in it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The user id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user: Option<u64>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The size of the position, positive for a long position and negative for a short one.
    ///
    /// Gate writes it as text, fractional on a contract with `enable_decimal` set, and `0` on a
    /// flat row (sourced 2026-10-28).
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// The leverage of an isolated position. Gate states that `0` means cross margin, and that the
    /// leverage of cross margin is in [`cross_leverage_limit`](Self::cross_leverage_limit).
    ///
    /// Gate states that [`lever`](Self::lever) gradually replaces this field.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub leverage: Option<Decimal>,
    /// The risk limit of the position.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub risk_limit: Option<Decimal>,
    /// The largest leverage that the current value of the position permits. Gate states that the
    /// higher the value, the lower this leverage.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub leverage_max: Option<Decimal>,
    /// The maintenance margin rate of the risk limit that the current size falls in.
    ///
    /// Gate states that the maintenance margin is tiered, so the rate that the position requires
    /// is [`average_maintenance_rate`](Self::average_maintenance_rate).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub maintenance_rate: Option<Decimal>,
    /// The value of the position, in the settlement currency.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub value: Option<Decimal>,
    /// The margin of the position.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub margin: Option<Decimal>,
    /// The entry price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub entry_price: Option<Decimal>,
    /// The estimated liquidation price. Gate states that it is for reference only, and that the
    /// liquidation follows the maintenance margin rate of the position or the maintenance margin
    /// level of the account.
    ///
    /// none: `0` means that the position has no liquidation level (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub liq_price: Option<Decimal>,
    /// The current mark price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub mark_price: Option<Decimal>,
    /// The initial margin of the position.
    ///
    /// none: a classic account carries `0` (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub initial_margin: Option<Decimal>,
    /// The maintenance margin of the position.
    ///
    /// none: a classic account carries `0` (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub maintenance_margin: Option<Decimal>,
    /// The unrealised profit and loss.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub unrealised_pnl: Option<Decimal>,
    /// Gate's "the sum of all cash flows generated by this position, including settlement of
    /// closing positions, settlement of funding fees, and transaction fee expenses".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub realised_pnl: Option<Decimal>,
    /// The part of [`realised_pnl`](Self::realised_pnl) that closing the position settled.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_pnl: Option<Decimal>,
    /// The part of [`realised_pnl`](Self::realised_pnl) that the funding fees make.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_fund: Option<Decimal>,
    /// The part of [`realised_pnl`](Self::realised_pnl) that the trading fees make.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_fee: Option<Decimal>,
    /// A key that Gate's table of the position does not list. A live answer carried decimal text
    /// in it beside `pnl_fee` (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_dividend: Option<Decimal>,
    /// The total realised profit and loss of the closed positions of the contract.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub history_pnl: Option<Decimal>,
    /// The profit and loss of the last close of the position.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub last_close_pnl: Option<Decimal>,
    /// The realised profit and loss in points.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub realised_point: Option<Decimal>,
    /// The historical realised profit and loss in points.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub history_point: Option<Decimal>,
    /// The auto-deleveraging rank, from `1`, the highest, to `5`, the lowest.
    ///
    /// none: Gate states that `6` is the special case of no position held or a position in
    /// liquidation, so it is not a sixth rank.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub adl_ranking: Option<u64>,
    /// The number of open orders of the contract.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub pending_orders: Option<u64>,
    /// The current close order.
    ///
    /// none: Gate sends `null` when the position has no close order.
    pub close_order: Option<PositionCloseOrder>,
    /// The mode of the position: one-way, or the long or the short side in hedge mode.
    pub mode: Option<PositionSide>,
    /// The leverage of cross margin.
    ///
    /// Gate states that [`lever`](Self::lever) gradually replaces this field.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub cross_leverage_limit: Option<Decimal>,
    /// The time of the last update, in seconds.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_time: Option<u64>,
    /// Gate's "Update ID. The value increments by 1 each time the position is updated".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub update_id: Option<u64>,
    /// The time the position was first opened, in seconds.
    ///
    /// none: a row without an open position carries `0` (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub open_time: Option<u64>,
    /// The id of the risk limit table.
    pub risk_limit_table: Option<String>,
    /// The average maintenance margin rate.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub average_maintenance_rate: Option<Decimal>,
    /// The id of the position of a sub-account.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub pid: Option<u64>,
    /// The margin mode of the position. It is the field that says whether a position is in cross
    /// or isolated margin, because `leverage` reads `0` in cross margin.
    pub pos_margin_mode: Option<PositionMarginMode>,
    /// The current leverage of the position, in isolated and in cross margin. Gate states that it
    /// gradually replaces [`leverage`](Self::leverage) and
    /// [`cross_leverage_limit`](Self::cross_leverage_limit).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub lever: Option<Decimal>,
    /// The hedging status of the position under Gate's Delta-neutral strategy.
    ///
    /// none: a position of an account that does not use the strategy carries no key.
    pub hedge_status: Option<HedgeStatus>,
    /// The hedged size of the position under the Delta-neutral strategy.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub hedged_size: Option<Decimal>,
    /// The unhedged size of the position under the Delta-neutral strategy. Gate defines it as
    /// `max(abs(size) - abs(hedged_size), 0)`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub unhedged_size: Option<Decimal>,
    /// A key that Gate's table of the position does not list. A live answer carried decimal text
    /// in it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub voucher_size: Option<Decimal>,
    /// As for [`voucher_size`](Self::voucher_size).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub voucher_margin: Option<Decimal>,
    /// A key that Gate's table of the position does not list. A live answer carried a whole
    /// number in it (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub voucher_id: Option<u64>,
    /// A key that Gate's table of the position does not list. A live answer carried a JSON
    /// boolean in it (sourced 2026-10-30), and Gate states no meaning for it.
    pub liq_lock: Option<bool>,
    /// A field that Gate's table of the position does not list. Gate's answers carried it as the
    /// empty string on every row (sourced 2026-08-26), so the crate keeps it as text and states no
    /// meaning.
    pub trade_long_size: Option<String>,
    /// As for [`trade_long_size`](Self::trade_long_size).
    pub trade_short_size: Option<String>,
}

/// The close order of a [`Position`], in `close_order`.
///
/// verify: the field names are those of `close_order` in the response table of the position on
/// the vendor's page <https://www.gate.com/docs/developers/apiv4/en/#futures>, which marks none of
/// them as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PositionCloseOrder {
    /// The id of the order. Gate writes a futures order id as an integer.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The price of the order.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// Whether the close order comes from a liquidation.
    pub is_liq: Option<bool>,
}
