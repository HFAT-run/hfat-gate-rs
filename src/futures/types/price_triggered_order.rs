//! The futures price-triggered order, as the routes under `/api/v4/futures/{settle}/price_orders`
//! return it.

use hfat_core::lenient::{
    option_decimal_from_str_or_number, option_whole_number_from_str_or_number,
};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::{
    AutoSize, PositionMarginMode, PositionMode, PriceOrderFinishAs, PriceOrderStatus,
    PriceOrderTimeInForce, PriceOrderType, PriceTriggerPriceType, PriceTriggerRule,
    PriceTriggerStrategyType,
};

/// One futures price-triggered order: a trigger, and the order that Gate places when the trigger
/// fires.
///
/// [`Futures::create_futures_price_triggered_order`](crate::futures::Futures::create_futures_price_triggered_order),
/// [`Futures::list_futures_price_triggered_orders`](crate::futures::Futures::list_futures_price_triggered_orders),
/// [`Futures::get_futures_price_triggered_order`](crate::futures::Futures::get_futures_price_triggered_order),
/// [`Futures::cancel_futures_price_triggered_order`](crate::futures::Futures::cancel_futures_price_triggered_order)
/// and
/// [`Futures::cancel_all_futures_price_triggered_orders`](crate::futures::Futures::cancel_all_futures_price_triggered_orders)
/// return it.
///
/// - unit: `create_time` and `finish_time` are seconds since 1970-01-01 UTC.
///
/// verify: the field names are those of the model `FuturesPriceTriggeredOrder` on the vendor's
/// page <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, the
/// operations on price-triggered orders. The fields from `batch_id` on are not in Gate's table. A
/// recorded answer of the creation and two recorded reads of one order carried them
/// (sourced 2026-10-30), and each field doc says which carried it. Gate marks `initial` and
/// `trigger` as required. No field is required here, because a required field that one order
/// leaves out would fail every order of a list, and the creation is documented to answer only
/// `id` and `id_string`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesPriceTriggeredOrder {
    /// The order that Gate places when the trigger fires.
    pub initial: Option<FuturesInitialOrder>,
    /// The trigger.
    pub trigger: Option<FuturesPriceTrigger>,
    /// The id of the price-triggered order. It is not the id of a
    /// [`FuturesOrder`](super::FuturesOrder).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub id: Option<u64>,
    /// The same id as decimal text. Gate states that it avoids the loss of precision of a 64-bit
    /// integer in JavaScript.
    pub id_string: Option<String>,
    /// The user id.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub user: Option<u64>,
    /// The time the price-triggered order was created.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub create_time: Option<Decimal>,
    /// The time the price-triggered order ended.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub finish_time: Option<Decimal>,
    /// Gate's "ID of the order created after trigger".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub trade_id: Option<u64>,
    /// The state of the price-triggered order.
    pub status: Option<PriceOrderStatus>,
    /// How the price-triggered order finished.
    pub finish_as: Option<PriceOrderFinishAs>,
    /// Gate's additional description of how the price-triggered order was completed.
    pub reason: Option<String>,
    /// The kind of take-profit or stop-loss.
    pub order_type: Option<PriceOrderType>,
    /// Gate's "Corresponding order ID for order take-profit/stop-loss orders".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub me_order_id: Option<u64>,
    /// The margin mode of the position. Gate states that it returns it in the simple split
    /// position mode. A recorded answer of the creation and two recorded reads carried the empty
    /// string, which reads as [`PositionMarginMode::Unknown`] (sourced 2026-10-30).
    pub pos_margin_mode: Option<PositionMarginMode>,
    /// A text that the creation and the reads carried (sourced 2026-10-30).
    pub batch_id: Option<String>,
    /// A text that the creation and the reads carried (sourced 2026-10-30).
    pub broker: Option<String>,
    /// A text that the creation and the reads carried (sourced 2026-10-30).
    pub direction: Option<String>,
    /// A number of contracts as decimal text, which the creation and the reads carried
    /// (sourced 2026-10-30). Gate states no meaning for it, and the name says the filled size.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub filled_size: Option<Decimal>,
    /// A boolean that the creation and the reads carried (sourced 2026-10-30). The name says
    /// whether the account was in hedge mode.
    pub in_dual_mode: Option<bool>,
    /// A boolean that the creation and the reads carried (sourced 2026-10-30).
    pub is_stop_order: Option<bool>,
    /// A text that the creation and the reads carried, digits on the reads
    /// (sourced 2026-10-30). The name says the text form of
    /// [`me_order_id`](Self::me_order_id).
    pub me_order_id_string: Option<String>,
    /// An object that the creation and the reads carried (sourced 2026-10-30).
    pub mmr_trigger: Option<FuturesPriceMmrTrigger>,
    /// A number that the creation and the reads carried (sourced 2026-10-30).
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub parent_id: Option<u64>,
    /// A text that the creation and the reads carried, digits on the reads
    /// (sourced 2026-10-30). The name says the text form of [`parent_id`](Self::parent_id).
    pub parent_id_string: Option<String>,
    /// The position mode. The creation carried the empty string, which reads as
    /// [`PositionMode::Unknown`], and the reads of the same order carried `dual`
    /// (sourced 2026-10-30).
    pub position_mode: Option<PositionMode>,
    /// A text that the creation and the reads carried (sourced 2026-10-30).
    pub reason_type: Option<String>,
    /// A text that the creation and the reads carried, not a number on either
    /// (sourced 2026-10-30).
    pub stop_loss_price: Option<String>,
    /// A text that the creation and the reads carried, not a number on either
    /// (sourced 2026-10-30).
    pub stop_profit_price: Option<String>,
    /// An object that the creation and the reads carried (sourced 2026-10-30).
    pub stop_trigger: Option<FuturesPriceStopTrigger>,
    /// A text that the creation and the reads carried, digits on the reads
    /// (sourced 2026-10-30). The name says the text form of [`trade_id`](Self::trade_id).
    pub trade_id_string: Option<String>,
    /// A number that the creation and the reads carried (sourced 2026-10-30). Gate states no
    /// unit.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub trigger_time: Option<Decimal>,
    /// A text that the reads carried and the creation did not (sourced 2026-10-30).
    pub finish_as_text: Option<String>,
    /// A boolean that the reads carried and the creation did not (sourced 2026-10-30).
    pub is_splitting: Option<bool>,
    /// A text that the reads carried and the creation did not (sourced 2026-10-30).
    pub position_side: Option<String>,
    /// A display text such as `Open Long`, which the reads carried and the creation did not
    /// (sourced 2026-10-30).
    pub position_side_output: Option<String>,
    /// A text that the reads carried and the creation did not (sourced 2026-10-30).
    pub text_output: Option<String>,
}

/// The `mmr_trigger` object of a [`FuturesPriceTriggeredOrder`].
///
/// verify: Gate's table does not list it. A recorded answer of the creation and two recorded reads
/// carried these three texts, none of them a number (sourced 2026-10-30). The name of the type is
/// the crate's.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesPriceMmrTrigger {
    /// A text. The name says a maintenance margin rate.
    pub mmr: Option<String>,
    /// A text.
    pub rate: Option<String>,
    /// A text. The name says a mark price that triggers.
    pub trigger_mark_price: Option<String>,
}

/// The `stop_trigger` object of a [`FuturesPriceTriggeredOrder`].
///
/// verify: Gate's table does not list it. A recorded answer of the creation and two recorded reads
/// carried two texts that are not numbers and the number `rule` (sourced 2026-10-30). The name of
/// the type is the crate's.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesPriceStopTrigger {
    /// A text.
    pub order_price: Option<String>,
    /// A number. Gate publishes no value set for it, so it stays a plain integer.
    pub rule: Option<i64>,
    /// A text.
    pub trigger_price: Option<String>,
}

/// The order that a futures price trigger places, in `initial` of a
/// [`FuturesPriceTriggeredOrder`].
///
/// - unit: `size` and `amount` are numbers of contracts, and `price` is in the quote currency of
///   the contract.
///
/// `size` and `amount` are signed: positive on a buy and negative on a sell. Gate states that a
/// full close carries `size` `0`, and that `amount` is the same number for a decimal contract
/// size and takes precedence over `size`. A `price` of `0` is a market order.
///
/// verify: the field names are those of the `initial` rows of the model
/// `FuturesPriceTriggeredOrder` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, plus `iceberg`
/// and `iceberg_amount`, which recorded answers carried and Gate's table does not list
/// (sourced 2026-10-30). Gate marks `contract` and `price` as required, and no field is required
/// here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesInitialOrder {
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The size of the order. Gate types it as a whole number and adds `amount` for a decimal
    /// size. The client sends `X-Gate-Size-Decimal: 1`, so the size is read as a `Decimal`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub size: Option<Decimal>,
    /// The size of the order as decimal text.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub amount: Option<Decimal>,
    /// The order price. `0` is the market price.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// Gate's request flag that fully closes a position in one-way mode.
    pub close: Option<bool>,
    /// The time in force of the order.
    pub tif: Option<PriceOrderTimeInForce>,
    /// The source of the order. Gate names `web`, `api` and `app`.
    pub text: Option<String>,
    /// The reduce-only flag of the request.
    pub reduce_only: Option<bool>,
    /// The position of an account in hedge mode that a full close closes.
    pub auto_size: Option<AutoSize>,
    /// Whether the order is reduce only, as Gate fills it.
    pub is_reduce_only: Option<bool>,
    /// Whether the order closes a position, as Gate fills it.
    pub is_close: Option<bool>,
    /// A number that the creation and the reads carried, and that Gate's table does not list
    /// (sourced 2026-10-30). The name says the display size of an iceberg order, in contracts.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub iceberg: Option<Decimal>,
    /// A number as decimal text that the creation and the reads carried, and that Gate's table
    /// does not list (sourced 2026-10-30).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub iceberg_amount: Option<Decimal>,
}

/// The trigger of a futures price-triggered order, in `trigger` of a
/// [`FuturesPriceTriggeredOrder`].
///
/// verify: the field names are those of the `trigger` rows of the model
/// `FuturesPriceTriggeredOrder` on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section, plus `bbo`,
/// which recorded answers carried and Gate's table does not list (sourced 2026-10-30). Gate marks
/// `price` and `rule` as required, and no field is required here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct FuturesPriceTrigger {
    /// The strategy of the trigger.
    pub strategy_type: Option<PriceTriggerStrategyType>,
    /// The reference price that the trigger compares.
    pub price_type: Option<PriceTriggerPriceType>,
    /// The trigger price, or the spread of a spread trigger.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub price: Option<Decimal>,
    /// How the reference price is compared with [`price`](Self::price).
    pub rule: Option<PriceTriggerRule>,
    /// The longest time that the trigger waits. Gate cancels the price-triggered order when the
    /// time runs out.
    ///
    /// - unit: seconds.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub expiration: Option<u64>,
    /// A text that the creation and the reads carried, and that Gate's table does not list
    /// (sourced 2026-10-30).
    pub bbo: Option<String>,
}
