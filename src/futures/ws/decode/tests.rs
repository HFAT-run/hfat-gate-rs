use hfat_core::ws::{Field, Message};

use super::{Event, decode};
use crate::futures::ws::{Channel, ErrorCode, ObuLevel, Subscription, SystemNoticeType};

fn read(text: &str) -> Event {
    decode(&Message::text(text))
}

/// An answer of a live connection, sourced 2026-09-23.
#[test]
fn a_recorded_acknowledgement_names_the_topic_of_its_subscription() {
    let event = read(
        r#"{"time":1790143330,"time_ms":1790143330525,"conn_id":"313ac75ebc21bf4c","trace_id":"c7e170c8b54826ed3d447a4ed99ec560","channel":"futures.obu","event":"subscribe","payload":["ob.BTC_USDT.400"],"result":{"status":"success"}}"#,
    );

    let Event::Subscribed(answer) = event else {
        panic!("{event:?} is not an acknowledgement");
    };
    assert_eq!(
        answer.topic().as_ref(),
        Some(Subscription::obu(["BTC_USDT"], ObuLevel::Level400).topic())
    );
    assert_eq!(answer.id, Field::Absent);
    assert_eq!(answer.time, Field::Value(1_790_143_330));
    assert_eq!(answer.time_ms, Field::Value(1_790_143_330_525));
    assert_eq!(answer.time_us, Field::Absent);
    assert_eq!(answer.conn_id, Field::Value("313ac75ebc21bf4c".to_owned()));
    assert_eq!(
        answer.trace_id,
        Field::Value("c7e170c8b54826ed3d447a4ed99ec560".to_owned())
    );
}

/// The vendor's example of the older channels, which repeats no parameters, with the null error
/// that its field table names.
#[test]
fn an_answer_without_the_parameters_is_an_acknowledgement_without_a_topic() {
    let event = read(
        r#"{"time":1545445847,"time_ms":1545445847123,"channel":"futures.order_book","event":"unsubscribe","error":null,"result":{"status":"success"}}"#,
    );

    let Event::Unsubscribed(answer) = event else {
        panic!("{event:?} is not the end of a subscription");
    };
    assert_eq!(answer.channel, Channel::OrderBook);
    assert_eq!(answer.topic(), None);
}

/// The vendor's example of a second subscription to one order book.
#[test]
fn a_refused_subscription_carries_the_code_and_the_id_of_the_request() {
    let event = read(
        r#"{"time":1747391482,"time_ms":1747391482960,"id":1,"conn_id":"d9db9373dc5e081e","trace_id":"ee001938590e183db957bd5ba71651c0","channel":"futures.obu","event":"subscribe","payload":["ob.BTC_USDT.400"],"error":{"code":2,"message":"Alert sub ob.BTC_USDT.400"},"result":{"status":"fail"}}"#,
    );

    let Event::Refused(refusal) = event else {
        panic!("{event:?} is not a refusal");
    };
    assert_eq!(
        refusal.topic().as_ref(),
        Some(Subscription::obu(["BTC_USDT"], ObuLevel::Level400).topic())
    );
    assert_eq!(refusal.event, Field::Value("subscribe".to_owned()));
    assert_eq!(refusal.id, Field::Value(1));
    assert_eq!(refusal.code, Field::Value(ErrorCode::InvalidArgument));
    assert_eq!(
        refusal.message,
        Field::Value("Alert sub ob.BTC_USDT.400".to_owned())
    );
}

/// The program must learn of the refusal also when Gate changes the form of the reason.
#[cfg(not(feature = "deny-unknown-fields"))]
#[test]
fn an_error_of_another_form_is_still_a_refusal() {
    let event = read(r#"{"channel":"futures.obu","event":"subscribe","error":"busy"}"#);

    let Event::Refused(refusal) = event else {
        panic!("{event:?} is not a refusal");
    };
    assert!(refusal.code.is_unreadable());
    assert!(refusal.message.is_unreadable());
}

/// The vendor's example of the answer to `futures.ping`.
#[test]
fn the_answer_to_a_ping_is_a_pong() {
    let event = read(
        r#"{"time":1545404023,"time_ms":1545404023123,"channel":"futures.pong","event":"","result":null}"#,
    );

    assert!(matches!(event, Event::Pong), "{event:?}");
}

/// The vendor's example of the message before an upgrade of the service.
#[test]
fn a_message_of_the_system_channel_is_a_notice() {
    let event = read(
        r#"{"time":1782378978,"time_ms":1782378978107,"channel":"futures.system","event":"update","result":{"type":"upgrade","msg":"The connection will soon be closed for a service upgrade. Please reconnect."}}"#,
    );

    let Event::Notice(notice) = event else {
        panic!("{event:?} is not a notice");
    };
    assert_eq!(notice.time_ms, Field::Value(1_782_378_978_107));
    assert_eq!(
        notice.result.r#type,
        Field::Value(SystemNoticeType::Upgrade)
    );
    assert_eq!(
        notice.result.msg,
        Field::Value(
            "The connection will soon be closed for a service upgrade. Please reconnect."
                .to_owned()
        )
    );
    assert_eq!(notice.result.data, None);
}

/// Gate states no fields for `data`, so any value of it must leave the rest of the notice readable.
#[cfg(not(feature = "deny-unknown-fields"))]
#[test]
fn a_notice_of_another_form_keeps_what_can_be_read() {
    let event =
        read(r#"{"channel":"futures.system","result":{"type":7,"msg":"closing","data":[1]}}"#);

    let Event::Notice(notice) = event else {
        panic!("{event:?} is not a notice");
    };
    assert!(notice.result.r#type.is_unreadable());
    assert_eq!(notice.result.msg, Field::Value("closing".to_owned()));
    assert_eq!(notice.result.data, Some(serde_json::json!([1])));
}

#[test]
fn a_message_of_another_kind_is_unknown_and_kept_as_it_arrived() {
    let messages = [
        Message::text(r#"{"channel":"futures.new","event":"update","result":{"t":1}}"#),
        Message::text(r#"{"header":{"channel":"futures.login"},"data":{}}"#),
        Message::Binary(vec![1, 2, 3].into()),
    ];
    for message in messages {
        let event = decode(&message);
        let Event::Unknown(kept) = event else {
            panic!("{event:?} is not unknown");
        };
        assert_eq!(kept, message);
    }
}

#[test]
fn an_unreadable_message_names_its_channel_where_it_can() {
    let cases = [
        ("not JSON", None),
        (r#"{"channel":5}"#, None),
        (
            r#"{"channel":"futures.obu","event":"subscribe","payload":"ob.BTC_USDT.400"}"#,
            Some("futures.obu"),
        ),
    ];
    for (text, channel) in cases {
        let event = read(text);
        let Event::Undecodable(undecodable) = event else {
            panic!("{event:?} is not undecodable");
        };
        assert_eq!(undecodable.channel.as_deref(), channel);
        assert_eq!(undecodable.message, Message::text(text));
    }
}
