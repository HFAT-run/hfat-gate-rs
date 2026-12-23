//! The response objects that several futures endpoints return.
//!
//! - unit: a time is a count of seconds since 1970-01-01 UTC, a size is a number of contracts, and
//!   a rate is a fraction, so `0.0003` is 0.03 %.
//!
//! [`Contract`] is the contract of the market data reads, [`Position`] the position of the
//! signed position reads, [`FuturesOrder`] the order of the signed order reads, and
//! [`FuturesPriceTriggeredOrder`] the order of the price-triggered order routes, and
//! [`TrailOrder`] the order of the trail order routes, with the envelopes
//! [`TrailOrderDetailResponse`] and [`TrailOrderListAnswer`].

use hfat_core::lenient::{decimal_from_str_or_number, option_decimal_from_str_or_number};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{ContractCategory, ContractStatus, ContractType, MarkType};
use hfat_core::lenient::{option_whole_number_from_str_or_number, whole_number_from_str_or_number};

mod order;
mod position;
mod price_triggered_order;
mod trail_order;

pub use order::FuturesOrder;
pub use position::{Position, PositionCloseOrder};
pub use price_triggered_order::{
    FuturesInitialOrder, FuturesPriceMmrTrigger, FuturesPriceStopTrigger, FuturesPriceTrigger,
    FuturesPriceTriggeredOrder,
};
pub use trail_order::{
    TrailOrder, TrailOrderDetailResponse, TrailOrderListAnswer, TrailOrderListResponse,
    TrailOrderResponse,
};

/// One futures contract, as
/// [`Futures::list_futures_contracts`](crate::futures::Futures::list_futures_contracts) and
/// [`Futures::get_futures_contract`](crate::futures::Futures::get_futures_contract) return it.
///
/// Gate types `order_size_min`, `order_size_max`, `position_size` and `trade_size` as whole
/// numbers. The client sends `X-Gate-Size-Decimal: 1`, and Gate then writes them as decimal text,
/// for example `0.1` on a contract with `enable_decimal` set (sourced 2026-10-28), so they are
/// `Decimal`.
///
/// verify: the field names are those of the response table of the contract on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, and the recorded
/// answers of the crate's tests carry each of them except `delisting_time` and `delisted_time`.
/// A field is required only where Gate's tables of both endpoints mark it as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the type mirrors the answer of Gate, which sends independent flags"
)]
pub struct Contract {
    /// The contract, for example `BTC_USDT`.
    pub name: String,
    /// The kind of the contract.
    pub r#type: ContractType,
    /// The amount of the base currency that one contract represents.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub quanto_multiplier: Decimal,
    /// The minimum leverage of the contract.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub leverage_min: Decimal,
    /// The maximum leverage of the contract.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub leverage_max: Decimal,
    /// The maintenance margin rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub maintenance_rate: Decimal,
    /// How Gate derives the mark price.
    pub mark_type: MarkType,
    /// The mark price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub mark_price: Decimal,
    /// The index price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub index_price: Decimal,
    /// The last trading price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub last_price: Decimal,
    /// The step of the price of an order.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub order_price_round: Decimal,
    /// The step of the mark price.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub mark_price_round: Decimal,
    /// The smallest size of an order.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub order_size_min: Decimal,
    /// The largest size of an order.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub order_size_max: Decimal,
    /// The base risk limit. Gate marks the field deprecated and points to the risk limit tiers of
    /// the contract.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub risk_limit_base: Decimal,
    /// The step of the risk limit. Gate marks the field deprecated.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub risk_limit_step: Decimal,
    /// The maximum risk limit. Gate marks the field deprecated.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub risk_limit_max: Decimal,
    /// The time between two fundings.
    ///
    /// unit: seconds, for example `28800` for 8 hours.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub funding_interval: u64,
    /// The funding rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_rate: Decimal,
    /// The indicative funding rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_rate_indicative: Decimal,
    /// The limit of the funding rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_rate_limit: Decimal,
    /// The cap ratio of the funding.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_cap_ratio: Decimal,
    /// The time of the next funding.
    ///
    /// Gate types the field as a whole number in one table and as a number in the other, so it is
    /// a `Decimal`.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_next_apply: Decimal,
    /// The impact value of the funding.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub funding_impact_value: Decimal,
    /// The maker fee rate. A negative rate is a rebate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub maker_fee_rate: Decimal,
    /// The taker fee rate.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub taker_fee_rate: Decimal,
    /// The trading status of the contract.
    pub status: ContractStatus,
    /// Whether the contract is being delisted.
    pub in_delisting: bool,
    /// The largest deviation of the price of an order from the mark price, as a fraction.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub order_price_deviate: Decimal,
    /// The largest slippage of a market order, which Gate computes from the latest market price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub market_order_slip_ratio: Option<Decimal>,
    /// The largest size of a market order.
    ///
    /// none: Gate states that the default value is `0`, and that `order_size_max` then limits a
    /// market order. So `Some(0)` means that `order_size_max` applies.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub market_order_size_max: Option<Decimal>,
    /// The largest number of open orders.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub orders_limit: u64,
    /// The leverage of a voucher.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub voucher_leverage: Option<Decimal>,
    /// The default leverage in cross margin.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub cross_leverage_default: Decimal,
    /// The asset class of the contract.
    pub contract_type: Option<ContractCategory>,
    /// Whether the contract is a pre-market contract.
    pub is_pre_market: Option<bool>,
    /// The time at which the contract was launched.
    ///
    /// Gate's text calls it the expiry time of the contract. Gate's answers carry the time at which
    /// a perpetual contract was listed, for example `1574035200` on `BTC_USDT`, equal to its
    /// `create_time` (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub launch_time: Option<u64>,
    /// Whether a bonus is enabled.
    pub enable_bonus: Option<bool>,
    /// Whether the portfolio margin account is enabled.
    pub enable_credit: Option<bool>,
    /// Whether the contract activates the circuit breaker of the mark price, which Gate announces
    /// in advance for a newly launched contract.
    pub enable_circuit_breaker: Option<bool>,
    /// A value that Gate's response tables do not describe. Gate's answers carry `0` on every
    /// contract (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub funding_offset: Option<Decimal>,
    /// The interest rate that Gate uses in the funding rate of a perpetual contract.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub interest_rate: Option<Decimal>,
    /// Whether the size of an order can be a decimal. With `false`, the size is a whole number.
    pub enable_decimal: Option<bool>,
    /// The commission rate for a referrer.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub ref_rebate_rate: Option<Decimal>,
    /// The trading fee discount for a referred user.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub ref_discount_rate: Option<Decimal>,
    /// A count that Gate's response tables do not describe, next to `long_users`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub short_users: Option<Decimal>,
    /// A count that Gate's response tables do not describe, next to `short_users`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub long_users: Option<Decimal>,
    /// The time of the last change of the configuration of the contract.
    ///
    /// Gate types the field as a number, so it is a `Decimal`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub config_change_time: Option<Decimal>,
    /// The time at which the contract was created.
    ///
    /// Gate types the field as a number, so it is a `Decimal`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The size traded over the history of the contract.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub trade_size: Option<Decimal>,
    /// The open interest of the contract.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub position_size: Decimal,
    /// The id of the last trade.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub trade_id: u64,
    /// The id of the last update of the order book.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub orderbook_id: u64,
    /// The time at which the contract enters the state in which it only reduces positions.
    ///
    /// none: Gate's answers leave the key out on a contract whose delisting is not scheduled
    /// (sourced 2026-10-28).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub delisting_time: Option<u64>,
    /// The time at which the contract is delisted.
    ///
    /// none: as for [`delisting_time`](Self::delisting_time).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub delisted_time: Option<u64>,
}
