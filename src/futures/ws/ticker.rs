//! [`Ticker`], an element of the data of `futures.tickers`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::unknown_token_enum;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The prices, the funding and the 24-hour statistics of one contract, on
/// [`Channel::Tickers`](super::Channel::Tickers).
///
/// - unit: a price is in the quote currency and a rate is a fraction, so `0.0001` is 0.01 %.
///
/// `S` is the type of the contract name. A program with a decoder of its own can choose `&str`.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#tickers-notification>. That table lacks
/// `funding_interval`, `funding_offset`, `funding_next_apply`, `volume_24_btc` and `volume_24_usd`,
/// which recorded messages carry (sourced 2026-12-23).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Ticker<S = String> {
    /// The contract, for example `BTC_USDT`.
    pub contract: S,
    /// The price of the last trade.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub last: Decimal,
    /// The mark price.
    pub mark_price: Field<Decimal>,
    /// The index price.
    pub index_price: Field<Decimal>,
    /// The funding rate.
    pub funding_rate: Field<Decimal>,
    /// The indicative funding rate of the next period. Gate marks the field deprecated and points
    /// to `funding_rate`.
    pub funding_rate_indicative: Field<Decimal>,
    /// The time between two fundings.
    ///
    /// - unit: seconds, for example `28800` for 8 hours.
    pub funding_interval: Field<u64>,
    /// A value that Gate does not describe. It is `0` in every recorded message (sourced
    /// 2026-12-23).
    pub funding_offset: Field<Decimal>,
    /// The time of the next funding.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub funding_next_apply: Field<u64>,
    /// The open interest. Gate glosses it as "Total size".
    ///
    /// - unit: contracts.
    pub total_size: Field<Decimal>,
    /// The volume of the last 24 hours.
    ///
    /// - unit: contracts.
    pub volume_24h: Field<Decimal>,
    /// The volume of the last 24 hours, in the base currency.
    pub volume_24h_base: Field<Decimal>,
    /// The volume of the last 24 hours, in the quote currency.
    pub volume_24h_quote: Field<Decimal>,
    /// The volume of the last 24 hours, in the settlement currency.
    pub volume_24h_settle: Field<Decimal>,
    /// The volume of the last 24 hours in BTC. Gate marks the field deprecated.
    ///
    /// - none: every recorded message lacks the key (sourced 2026-12-23). The vendor's example
    ///   prints it.
    pub volume_24h_btc: Field<Decimal>,
    /// The volume of the last 24 hours in USD, as for `volume_24h_btc`.
    pub volume_24h_usd: Field<Decimal>,
    /// The key that recorded messages carry for contracts settled in BTC in place of
    /// `volume_24h_btc` (sourced 2026-12-23).
    pub volume_24_btc: Field<Decimal>,
    /// The key that recorded messages carry for contracts settled in BTC in place of
    /// `volume_24h_usd` (sourced 2026-12-23).
    pub volume_24_usd: Field<Decimal>,
    /// The lowest price of the last 24 hours.
    pub low_24h: Field<Decimal>,
    /// The highest price of the last 24 hours.
    pub high_24h: Field<Decimal>,
    /// The change of the price over the window that `change_from` names.
    ///
    /// - unit: percent, so `0.95` is 0.95 %.
    pub change_percentage: Field<Decimal>,
    /// The change of the price over the same window, as an amount.
    pub change_price: Field<Decimal>,
    /// The window of `change_percentage` and `change_price`, for example `24h`.
    pub change_from: Field<String>,
    /// The kind of price of the ticker.
    pub price_type: Field<TickerPriceType>,
    /// The exchange rate between the base currency and the settlement currency of a quanto
    /// contract.
    ///
    /// - none: the contract is not a quanto contract. Gate then writes an empty string.
    pub quanto_base_rate: Field<Decimal>,
    /// Whether the ticker is the first one of the connection.
    ///
    /// - none: Gate states that it leaves the key out in every later push. Recorded messages also
    ///   lack it in the first push (sourced 2026-12-23).
    pub event_type: Field<TickerEventType>,
    /// The time at which Gate generated the ticker.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub t: Field<u64>,
    /// The same time, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub t_us: Field<u64>,
}

unknown_token_enum! {
    /// The kind of price in `price_type` of a [`Ticker`].
    ///
    /// verify: the row `price_type` of the table that [`Ticker`] names.
    pub enum TickerPriceType {
        /// The price of the last trade.
        Last = "last",
        /// The mark price.
        Mark = "mark",
        /// The index price.
        Index = "index",
    }
}

unknown_token_enum! {
    /// The `event_type` of a [`Ticker`].
    ///
    /// verify: the row `event_type` of the table that [`Ticker`] names.
    pub enum TickerEventType {
        /// "snapshot on first push after connect". A recorded connection carried it in a later push
        /// too (sourced 2026-08-11).
        Snapshot = "snapshot",
    }
}
