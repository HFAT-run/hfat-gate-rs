//! [`ContractStats`], an element of the data of `futures.contract_stats`.

use hfat_core::lenient::whole_number_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The statistics of one contract for one interval, on
/// [`Channel::ContractStats`](super::Channel::ContractStats).
///
/// Gate's table and example show a list of them in a push. Every recorded push holds one object in
/// place of the list (sourced 2026-12-23), and [`Data::ContractStats`](super::Data::ContractStats)
/// holds a batch of one then. A program with a decoder of its own reads
/// [`Push<ContractStats>`](super::Push).
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#contract-stats-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct ContractStats {
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The time of the statistics.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub time: u64,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub time_us: Field<u64>,
    /// The mark price.
    ///
    /// - zero: every recorded push, also for a contract that trades (sourced 2026-12-23).
    pub mark_price: Field<Decimal>,
    /// A ratio of longs to shorts. Gate glosses it as "Long/short account number ratio", which fits
    /// the name of `lsr_account`.
    pub lsr_taker: Field<Decimal>,
    /// A ratio of longs to shorts. Gate glosses it as "Long/short taker size ratio", which fits the
    /// name of `lsr_taker`.
    pub lsr_account: Field<Decimal>,
    /// The size of the liquidated longs.
    ///
    /// - unit: contracts.
    pub long_liq_size: Field<Decimal>,
    /// The size of the liquidated longs, in the base currency.
    pub long_liq_amount: Field<Decimal>,
    /// The volume of the liquidated longs, in the quote currency.
    pub long_liq_usd: Field<Decimal>,
    /// The size of the liquidated shorts.
    ///
    /// - unit: contracts.
    pub short_liq_size: Field<Decimal>,
    /// The size of the liquidated shorts, in the base currency.
    pub short_liq_amount: Field<Decimal>,
    /// The volume of the liquidated shorts, in the quote currency.
    pub short_liq_usd: Field<Decimal>,
    /// The open interest.
    ///
    /// - unit: contracts.
    pub open_interest: Field<Decimal>,
    /// The open interest, in the quote currency.
    pub open_interest_usd: Field<Decimal>,
    /// The ratio of the long to the short accounts of the top traders.
    pub top_lsr_account: Field<Decimal>,
    /// The ratio of the long to the short positions of the top traders.
    pub top_lsr_size: Field<Decimal>,
}
