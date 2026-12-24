//! [`Trade`], the data of `spot.trades` and `spot.trades_v2`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::unknown_code_enum;
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::spot::enums::TradeSide;

/// One public trade, on [`Channel::Trades`](super::Channel::Trades) and
/// [`Channel::TradesV2`](super::Channel::TradesV2).
///
/// `S` is the type of the name of the currency pair. A program with a decoder of its own can choose
/// `&str`.
///
/// verify: the fields are those of the channels `spot.trades` and `spot.trades_v2` on the vendor's
/// page <https://www.gate.com/docs/developers/apiv4/ws/en/>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Trade<S = String> {
    /// The id of the trade. Gate glosses it as "All Market Trade ID".
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The id of the trade in its market. Gate glosses it as "Continuous Growth within a Single
    /// Market ID".
    pub id_market: Field<u64>,
    /// The currency pair, for example `BTC_USDT`.
    pub currency_pair: S,
    /// The side of the taker.
    pub side: TradeSide,
    /// The amount of the trade, in the base currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub amount: Decimal,
    /// The price of the trade, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub price: Decimal,
    /// The range of trade ids in the market that the message covers, as `start-end`.
    pub range: Field<String>,
    /// The base currency of the trade. Gate glosses it as "Actual base asset used by this trade".
    pub stock: Field<String>,
    /// The quote currency of the trade. Gate glosses it as "Actual quote asset used by this trade".
    pub money: Field<String>,
    /// Which sides of the trade are unified.
    pub trade_mode: Field<TradeMode>,
    /// The time of the trade.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub create_time: Field<u64>,
    /// The time of the trade. Gate sends it as text and writes a higher precision as decimal places.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub create_time_ms: Field<Decimal>,
    /// The time of the trade, on a connection with
    /// [`with_microsecond_time`](super::SpotWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub create_time_us: Field<u64>,
}

unknown_code_enum! {
    /// The `trade_mode` of a [`Trade`]. Gate's text of the field does not say what "unified" means.
    ///
    /// verify: the row `trade_mode` of the channels that [`Trade`] names.
    pub enum TradeMode {
        /// A regular trade.
        Regular = 0 "regular",
        /// The quote side is unified.
        QuoteSideUnified = 1 "quote-side unified",
        /// The base side is unified.
        BaseSideUnified = 2 "base-side unified",
        /// Both sides are unified.
        BothSidesUnified = 3 "both sides unified",
    }
}
