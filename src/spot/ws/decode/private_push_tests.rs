//! The data of the private channels, from the vendor's examples. No message of a real account is a
//! fixture.

use hfat_core::ws::{Undecodable, UndecodableElement};

use super::push_tests::{data, event, with};
use super::{Data, Event};
use crate::spot::enums::{
    FinishAs, OrderAccount, OrderType, PriceTriggerRule, StpAct, TimeInForce, TradeRole, TradeSide,
};
use crate::spot::ws::{BalanceChangeType, OrderEvent, OrderPushType, TradeMode};
use crate::websocket::push_lines::{Show, failures, fields, list, object, show_as_text};

show_as_text!(
    BalanceChangeType,
    FinishAs,
    OrderAccount,
    OrderEvent,
    OrderPushType,
    OrderType,
    PriceTriggerRule,
    StpAct,
    TimeInForce,
    TradeRole,
    TradeSide,
);

impl Show for TradeMode {
    fn show(&self) -> Option<String> {
        Some(format!("{self:?}"))
    }
}

/// The lines of a push in the file `*.expected.txt`, with the keys in alphabetical order.
fn lines(data: Data) -> Vec<String> {
    match data {
        Data::Orders(push) => list(push, |order| {
            fields!(order, account amend_text amount auto_borrow auto_repay avg_deal_price biz_info
                create_time create_time_ms create_time_us currency_pair event fee fee_currency
                filled_amount filled_total finish_as gt_discount gt_fee id left money point_fee price
                rebated_fee rebated_fee_currency side slippage stock stp_act stp_id text
                time_in_force trade_mode r#type update_time update_time_ms update_time_us user)
        }),
        Data::OrdersV2(push) => list(push, |order| {
            fields!(order, account amend_text amount auto_borrow auto_repay avg_deal_price biz_info
                create_time create_time_ms create_time_us currency_pair event fee_currency
                filled_amount filled_total finish_as gt_discount id left money price
                rebated_fee_currency side slippage stock stp_act stp_id text time_in_force
                trade_mode r#type update_time update_time_ms update_time_us user)
        }),
        Data::Usertrades(push) => list(push, |trade| {
            fields!(trade, amount create_time create_time_ms create_time_us currency_pair fee
                fee_currency gt_fee id id_market money order_id point_fee price role side stock text
                trade_mode user_id)
        }),
        Data::UsertradesV2(push) => list(push, |trade| {
            fields!(trade, amount create_time create_time_ms create_time_us currency_pair id
                id_market money order_id price role side stock text trade_mode user_id)
        }),
        Data::MarginBalances(push) => list(push, |balance| {
            fields!(balance, available borrowed change currency currency_pair freeze interest
                timestamp timestamp_ms timestamp_us user)
        }),
        Data::FundingBalances(push) => list(
            push,
            |balance| fields!(balance, change currency freeze lent timestamp timestamp_ms timestamp_us user),
        ),
        Data::CrossLoan(push) => object(push, |loan| {
            fields!(loan, available borrowed change currency interest timestamp timestamp_us total
                user)
        }),
        Data::Balances(push) | Data::CrossBalances(push) => list(push, |balance| {
            fields!(balance, available change change_type currency freeze freeze_change timestamp
                timestamp_ms timestamp_us total user)
        }),
        Data::Priceorders(push) => object(push, |order| {
            fields!(order, amount ctime currency_type engine_type err_msg exchange_type
                fired_order_id ftime id instant_cancel is_stop_order market order_type price reason
                side source stop_price stop_trigger_price stop_trigger_rule trigger_expiration
                trigger_price trigger_rule uid)
        }),
        other => panic!("{other:?} is of a public channel"),
    }
}

/// Every example of the notifications of these channels on the vendor's page (sourced 2026-12-22). A
/// Python script read the same messages and wrote the expected lines.
#[test]
fn every_vendor_example_decodes_to_what_a_separate_reader_found() {
    let messages = include_str!(
        "../../../../tests/fixtures/spot/ws/private_pushes_vendor_examples__2026-12-22.jsonl"
    );
    let expected = include_str!(
        "../../../../tests/fixtures/spot/ws/private_pushes_vendor_examples__2026-12-22.expected.txt"
    );

    let found: Vec<String> = messages
        .lines()
        .flat_map(|text| lines(data(text)))
        .collect();

    assert_eq!(found, expected.lines().collect::<Vec<_>>());
}

/// Constructed: the first element of each list is the one that a case changes, and the next one
/// stays.
const ORDERS: &str = r#"{"channel":"spot.orders","event":"update","result":[{"id":"7","currency_pair":"X","side":"sell","amount":"3","left":"1","price":"1.5","event":"put","type":"limit"},{"id":"8","currency_pair":"Y","side":"buy","amount":"1","left":"0"}]}"#;
const USERTRADES: &str = r#"{"channel":"spot.usertrades","event":"update","result":[{"id":7,"order_id":"5","currency_pair":"X","side":"sell","amount":"3","price":"1.5","fee":"0.1"},{"id":8,"order_id":"6","currency_pair":"Y","side":"buy","amount":"1","price":"2"}]}"#;
const BALANCES: &str = r#"{"channel":"spot.balances","event":"update","result":[{"currency":"X","total":"3","available":"2","freeze":"1","change":"-0.5","change_type":"withdraw"},{"currency":"Y","total":"0","available":"0","freeze":"0"}]}"#;
const ORDERS_V2: &str = r#"{"channel":"spot.orders_v2","event":"update","result":[{"id":"7","currency_pair":"X","side":"sell","amount":"3","left":"1","finish_as":"open"},{"id":"8","currency_pair":"Y","side":"buy","amount":"1","left":"0"}]}"#;
const USERTRADES_V2: &str = r#"{"channel":"spot.usertrades_v2","event":"update","result":[{"id":7,"order_id":"5","currency_pair":"X","side":"sell","amount":"3","price":"1.5","role":"taker"},{"id":8,"order_id":"6","currency_pair":"Y","side":"buy","amount":"1","price":"2"}]}"#;
const MARGIN_BALANCES: &str = r#"{"channel":"spot.margin_balances","event":"update","result":[{"currency_pair":"X_Y","currency":"X","available":"2","freeze":"1","borrowed":"3"},{"currency_pair":"X_Y","currency":"Y","available":"0","freeze":"0"}]}"#;
const FUNDING_BALANCES: &str = r#"{"channel":"spot.funding_balances","event":"update","result":[{"currency":"X","freeze":"1","lent":"3","change":"-0.5"},{"currency":"Y","freeze":"0","lent":"0"}]}"#;
const CROSS_LOAN: &str = r#"{"channel":"spot.cross_loan","event":"update","result":{"currency":"X","total":"3","available":"2","borrowed":"1","interest":"0.5"}}"#;
const PRICEORDERS: &str = r#"{"channel":"spot.priceorders","event":"update","result":{"id":"7","market":"X","side":"sell","amount":"3","price":"1.5","fired_order_id":0,"ftime":"-5"}}"#;

/// The failure of each element of a batch.
fn element_failures(data: Data) -> Vec<Option<UndecodableElement>> {
    match data {
        Data::Orders(push) => failures(push.result),
        Data::OrdersV2(push) => failures(push.result),
        Data::Usertrades(push) => failures(push.result),
        Data::UsertradesV2(push) => failures(push.result),
        Data::Balances(push) => failures(push.result),
        Data::MarginBalances(push) => failures(push.result),
        Data::FundingBalances(push) => failures(push.result),
        other => panic!("{other:?} holds no list of a private channel"),
    }
}

#[test]
fn a_wrong_identity_side_price_amount_or_balance_fails_its_element_and_no_other() {
    let cases = [
        (ORDERS, r#""id":"7","#, ""),
        (ORDERS, r#""currency_pair":"X","#, ""),
        (ORDERS, r#""side":"sell","#, ""),
        (ORDERS, r#""amount":"3""#, r#""amount":"""#),
        (ORDERS, r#""left":"1","#, ""),
        (USERTRADES, r#""id":7"#, r#""id":"x""#),
        (USERTRADES, r#""order_id":"5","#, ""),
        (USERTRADES, r#""currency_pair":"X""#, r#""currency_pair":7"#),
        (USERTRADES, r#""side":"sell","#, ""),
        (USERTRADES, r#""amount":"3""#, r#""amount":null"#),
        (USERTRADES, r#""price":"1.5","#, ""),
        (BALANCES, r#""currency":"X","#, ""),
        (BALANCES, r#""total":"3""#, r#""total":"""#),
        (BALANCES, r#""available":"2","#, ""),
        (BALANCES, r#""freeze":"1""#, r#""freeze":"x""#),
        (ORDERS_V2, r#""id":"7","#, ""),
        (ORDERS_V2, r#""currency_pair":"X","#, ""),
        (ORDERS_V2, r#""side":"sell","#, ""),
        (ORDERS_V2, r#""amount":"3""#, r#""amount":"""#),
        (ORDERS_V2, r#""left":"1","#, ""),
        (USERTRADES_V2, r#""id":7"#, r#""id":"x""#),
        (USERTRADES_V2, r#""order_id":"5","#, ""),
        (USERTRADES_V2, r#""currency_pair":"X","#, ""),
        (USERTRADES_V2, r#""side":"sell","#, ""),
        (USERTRADES_V2, r#""amount":"3""#, r#""amount":null"#),
        (USERTRADES_V2, r#""price":"1.5","#, ""),
        (
            MARGIN_BALANCES,
            r#""currency_pair":"X_Y","currency":"X""#,
            r#""currency":"X""#,
        ),
        (MARGIN_BALANCES, r#""currency":"X","#, ""),
        (MARGIN_BALANCES, r#""available":"2""#, r#""available":"""#),
        (MARGIN_BALANCES, r#""freeze":"1","#, ""),
        (FUNDING_BALANCES, r#""currency":"X","#, ""),
        (FUNDING_BALANCES, r#""freeze":"1""#, r#""freeze":"x""#),
        (FUNDING_BALANCES, r#""lent":"3","#, ""),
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

#[test]
fn a_wrong_identity_side_amount_or_balance_fails_a_push_of_one_object() {
    let cases = [
        (PRICEORDERS, r#""id":"7""#, r#""id":"x""#),
        (PRICEORDERS, r#""market":"X","#, ""),
        (PRICEORDERS, r#""side":"sell","#, ""),
        (PRICEORDERS, r#""amount":"3""#, r#""amount":"""#),
        (CROSS_LOAN, r#""currency":"X","#, ""),
        (CROSS_LOAN, r#""total":"3""#, r#""total":"""#),
        (CROSS_LOAN, r#""available":"2","#, ""),
        (CROSS_LOAN, r#""borrowed":"1""#, r#""borrowed":null"#),
    ];
    for (message, part, replacement) in cases {
        let event = event(&with(message, part, replacement));
        assert!(
            matches!(
                &event,
                Event::Undecodable(Undecodable {
                    channel: Some(_),
                    ..
                })
            ),
            "{event:?} without {part}"
        );
    }
}

/// The strict build fails these messages on purpose.
#[cfg(not(feature = "deny-unknown-fields"))]
#[test]
fn any_other_wrong_value_costs_neither_its_element_nor_its_push() {
    let of_lists = [
        (ORDERS, r#""price":"1.5""#, r#""price":[]"#),
        (ORDERS, r#""event":"put""#, r#""event":1"#),
        (ORDERS, r#""type":"limit""#, r#""type":{}"#),
        (USERTRADES, r#""fee":"0.1""#, r#""fee":"free""#),
        (BALANCES, r#""change":"-0.5""#, r#""change":"x""#),
        (
            BALANCES,
            r#""change_type":"withdraw""#,
            r#""change_type":2"#,
        ),
        (ORDERS_V2, r#""finish_as":"open""#, r#""finish_as":0"#),
        (USERTRADES_V2, r#""role":"taker""#, r#""role":0"#),
        (MARGIN_BALANCES, r#""borrowed":"3""#, r#""borrowed":"x""#),
        (FUNDING_BALANCES, r#""change":"-0.5""#, r#""change":"x""#),
    ];
    for (message, part, replacement) in of_lists {
        let text = with(message, part, replacement);
        let failures = element_failures(data(&text));
        assert!(
            failures.iter().all(Option::is_none),
            "{failures:?} from {text}"
        );
    }
    let of_objects = [
        (PRICEORDERS, r#""price":"1.5""#, r#""price":[]"#),
        (PRICEORDERS, r#""ftime":"-5""#, r#""ftime":"soon""#),
        (CROSS_LOAN, r#""interest":"0.5""#, r#""interest":{}"#),
    ];
    for (message, part, replacement) in of_objects {
        data(&with(message, part, replacement));
    }
}
