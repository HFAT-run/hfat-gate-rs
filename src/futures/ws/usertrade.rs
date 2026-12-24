//! [`Usertrade`], an element of the data of `futures.usertrades`.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::TradeRole;

/// One fill of the account, on [`Channel::Usertrades`](super::Channel::Usertrades).
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#user-trades-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Usertrade {
    /// The id of the fill.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub id: u64,
    /// The id of the order of the fill, the [`id`](super::Order::id) of the order.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub order_id: u64,
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The size of the fill. Gate's page does not state what its sign means.
    ///
    /// - unit: contracts.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub size: Decimal,
    /// The price of the fill, in the quote currency.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub price: Decimal,
    /// Whether the account was the maker or the taker.
    pub role: Field<TradeRole>,
    /// The fee deducted.
    pub fee: Field<Decimal>,
    /// The points used to deduct the fee.
    pub point_fee: Field<Decimal>,
    /// Gate's "Close size". Its example lacks the key.
    ///
    /// - unit: contracts.
    pub close_size: Field<Decimal>,
    /// The information that the user set on the order, which starts with `t-`, or a word of Gate for
    /// the source of the order, for example `web`, `api`, `auto_deleveraging` or `liquidation`.
    pub text: Field<String>,
    /// Gate's "Amend note".
    pub amend_text: Field<String>,
    /// Gate's "Business info".
    pub biz_info: Field<String>,
    /// The time of the fill.
    ///
    /// - unit: seconds since 1970-01-01 UTC.
    pub create_time: Field<u64>,
    /// The time of the fill.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub create_time_ms: Field<u64>,
    /// The time of the fill, on a connection with
    /// [`with_microsecond_time`](super::FuturesWebSocket::with_microsecond_time).
    ///
    /// - unit: microseconds since 1970-01-01 UTC.
    pub create_time_us: Field<u64>,
}
