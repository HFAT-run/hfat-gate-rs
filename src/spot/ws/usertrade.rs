//! [`Usertrade`], an element of the data of `spot.usertrades`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use super::TradeMode;
use crate::spot::enums::{TradeRole, TradeSide};

/// One fill of the account, on [`Channel::Usertrades`](super::Channel::Usertrades).
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/apiv4/ws/en/#user-trades-channel>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Usertrade {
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
    /// The fee deducted, in `fee_currency`.
    pub fee: Field<Decimal>,
    /// The currency of `fee`. Gate's example lacks the key.
    pub fee_currency: Field<String>,
    /// The points used to deduct the fee.
    pub point_fee: Field<Decimal>,
    /// The GT used to deduct the fee.
    pub gt_fee: Field<Decimal>,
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
