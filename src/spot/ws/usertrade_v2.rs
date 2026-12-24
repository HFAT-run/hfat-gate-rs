//! [`UsertradeV2`], an element of the data of `spot.usertrades_v2`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use super::TradeMode;
use crate::spot::enums::{TradeRole, TradeSide};

/// One fill of the account, on [`Channel::UsertradesV2`](super::Channel::UsertradesV2).
///
/// It is a [`Usertrade`](super::Usertrade) without the fee.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#user-trades-channel-v2-lite>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct UsertradeV2 {
    /// The id of the fill. Gate glosses it as "All Market Trade ID".
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The id of the fill in its market. Gate glosses it as "Continuous Growth within a Single Market
    /// ID".
    pub id_market: Field<u64>,
    /// The id of the order of the fill, the [`id`](super::Order::id) of the order.
    pub order_id: String,
    /// The user id.
    pub user_id: Field<u64>,
    /// The currency pair, for example `BTC_USDT`. For a unified order book it is the nominal market,
    /// and `stock` and `money` name the currencies that the fill uses.
    pub currency_pair: String,
    /// The base currency that the fill uses.
    pub stock: Field<String>,
    /// The quote currency that the fill uses.
    pub money: Field<String>,
    /// Which sides of the fill are unified.
    pub trade_mode: Field<TradeMode>,
    /// Whether the order of the account bought or sold.
    pub side: TradeSide,
    /// The amount of the fill.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub amount: Decimal,
    /// The price of the fill.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub price: Decimal,
    /// Whether the account was the maker or the taker.
    pub role: Field<TradeRole>,
    /// The information that the user set on the order. Gate's example prints `apiv4`.
    pub text: Field<String>,
    /// The time of the fill.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub create_time: Field<u64>,
    /// The time of the fill. Gate writes a higher precision as decimal places.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub create_time_ms: Field<Decimal>,
    /// The time of the fill, as for [`Order::create_time_us`](super::Order::create_time_us).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub create_time_us: Field<u64>,
}
