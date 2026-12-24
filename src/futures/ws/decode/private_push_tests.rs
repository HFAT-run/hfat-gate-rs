//! The data of the private channels, from the vendor's examples. No message of a real account is a
//! fixture.

use hfat_core::ws::UndecodableElement;

use super::Data;
use super::push_tests::{data, with};
use crate::futures::enums::{
    FinishAs, OrderStatus, PositionCloseSide, PositionMarginMode, PositionSide, StpAct,
    TimeInForce, TradeRole,
};
use crate::futures::ws::{BalanceType, OrderV2FinishAs};
use crate::websocket::push_lines::{failures, fields, list, show_as_text};

show_as_text!(
    BalanceType,
    FinishAs,
    OrderStatus,
    OrderV2FinishAs,
    PositionCloseSide,
    PositionMarginMode,
    PositionSide,
    StpAct,
    TimeInForce,
    TradeRole,
);

/// The lines of a push in the file `*.expected.txt`, with the keys in alphabetical order.
fn lines(data: Data) -> Vec<String> {
    match data {
        Data::Orders(push) => list(push, |order| {
            fields!(order, amend_text bbo biz_info contract create_time create_time_ms
                create_time_us fee fill_price finish_as finish_time finish_time_ms finish_time_us
                iceberg id id_string is_close is_liq is_reduce_only is_voucher left leverage
                market_order_slip_ratio mkfr point_fee pos_margin_mode price refr refu role size
                status stop_loss_price stop_profit_price stp_act stp_id text tif tkfr update_id
                update_time update_time_us user)
        }),
        Data::Usertrades(push) => list(push, |trade| {
            fields!(trade, amend_text biz_info close_size contract create_time create_time_ms
                create_time_us fee id order_id point_fee price role size text)
        }),
        Data::Positions(push) => list(push, |position| {
            fields!(position, contract cross_leverage_limit entry_price history_pnl history_point
                last_close_pnl lever leverage leverage_max liq_price maintenance_rate margin mode
                pos_margin_mode realised_pnl realised_point risk_limit size time time_ms time_us
                update_id user)
        }),
        Data::Balances(push) => list(push, |balance| {
            fields!(balance, balance change contract currency text time time_ms time_us r#type
                user)
        }),
        Data::Liquidates(push) => list(push, |liquidate| {
            fields!(liquidate, contract entry_price fill_price left leverage liq_price margin
                mark_price order_id order_price order_size size time time_ms time_us user)
        }),
        Data::AutoDeleverages(push) => list(push, |deleverage| {
            fields!(deleverage, contract entry_price fill_price leverage pos_margin_mode
                position_size time time_ms time_us trade_size user)
        }),
        Data::PositionCloses(push) => list(
            push,
            |close| fields!(close, contract pnl side text time time_ms user),
        ),
        Data::ReduceRiskLimits(push) => list(push, |limit| {
            fields!(limit, cancel_orders contract leverage_max liq_price maintenance_rate
                risk_limit time time_ms time_us user)
        }),
        Data::PositionAdlRank(push) => list(
            push,
            |rank| fields!(rank, contract mode rank_division time_ms user_id),
        ),
        Data::OrdersV2(push) => list(push, |order| {
            fields!(order, amend_text bbo biz_info contract create_time create_time_ms
                create_time_us fill_price finish_as finish_time finish_time_ms finish_time_us
                iceberg id id_string is_close is_liq is_reduce_only is_voucher left leverage
                market_order_slip_ratio mkfr pos_margin_mode price size status stop_loss_price
                stop_profit_price stp_act stp_id text tif update_id update_time_ms update_time_us
                user)
        }),
        other => panic!("{other:?} is of a public channel"),
    }
}

/// Every example of the notifications of these channels on the vendor's page (sourced 2026-12-08). A
/// Python script read the same messages and wrote the expected lines.
#[test]
fn every_vendor_example_decodes_to_what_a_separate_reader_found() {
    let messages = include_str!(
        "../../../../tests/fixtures/futures/ws/private_pushes_vendor_examples__2026-12-08.jsonl"
    );
    let expected = include_str!(
        "../../../../tests/fixtures/futures/ws/private_pushes_vendor_examples__2026-12-08.expected.txt"
    );

    let found: Vec<String> = messages
        .lines()
        .flat_map(|text| lines(data(text)))
        .collect();

    assert_eq!(found, expected.lines().collect::<Vec<_>>());
}

/// Constructed: the first element of each push is the one that a case changes, and the next one
/// stays.
const ORDERS: &str = r#"{"channel":"futures.orders","event":"update","result":[{"id":7,"contract":"X","size":"-3","left":"-1","price":"1.5","status":"open"},{"id":8,"contract":"Y","size":"1","left":"0"}]}"#;
const USERTRADES: &str = r#"{"channel":"futures.usertrades","event":"update","result":[{"id":"7","order_id":"5","contract":"X","size":"-3","price":"1.5","fee":0.1},{"id":"8","order_id":"6","contract":"Y","size":"1","price":"2"}]}"#;
const POSITIONS: &str = r#"{"channel":"futures.positions","event":"update","result":[{"contract":"X","size":"-3","mode":"dual_short"},{"contract":"X","size":"0","mode":"dual_long"}]}"#;
const BALANCES: &str = r#"{"channel":"futures.balances","event":"update","result":[{"balance":1.5,"change":-0.5,"type":"fee","contract":"X"},{"balance":2}]}"#;
const LIQUIDATES: &str = r#"{"channel":"futures.liquidates","event":"update","result":[{"contract":"X","order_id":7,"size":"-3","order_size":"-4","left":"-1","fill_price":1.5,"margin":0.5},{"contract":"Y","order_id":8,"size":"1","order_size":"1","left":"0","fill_price":2}]}"#;
const AUTO_DELEVERAGES: &str = r#"{"channel":"futures.auto_deleverages","event":"update","result":[{"contract":"X","position_size":"-4","trade_size":"-3","fill_price":1.5,"leverage":"10"},{"contract":"Y","position_size":"1","trade_size":"1","fill_price":2}]}"#;
const POSITION_CLOSES: &str = r#"{"channel":"futures.position_closes","event":"update","result":[{"contract":"X","pnl":-0.5,"side":"long"},{"contract":"Y"}]}"#;
const REDUCE_RISK_LIMITS: &str = r#"{"channel":"futures.reduce_risk_limits","event":"update","result":[{"contract":"X","risk_limit":450},{"contract":"Y"}]}"#;
const POSITION_ADL_RANK: &str = r#"{"channel":"futures.position_adl_rank","event":"update","result":[{"contract":"X","mode":"single","rank_division":1},{"contract":"Y","rank_division":6}]}"#;
const ORDERS_V2: &str = r#"{"channel":"futures.orders_v2","event":"update","result":[{"id":7,"contract":"X","size":"-3","left":"-1","finish_as":"_new"},{"id":8,"contract":"Y","size":"1","left":"0"}]}"#;

/// The failure of each element of a batch.
fn element_failures(data: Data) -> Vec<Option<UndecodableElement>> {
    match data {
        Data::Orders(push) => failures(push.result),
        Data::Usertrades(push) => failures(push.result),
        Data::Positions(push) => failures(push.result),
        Data::Balances(push) => failures(push.result),
        Data::Liquidates(push) => failures(push.result),
        Data::AutoDeleverages(push) => failures(push.result),
        Data::PositionCloses(push) => failures(push.result),
        Data::ReduceRiskLimits(push) => failures(push.result),
        Data::PositionAdlRank(push) => failures(push.result),
        Data::OrdersV2(push) => failures(push.result),
        other => panic!("{other:?} is of a public channel"),
    }
}

#[test]
fn a_wrong_identity_price_or_amount_fails_its_element_and_no_other() {
    let cases = [
        (ORDERS, r#""id":7"#, r#""id":"x""#),
        (ORDERS, r#""contract":"X","#, ""),
        (ORDERS, r#""size":"-3""#, r#""size":"""#),
        (ORDERS, r#""left":"-1","#, ""),
        (USERTRADES, r#""id":"7","#, ""),
        (USERTRADES, r#""order_id":"5""#, r#""order_id":"""#),
        (USERTRADES, r#""contract":"X""#, r#""contract":7"#),
        (USERTRADES, r#""size":"-3""#, r#""size":null"#),
        (USERTRADES, r#""price":"1.5","#, ""),
        (POSITIONS, r#""contract":"X","size":"-3""#, r#""size":"-3""#),
        (POSITIONS, r#""size":"-3""#, r#""size":"""#),
        (BALANCES, r#""balance":1.5"#, r#""balance":"""#),
        (LIQUIDATES, r#""contract":"X","#, ""),
        (LIQUIDATES, r#""order_id":7"#, r#""order_id":"x""#),
        (LIQUIDATES, r#""size":"-3""#, r#""size":"""#),
        (LIQUIDATES, r#""order_size":"-4","#, ""),
        (LIQUIDATES, r#""left":"-1""#, r#""left":null"#),
        (LIQUIDATES, r#""fill_price":1.5,"#, ""),
        (AUTO_DELEVERAGES, r#""contract":"X","#, ""),
        (AUTO_DELEVERAGES, r#""position_size":"-4","#, ""),
        (
            AUTO_DELEVERAGES,
            r#""trade_size":"-3""#,
            r#""trade_size":"""#,
        ),
        (
            AUTO_DELEVERAGES,
            r#""fill_price":1.5"#,
            r#""fill_price":null"#,
        ),
        (POSITION_CLOSES, r#""contract":"X""#, r#""contract":7"#),
        (REDUCE_RISK_LIMITS, r#""contract":"X","#, ""),
        (POSITION_ADL_RANK, r#""contract":"X","#, ""),
        (
            POSITION_ADL_RANK,
            r#""rank_division":1"#,
            r#""rank_division":"""#,
        ),
        (ORDERS_V2, r#""id":7"#, r#""id":"x""#),
        (ORDERS_V2, r#""contract":"X","#, ""),
        (ORDERS_V2, r#""size":"-3""#, r#""size":"""#),
        (ORDERS_V2, r#""left":"-1","#, ""),
    ];
    for (message, part, replacement) in cases {
        let text = with(message, part, replacement);
        let failures = element_failures(data(&text));
        assert!(
            matches!(failures.as_slice(), [Some(_), None]),
            "{failures:?} from {text}"
        );
    }
}

/// The strict build fails these messages on purpose.
#[cfg(not(feature = "deny-unknown-fields"))]
#[test]
fn any_other_wrong_value_does_not_cost_its_element() {
    let cases = [
        (ORDERS, r#""price":"1.5""#, r#""price":[]"#),
        (ORDERS, r#""status":"open""#, r#""status":1"#),
        (USERTRADES, r#""fee":0.1"#, r#""fee":"free""#),
        (POSITIONS, r#""mode":"dual_short""#, r#""mode":{}"#),
        (BALANCES, r#""change":-0.5"#, r#""change":"x""#),
        (BALANCES, r#""type":"fee""#, r#""type":2"#),
        (BALANCES, r#","contract":"X""#, r#","contract":7"#),
        (LIQUIDATES, r#""margin":0.5"#, r#""margin":[]"#),
        (
            AUTO_DELEVERAGES,
            r#""leverage":"10""#,
            r#""leverage":"all""#,
        ),
        (POSITION_CLOSES, r#""pnl":-0.5"#, r#""pnl":"x""#),
        (POSITION_CLOSES, r#""side":"long""#, r#""side":1"#),
        (
            REDUCE_RISK_LIMITS,
            r#""risk_limit":450"#,
            r#""risk_limit":{}"#,
        ),
        (POSITION_ADL_RANK, r#""mode":"single""#, r#""mode":7"#),
        (ORDERS_V2, r#""finish_as":"_new""#, r#""finish_as":0"#),
    ];
    for (message, part, replacement) in cases {
        let text = with(message, part, replacement);
        let failures = element_failures(data(&text));
        assert!(
            failures.iter().all(Option::is_none),
            "{failures:?} from {text}"
        );
    }
}
