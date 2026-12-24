//! [`Ticker`], the data of `spot.tickers`.

use hfat_core::lenient::decimal_from_str_or_number;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The last price and the 24-hour statistics of one currency pair, on
/// [`Channel::Tickers`](super::Channel::Tickers).
///
/// - unit: a price is in the quote currency.
///
/// `S` is the type of the name of the currency pair. A program with a decoder of its own can choose
/// `&str`.
///
/// verify: the fields are those of the channel `spot.tickers` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/ws/en/>. `high_24h` and `low_24h` are
/// from recorded messages (sourced 2026-08-11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Ticker<S = String> {
    /// The currency pair, for example `BTC_USDT`.
    pub currency_pair: S,
    /// The price of the last trade.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub last: Decimal,
    /// The price of the best ask.
    pub lowest_ask: Field<Decimal>,
    /// The price of the best bid.
    pub highest_bid: Field<Decimal>,
    /// The change of the price in the last 24 hours.
    ///
    /// - unit: percent, so `0.95` is 0.95 %.
    pub change_percentage: Field<Decimal>,
    /// The volume of the last 24 hours, in the base currency.
    pub base_volume: Field<Decimal>,
    /// The volume of the last 24 hours, in the quote currency.
    pub quote_volume: Field<Decimal>,
    /// The highest price of the last 24 hours.
    pub high_24h: Field<Decimal>,
    /// The lowest price of the last 24 hours.
    pub low_24h: Field<Decimal>,
}
