//! The response objects that several spot endpoints return.
//!
//! - unit: a time is a count of seconds since 1970-01-01 UTC.

use hfat_core::lenient::{decimal_from_str_or_number, option_decimal_from_str_or_number};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::spot::enums::{CurrencyCategory, CurrencyPairType, TradeRole, TradeSide, TradeStatus};

mod order;
mod price_triggered_order;

pub use order::{Order, OrderStopPrices};
pub use price_triggered_order::{SpotPricePutOrder, SpotPriceTrigger, SpotPriceTriggeredOrder};

/// One currency pair of the spot market, as [`Spot::list_currency_pairs`](crate::spot::Spot::list_currency_pairs)
/// and [`Spot::get_currency_pair`](crate::spot::Spot::get_currency_pair) return it.
///
/// verify: the field names are those of the response table of the currency pair on the vendor's
/// page <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, and the recorded
/// answer of the crate's tests carries each of them. `trade_bases` is not in that table, and its
/// field doc states where it comes from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct CurrencyPair {
    /// The currency pair, written `BASE_QUOTE`, for example `BTC_USDT`.
    pub id: String,
    /// The base currency.
    pub base: String,
    /// The name of the base currency, for example `Bitcoin`.
    pub base_name: String,
    /// The quote currency.
    pub quote: String,
    /// The name of the quote currency, for example `Tether`.
    pub quote_name: String,
    /// The quote currencies that the unified market supports for this pair.
    ///
    /// none: Gate states that `null` means that the market does not support unified quote
    /// currencies. An absent key reads as `None` too. The recorded answers of 2026-10-28 carry an
    /// empty array on most pairs, which Gate's text does not describe.
    pub trade_quotes: Option<Vec<String>>,
    /// A key that Gate's reference did not state on 2026-12-23. A live answer of that day carried
    /// it on `PG_USDT` as an array of currency codes: `PGG`, `PGON` and `PGX`
    /// (sourced 2026-12-23). Gate states no meaning for it.
    ///
    /// none: Gate sends the key on some pairs only.
    pub trade_bases: Option<Vec<String>>,
    /// The trading fee rate. Gate marks the field deprecated.
    ///
    /// unit: percent, so `0.2` is 0.2 %. Gate returns the rates of an account from the fee route
    /// of its wallet section.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub fee: Decimal,
    /// The smallest amount of the base currency that an order can trade.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub min_base_amount: Decimal,
    /// The smallest amount of the quote currency that an order can trade.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub min_quote_amount: Decimal,
    /// The largest amount of the base currency that an order can trade.
    ///
    /// none: Gate states that `null` means no limit. Gate also leaves the key out on many pairs,
    /// and an absent key reads as `None` too.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub max_base_amount: Option<Decimal>,
    /// The largest amount of the quote currency that an order can trade.
    ///
    /// none: Gate states that `null` means no limit.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub max_quote_amount: Option<Decimal>,
    /// The number of decimal places of an amount.
    pub amount_precision: u32,
    /// The number of decimal places of a price.
    pub precision: u32,
    /// How the pair can be traded.
    pub trade_status: TradeStatus,
    /// The time from which the pair can be sold. A pair that can already be sold may carry `0`.
    pub sell_start: u64,
    /// The time from which the pair can be bought. A pair that can already be bought may carry `0`.
    pub buy_start: u64,
    /// The time at which Gate plans to remove the pair.
    ///
    /// none: Gate sends the key only for a pair whose removal is scheduled.
    pub delisting_time: Option<u64>,
    /// The kind of the pair.
    pub r#type: CurrencyPairType,
    /// The link to the trading page of the pair on Gate's website.
    pub trade_url: String,
    /// Whether the pair is in Gate's special treatment (ST) risk assessment.
    pub st_tag: bool,
    /// Gate's "Maximum Quote Rise Percentage". Gate names no reference price for it.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub up_rate: Decimal,
    /// Gate's "Maximum Quote Decline Percentage". Gate names no reference price for it.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub down_rate: Decimal,
    /// A decimal value that Gate's response table does not describe. The answers of 2026-10-28
    /// carry it on every pair, for example `0.03` on `BTC_USDT`.
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub slippage: Decimal,
    /// The largest amount of the base currency that a market order can trade.
    ///
    /// none: Gate states that `null` and `0` both mean no limit, so `Some(0)` is no limit either.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub market_order_max_stock: Option<Decimal>,
    /// The largest amount of the quote currency that a market order can trade.
    ///
    /// none: Gate states that `null` and `0` both mean no limit, so `Some(0)` is no limit either.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub market_order_max_money: Option<Decimal>,
}

/// One currency, as [`Spot::list_currencies`](crate::spot::Spot::list_currencies) and
/// [`Spot::get_currency`](crate::spot::Spot::get_currency) return it.
///
/// verify: the field names are those of the response table of the currency on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, and the recorded answers of
/// the crate's tests carry each of them. Gate marks only `currency`, `delisted`,
/// `withdraw_disabled`, `deposit_disabled` and `trade_disabled` as required, so every other field is
/// an `Option`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the type mirrors the answer of Gate, which sends four independent flags"
)]
pub struct Currency {
    /// The currency, for example `BTC`.
    pub currency: String,
    /// The name of the currency, for example `Bitcoin`.
    pub name: Option<String>,
    /// Whether Gate has delisted the currency.
    pub delisted: bool,
    /// Whether withdrawal of the currency is disabled.
    pub withdraw_disabled: bool,
    /// Whether withdrawal of the currency is delayed. Gate marks the field deprecated.
    pub withdraw_delayed: Option<bool>,
    /// Whether deposit of the currency is disabled.
    pub deposit_disabled: bool,
    /// Whether trading of the currency is disabled.
    pub trade_disabled: bool,
    /// The fixed fee rate. Gate states that it is only for fixed rate currencies and not valid for
    /// normal currencies.
    ///
    /// none: Gate sends an empty string on every currency (sourced 2026-10-28), which reads as
    /// `None`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fixed_rate: Option<Decimal>,
    /// The main chain of the currency, for example `BTC`.
    ///
    /// none: Gate leaves the key out on some currencies.
    pub chain: Option<String>,
    /// Every chain on which the currency moves.
    pub chains: Option<Vec<CurrencyChain>>,
    /// The total supply of the currency.
    ///
    /// Gate types the field as a decimal in text. It sends `∞` for a currency without a limit
    /// (sourced 2026-10-28), so the field keeps the text that Gate sent, and a program parses it
    /// when it needs the number.
    ///
    /// none: Gate leaves the key out on many currencies.
    pub total_supply: Option<String>,
    /// The market capitalisation of the currency.
    ///
    /// none: Gate leaves the key out on many currencies.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub market_cap: Option<Decimal>,
    /// The categories of the currency. Most currencies carry an empty array.
    pub category: Option<Vec<CurrencyCategory>>,
    /// Gate's "Tokenized security information". `Some` does not say that the currency is a
    /// tokenized security: a recorded answer carried it on `BTC` too (sourced 2026-12-22).
    ///
    /// none: Gate leaves the key out on many currencies.
    pub tokenized_security_info: Option<TokenizedSecurityInfo>,
}

/// The `tokenized_security_info` of a [`Currency`].
///
/// verify: the field names are those of the member `tokenized_security_info` of the model
/// `Currency` in Gate's `OpenAPI` document, on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/>, the spot section. Gate marks none of them as
/// required, so every field is an `Option`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TokenizedSecurityInfo {
    /// Gate's "Underlying stock symbol for the stock token". A recorded answer carried the
    /// currency itself here for `BTC` (sourced 2026-12-22).
    pub underlying: Option<String>,
    /// Gate's "Latest split multiplier for the stock token". Gate states that it "applies only to
    /// stock tokens that have undergone a split": `2` for `AAPLX` means that two `AAPLX` tokens on
    /// Gate equal two `AAPL` shares or one on-chain `AAPLX` token.
    ///
    /// none: Gate sends an empty string on most currencies (sourced 2026-12-22), which reads as
    /// `None`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub current_multiplier: Option<Decimal>,
    /// Gate's "ISIN of the underlying stock".
    pub isin: Option<String>,
    /// Gate's "ISIN of the stock token".
    pub token_isin: Option<String>,
}

/// One chain of a [`Currency`], an element of `chains`.
///
/// verify: the field names are those of the `chains` rows of the response table of the currency on
/// the vendor's page <https://www.gate.com/docs/developers/apiv4/en/>, the spot section. Gate marks
/// none of them as required, so every field is an `Option`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct CurrencyChain {
    /// The name of the chain.
    pub name: Option<String>,
    /// The address of the token on the chain.
    ///
    /// none: Gate sends an empty string for a currency without a token address, for example a
    /// native coin, and the field keeps the empty string.
    pub addr: Option<String>,
    /// Whether withdrawal on the chain is disabled.
    pub withdraw_disabled: Option<bool>,
    /// Whether withdrawal on the chain is delayed.
    pub withdraw_delayed: Option<bool>,
    /// Whether deposit on the chain is disabled.
    pub deposit_disabled: Option<bool>,
}

/// One trade of the spot market, as [`Spot::list_spot_trades`](crate::spot::Spot::list_spot_trades)
/// returns it for the market and [`Spot::list_spot_my_trades`](crate::spot::Spot::list_spot_my_trades)
/// returns it for the account.
///
/// - unit: `create_time` is seconds and `create_time_ms` is milliseconds, both since 1970-01-01
///   UTC.
///
/// verify: the field names are those of the response tables of the trade on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/>, the spot section. The public route sends `id`,
/// `create_time`, `create_time_ms`, `currency_pair`, `side`, `amount`, `price` and `sequence_id`
/// (sourced 2026-10-28). The other fields belong to the account's own trades, which Gate documents
/// as not returned in public endpoints. Gate's table of the account's trades marks `id`,
/// `order_id`, `currency_pair`, `side`, `role`, `amount`, `price`, `fee`, `fee_currency` and
/// `create_time_ms` as required, and every field stays an `Option` because the public route leaves
/// some of them out.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct Trade {
    /// The id of the trade.
    pub id: Option<String>,
    /// The time of the trade in seconds.
    ///
    /// Gate types it as text and does not state that it is a whole number, so it is a `Decimal`
    /// and a fraction decodes. Gate's example and the recorded answers carry whole seconds as
    /// text (sourced 2026-10-28), and `create_time_ms` carries the part below a second.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The time of the trade in milliseconds.
    ///
    /// Gate writes it as text with six decimal places, for example `1793190102595.201000`, so it
    /// is a `Decimal` and not a whole number.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time_ms: Option<Decimal>,
    /// The currency pair, written `BASE_QUOTE`.
    pub currency_pair: Option<String>,
    /// Whether the order bought or sold.
    pub side: Option<TradeSide>,
    /// The role of the account in the trade.
    ///
    /// none: Gate does not return it in public endpoints.
    pub role: Option<TradeRole>,
    /// The amount of the base currency.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub amount: Option<Decimal>,
    /// The price of the trade.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// The id of the related order.
    ///
    /// none: Gate does not return it in public endpoints.
    pub order_id: Option<String>,
    /// The fee deducted, in `fee_currency`.
    ///
    /// none: Gate does not return it in public endpoints.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub fee: Option<Decimal>,
    /// The currency of the fee.
    ///
    /// none: Gate does not return it in public endpoints.
    pub fee_currency: Option<String>,
    /// The points used to deduct the fee.
    ///
    /// none: Gate does not return it in public endpoints.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub point_fee: Option<Decimal>,
    /// The GT used to deduct the fee.
    ///
    /// none: Gate does not return it in public endpoints.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub gt_fee: Option<Decimal>,
    /// The custom data that the user remarked when amending the order.
    pub amend_text: Option<String>,
    /// The consecutive id of the trade within one market.
    pub sequence_id: Option<String>,
    /// The custom information of the order.
    ///
    /// none: Gate does not return it in public endpoints.
    pub text: Option<String>,
    /// The total executed value.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub deal: Option<Decimal>,
    /// The quote currency that the trade used.
    pub trade_quote: Option<String>,
}
