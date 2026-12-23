//! Decodes every answer fixture of the crate with one extra key added to every object of one
//! shape at a time, so that a test can say whether each object of each answer type accepts or
//! refuses a key that it does not model.

use std::collections::BTreeSet;

#[cfg(feature = "account")]
use hfat_gate::account::{AccountDetail, AccountKeyInfoAnswer};
#[cfg(feature = "futures")]
use hfat_gate::futures::types::{
    Contract, FuturesOrder, FuturesPriceTriggeredOrder, Position, TrailOrderDetailResponse,
    TrailOrderListAnswer,
};
#[cfg(feature = "futures")]
use hfat_gate::futures::{
    AdlRiskStates, ContractPosition, CreateTrailOrderResponse, FundingRateRecord, FuturesAccount,
    FuturesAccountBook, FuturesCandlestick, FuturesFee, FuturesLeverage, FuturesOrderBook,
    FuturesOrderTimerange, FuturesTicker, FuturesTrade, MyFuturesTrade, MyFuturesTradeTimeRange,
    PositionClose, TrailOrderChangeLogAnswer,
};
#[cfg(feature = "margin")]
use hfat_gate::margin::MarginAccount;
#[cfg(feature = "rebate")]
use hfat_gate::rebate::RebateUserInfoAnswer;
#[cfg(feature = "spot")]
use hfat_gate::spot::types::{Currency, CurrencyPair, Order, SpotPriceTriggeredOrder, Trade};
#[cfg(feature = "spot")]
use hfat_gate::spot::{
    OpenOrders, OrderBook, OrderCancellation, PriceTriggeredOrderId, SpotAccount, Ticker,
};
#[cfg(feature = "unified")]
use hfat_gate::unified::{UnifiedAccount, UnifiedModeSet};
#[cfg(feature = "wallet")]
use hfat_gate::wallet::{TotalBalance, TradeFee};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
#[cfg(feature = "futures")]
use std::collections::BTreeMap;

/// What decoding one fixture did when one object shape carried the extra key.
pub struct Outcome {
    /// The fixture file, and the shape that carried the key. `$[]` is an element of the top-level
    /// array, and `$` is the top-level object.
    pub case: String,
    /// Whether the decoding succeeded.
    pub decoded: bool,
}

/// The path of the child `key` of the object at `path`. The keys of an object in `maps` are data,
/// such as the contract names of a map, so all its children share the segment `{}`.
fn child_path(path: &str, key: &str, maps: &[&str]) -> String {
    if maps.contains(&path) {
        format!("{path}{{}}")
    } else {
        format!("{path}.{key}")
    }
}

/// Collects the path of every object shape in `value`. An element of an array has the segment
/// `[]`, so the objects of one list share a shape. An object in `maps` is a map keyed by data. It
/// is not a shape of its own, because an extra key there is one more entry and not an unknown
/// field.
fn object_shapes(value: &Value, path: &str, maps: &[&str], shapes: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            if !maps.contains(&path) {
                shapes.insert(path.to_owned());
            }
            for (key, child) in map {
                object_shapes(child, &child_path(path, key, maps), maps, shapes);
            }
        }
        Value::Array(items) => {
            for item in items {
                object_shapes(item, &format!("{path}[]"), maps, shapes);
            }
        }
        _ => {}
    }
}

/// Adds a key that Gate never sent to every object whose shape is `shape`.
fn add_extra_key(value: &mut Value, path: &str, shape: &str, maps: &[&str]) {
    match value {
        Value::Object(map) => {
            if path == shape {
                map.insert("an_extra_key_that_gate_never_sent".to_owned(), json!(1));
            }
            for (key, child) in map.iter_mut() {
                add_extra_key(child, &child_path(path, key, maps), shape, maps);
            }
        }
        Value::Array(items) => {
            for item in items {
                add_extra_key(item, &format!("{path}[]"), shape, maps);
            }
        }
        _ => {}
    }
}

/// Decodes the unchanged fixture, which must succeed, and then one changed copy for each object
/// shape.
fn outcomes_of<T: DeserializeOwned>(file: &str, fixture: &str, outcomes: &mut Vec<Outcome>) {
    outcomes_with_maps::<T>(file, fixture, &[], outcomes);
}

/// As [`outcomes_of`], for an answer that holds maps keyed by data. `maps` lists the path of each.
fn outcomes_with_maps<T: DeserializeOwned>(
    file: &str,
    fixture: &str,
    maps: &[&str],
    outcomes: &mut Vec<Outcome>,
) {
    let original: Value = serde_json::from_str(fixture).unwrap();
    serde_json::from_value::<T>(original.clone())
        .unwrap_or_else(|error| panic!("{file}: the unchanged fixture should decode: {error}"));

    let mut shapes = BTreeSet::new();
    object_shapes(&original, "$", maps, &mut shapes);
    assert!(
        !shapes.is_empty(),
        "{file}: the fixture should hold an object"
    );
    for shape in shapes {
        let mut changed = original.clone();
        add_extra_key(&mut changed, "$", &shape, maps);
        outcomes.push(Outcome {
            case: format!("{file} {shape}"),
            decoded: serde_json::from_value::<T>(changed).is_ok(),
        });
    }
}

/// Every answer fixture of the enabled sections, with its answer type.
pub fn outcomes() -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    #[cfg(feature = "spot")]
    spot_outcomes(&mut outcomes);
    #[cfg(feature = "futures")]
    futures_outcomes(&mut outcomes);
    #[cfg(feature = "futures")]
    futures_signed_outcomes(&mut outcomes);
    #[cfg(feature = "futures")]
    futures_trail_outcomes(&mut outcomes);
    #[cfg(feature = "wallet")]
    wallet_outcomes(&mut outcomes);
    #[cfg(feature = "unified")]
    unified_outcomes(&mut outcomes);
    #[cfg(feature = "margin")]
    margin_outcomes(&mut outcomes);
    #[cfg(feature = "account")]
    account_outcomes(&mut outcomes);
    #[cfg(feature = "rebate")]
    rebate_outcomes(&mut outcomes);
    outcomes
}

#[cfg(feature = "margin")]
fn margin_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<Vec<MarginAccount>>(
        "constructed get_margin_user_account",
        include_str!("../fixtures/margin/constructed/get_margin_user_account.json"),
        out,
    );
}

#[cfg(feature = "account")]
fn account_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<AccountDetail>(
        "vendor example get_account_detail",
        include_str!("../fixtures/account/vendor_examples/get_account_detail.json"),
        out,
    );
    outcomes_of::<AccountDetail>(
        "constructed get_account_detail",
        include_str!("../fixtures/account/constructed/get_account_detail.json"),
        out,
    );
    outcomes_of::<AccountKeyInfoAnswer>(
        "vendor example get_account_main_keys",
        include_str!("../fixtures/account/vendor_examples/get_account_main_keys.json"),
        out,
    );
    outcomes_of::<AccountKeyInfoAnswer>(
        "constructed get_account_main_keys_object",
        include_str!("../fixtures/account/constructed/get_account_main_keys_object.json"),
        out,
    );
}

#[cfg(feature = "rebate")]
fn rebate_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<RebateUserInfoAnswer>(
        "vendor example get_rebate_user_info",
        include_str!("../fixtures/rebate/vendor_examples/get_rebate_user_info.json"),
        out,
    );
    outcomes_of::<RebateUserInfoAnswer>(
        "constructed get_rebate_user_info_array",
        include_str!("../fixtures/rebate/constructed/get_rebate_user_info_array.json"),
        out,
    );
}

#[cfg(feature = "spot")]
fn spot_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<Vec<CurrencyPair>>(
        "currency_pairs",
        include_str!("../fixtures/spot/currency_pairs__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<CurrencyPair>>(
        "currency pairs with trade_bases",
        include_str!("../fixtures/spot/currency_pairs_pg_usdt__2026-12-23.json"),
        out,
    );
    outcomes_of::<CurrencyPair>(
        "currency_pair_btc_usdt",
        include_str!("../fixtures/spot/currency_pair_btc_usdt__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<Currency>>(
        "currencies",
        include_str!("../fixtures/spot/currencies__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<Currency>>(
        "currencies with tokenized_security_info",
        include_str!("../fixtures/spot/currencies__2026-12-22.json"),
        out,
    );
    outcomes_of::<Currency>(
        "currency_btc",
        include_str!("../fixtures/spot/currency_btc__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<Trade>>(
        "trades_btc_usdt_limit1000",
        include_str!("../fixtures/spot/trades_btc_usdt_limit1000__2026-10-28.json"),
        out,
    );
    outcomes_of::<OrderBook>(
        "order_book_btc_usdt_limit5_with_id",
        include_str!("../fixtures/spot/order_book_btc_usdt_limit5_with_id__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<Ticker>>(
        "tickers",
        include_str!("../fixtures/spot/tickers__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<Ticker>>(
        "tickers_btc_usdt_timezone_all",
        include_str!("../fixtures/spot/tickers_btc_usdt_timezone_all__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<Ticker>>(
        "tickers_empty_bid_ask",
        include_str!("../fixtures/spot/tickers_empty_bid_ask__2026-11-09.json"),
        out,
    );
    outcomes_of::<Vec<SpotAccount>>(
        "constructed list_spot_accounts",
        include_str!("../fixtures/spot/constructed/list_spot_accounts.json"),
        out,
    );
    outcomes_of::<Order>(
        "constructed get_spot_order",
        include_str!("../fixtures/spot/constructed/get_spot_order.json"),
        out,
    );
    outcomes_of::<Vec<Order>>(
        "constructed list_spot_orders",
        include_str!("../fixtures/spot/constructed/list_spot_orders.json"),
        out,
    );
    outcomes_of::<Vec<OpenOrders>>(
        "constructed list_spot_open_orders",
        include_str!("../fixtures/spot/constructed/list_spot_open_orders.json"),
        out,
    );
    outcomes_of::<Vec<Trade>>(
        "constructed list_spot_my_trades",
        include_str!("../fixtures/spot/constructed/list_spot_my_trades.json"),
        out,
    );
    outcomes_of::<Vec<OrderCancellation>>(
        "vendor example cancel_all_spot_orders",
        include_str!("../fixtures/spot/vendor_examples/cancel_all_spot_orders.json"),
        out,
    );
    outcomes_of::<PriceTriggeredOrderId>(
        "vendor example create_spot_price_triggered_order",
        include_str!("../fixtures/spot/vendor_examples/create_spot_price_triggered_order.json"),
        out,
    );
    outcomes_of::<SpotPriceTriggeredOrder>(
        "constructed get_spot_price_triggered_order",
        include_str!("../fixtures/spot/constructed/get_spot_price_triggered_order.json"),
        out,
    );
}

#[cfg(feature = "wallet")]
fn wallet_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<TradeFee>(
        "constructed get_spot_fees",
        include_str!("../fixtures/wallet/constructed/get_spot_fees.json"),
        out,
    );
    outcomes_with_maps::<TotalBalance>(
        "constructed get_wallet_total_balance",
        include_str!("../fixtures/wallet/constructed/get_wallet_total_balance.json"),
        &["$.details"],
        out,
    );
    outcomes_with_maps::<TotalBalance>(
        "vendor example get_wallet_total_balance",
        include_str!("../fixtures/wallet/vendor_examples/get_wallet_total_balance.json"),
        &["$.details"],
        out,
    );
}

#[cfg(feature = "unified")]
fn unified_outcomes(out: &mut Vec<Outcome>) {
    outcomes_with_maps::<UnifiedAccount>(
        "constructed get_unified_accounts",
        include_str!("../fixtures/unified/constructed/get_unified_accounts.json"),
        &["$.balances"],
        out,
    );
    outcomes_with_maps::<UnifiedAccount>(
        "vendor example get_unified_accounts",
        include_str!("../fixtures/unified/vendor_examples/get_unified_accounts.json"),
        &["$.balances"],
        out,
    );
    outcomes_of::<UnifiedModeSet>(
        "constructed get_unified_mode",
        include_str!("../fixtures/unified/constructed/get_unified_mode.json"),
        out,
    );
}

/// The answers of the public futures endpoints, each a recorded answer.
#[cfg(feature = "futures")]
fn futures_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<Vec<Contract>>(
        "contracts_usdt",
        include_str!("../fixtures/futures/contracts_usdt__2026-10-28.json"),
        out,
    );
    outcomes_of::<Contract>(
        "contract_btc_usdt",
        include_str!("../fixtures/futures/contract_btc_usdt__2026-10-28.json"),
        out,
    );
    outcomes_of::<FuturesOrderBook>(
        "futures_order_book_btc_usdt_limit5_with_id",
        include_str!("../fixtures/futures/order_book_btc_usdt_limit5_with_id__2026-11-17.json"),
        out,
    );
    outcomes_of::<Vec<FuturesTrade>>(
        "futures_trades_btc_usdt_limit4",
        include_str!("../fixtures/futures/trades_btc_usdt_limit4__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<FuturesTicker>>(
        "futures_tickers",
        include_str!("../fixtures/futures/tickers__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<FuturesTicker>>(
        "futures_tickers_btc_usd_btc_settle",
        include_str!("../fixtures/futures/tickers_btc_usd_btc_settle__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<FuturesCandlestick>>(
        "futures_candlesticks_btc_usdt_1m_limit5",
        include_str!("../fixtures/futures/candlesticks_btc_usdt_1m_limit5__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<FuturesCandlestick>>(
        "futures_candlesticks_mark_btc_usdt_1m_limit3",
        include_str!("../fixtures/futures/candlesticks_mark_btc_usdt_1m_limit3__2026-10-28.json"),
        out,
    );
    outcomes_of::<Vec<FundingRateRecord>>(
        "futures_funding_rate_btc_usdt_limit5",
        include_str!("../fixtures/futures/funding_rate_btc_usdt_limit5__2026-10-28.json"),
        out,
    );
    outcomes_with_maps::<AdlRiskStates>(
        "futures_adl_risk_states",
        include_str!("../fixtures/futures/adl_risk_states__2026-10-28.json"),
        &["$.states"],
        out,
    );
}

/// The answers of the signed futures endpoints, each built from Gate's field tables.
#[cfg(feature = "futures")]
fn futures_signed_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<FuturesAccount>(
        "constructed get_futures_account",
        include_str!("../fixtures/futures/constructed/get_futures_account.json"),
        out,
    );
    outcomes_of::<Vec<Position>>(
        "constructed list_futures_positions",
        include_str!("../fixtures/futures/constructed/list_futures_positions.json"),
        out,
    );
    outcomes_of::<ContractPosition>(
        "constructed get_futures_position",
        include_str!("../fixtures/futures/constructed/get_futures_position.json"),
        out,
    );
    outcomes_of::<ContractPosition>(
        "constructed get_futures_position_dual",
        include_str!("../fixtures/futures/constructed/get_futures_position_dual.json"),
        out,
    );
    outcomes_of::<FuturesOrder>(
        "constructed get_futures_order",
        include_str!("../fixtures/futures/constructed/get_futures_order.json"),
        out,
    );
    outcomes_of::<Vec<FuturesOrder>>(
        "constructed list_futures_orders",
        include_str!("../fixtures/futures/constructed/list_futures_orders.json"),
        out,
    );
    outcomes_of::<Vec<FuturesOrderTimerange>>(
        "constructed get_orders_with_time_range",
        include_str!("../fixtures/futures/constructed/get_orders_with_time_range.json"),
        out,
    );
    outcomes_of::<Vec<MyFuturesTrade>>(
        "constructed get_futures_my_trades",
        include_str!("../fixtures/futures/constructed/get_futures_my_trades.json"),
        out,
    );
    outcomes_of::<Vec<MyFuturesTradeTimeRange>>(
        "constructed get_my_trades_with_time_range",
        include_str!("../fixtures/futures/constructed/get_my_trades_with_time_range.json"),
        out,
    );
    outcomes_of::<FuturesLeverage>(
        "constructed get_leverage_for_mode",
        include_str!("../fixtures/futures/constructed/get_leverage_for_mode.json"),
        out,
    );
    outcomes_with_maps::<BTreeMap<String, FuturesFee>>(
        "constructed get_futures_fees",
        include_str!("../fixtures/futures/constructed/get_futures_fees.json"),
        &["$"],
        out,
    );
    outcomes_of::<Vec<PositionClose>>(
        "constructed get_position_close",
        include_str!("../fixtures/futures/constructed/get_position_close.json"),
        out,
    );
    outcomes_of::<Vec<FuturesAccountBook>>(
        "vendor example list_futures_account_book",
        include_str!("../fixtures/futures/vendor_examples/list_futures_account_book.json"),
        out,
    );
    outcomes_of::<Vec<FuturesAccountBook>>(
        "constructed list_futures_account_book",
        include_str!("../fixtures/futures/constructed/list_futures_account_book.json"),
        out,
    );
    outcomes_of::<FuturesPriceTriggeredOrder>(
        "vendor example create_futures_price_triggered_order",
        include_str!(
            "../fixtures/futures/vendor_examples/create_futures_price_triggered_order.json"
        ),
        out,
    );
    outcomes_of::<FuturesPriceTriggeredOrder>(
        "constructed create_futures_price_triggered_order",
        include_str!("../fixtures/futures/constructed/create_futures_price_triggered_order.json"),
        out,
    );
    outcomes_of::<FuturesPriceTriggeredOrder>(
        "constructed get_futures_price_triggered_order",
        include_str!("../fixtures/futures/constructed/get_futures_price_triggered_order.json"),
        out,
    );
}

/// The answers of the trail order routes, each with its envelope.
#[cfg(feature = "futures")]
fn futures_trail_outcomes(out: &mut Vec<Outcome>) {
    outcomes_of::<CreateTrailOrderResponse>(
        "constructed create_futures_trail_order",
        include_str!("../fixtures/futures/constructed/create_futures_trail_order.json"),
        out,
    );
    outcomes_of::<TrailOrderDetailResponse>(
        "constructed get_futures_trail_order_detail",
        include_str!("../fixtures/futures/constructed/get_futures_trail_order_detail.json"),
        out,
    );
    outcomes_of::<TrailOrderDetailResponse>(
        "constructed stop_futures_trail_order",
        include_str!("../fixtures/futures/constructed/stop_futures_trail_order.json"),
        out,
    );
    outcomes_of::<TrailOrderListAnswer>(
        "constructed list_futures_trail_orders",
        include_str!("../fixtures/futures/constructed/list_futures_trail_orders.json"),
        out,
    );
    outcomes_of::<TrailOrderListAnswer>(
        "constructed stop_all_futures_trail_orders",
        include_str!("../fixtures/futures/constructed/stop_all_futures_trail_orders.json"),
        out,
    );
    outcomes_of::<TrailOrderDetailResponse>(
        "constructed update_futures_trail_order",
        include_str!("../fixtures/futures/constructed/update_futures_trail_order.json"),
        out,
    );
    outcomes_of::<TrailOrderChangeLogAnswer>(
        "constructed get_futures_trail_order_change_log",
        include_str!("../fixtures/futures/constructed/get_futures_trail_order_change_log.json"),
        out,
    );
}
