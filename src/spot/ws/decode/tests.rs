use hfat_core::ws::{Field, Message};

use super::{Event, decode};
use crate::spot::ws::{ErrorCode, ObuLevel, Subscription, SystemNoticeType};

fn read(text: &str) -> Event {
    decode(&Message::text(text))
}

/// An answer of a live connection with microsecond time, sourced 2026-12-23.
#[test]
fn a_recorded_acknowledgement_names_the_topic_of_its_subscription() {
    let event = read(
        r#"{"channel":"spot.obu","conn_id":"aeaf454bcc9a1c24","event":"subscribe","payload":["ob.BTC_USDT.400"],"requestId":"f626247e0b96812321151cb674b12e7e","result":{"status":"success"},"time":1797985372,"time_ms":1797985372991,"time_us":1797985372992004,"trace_id":"f626247e0b96812321151cb674b12e7e"}"#,
    );

    let Event::Subscribed(answer) = event else {
        panic!("{event:?} is not an acknowledgement");
    };
    assert_eq!(
        answer.topic().as_ref(),
        Some(Subscription::obu(["BTC_USDT"], ObuLevel::Level400).topic())
    );
    assert_eq!(
        answer.request_id,
        Field::Value("f626247e0b96812321151cb674b12e7e".to_owned())
    );
}

/// Constructed from the four codes that Gate documents for the spot WebSocket.
#[test]
fn a_refused_subscription_carries_the_code_and_the_topic_of_the_request() {
    let event = read(
        r#"{"time":1790143330,"id":7,"channel":"spot.obu","event":"subscribe","payload":["ob.BTC_USDT.50"],"error":{"code":2,"message":"Invalid argument provided"},"result":null}"#,
    );

    let Event::Refused(refusal) = event else {
        panic!("{event:?} is not a refusal");
    };
    assert_eq!(
        refusal.topic().as_ref(),
        Some(Subscription::obu(["BTC_USDT"], ObuLevel::Level50).topic())
    );
    assert_eq!(refusal.id, Field::Value(7));
    assert_eq!(refusal.code, Field::Value(ErrorCode::InvalidArgument));
    assert_eq!(
        refusal.message,
        Field::Value("Invalid argument provided".to_owned())
    );
}

#[test]
fn the_answer_to_a_ping_is_a_pong_and_a_channel_without_a_type_is_unknown() {
    let event = read(r#"{"time":1545404023,"channel":"spot.pong","event":"","result":null}"#);
    assert!(matches!(event, Event::Pong), "{event:?}");

    let message = Message::text(r#"{"channel":"spot.new","event":"update","result":{"t":1}}"#);
    let event = decode(&message);
    let Event::Unknown(kept) = event else {
        panic!("{event:?} is not unknown");
    };
    assert_eq!(kept, message);
}

/// Constructed after Gate's example of the futures market, because the fields are the same.
#[test]
fn a_message_of_the_system_channel_is_a_notice() {
    let event = read(
        r#"{"time":1782378978,"channel":"spot.system","event":"update","result":{"type":"upgrade","msg":"The connection will soon be closed."}}"#,
    );

    let Event::Notice(notice) = event else {
        panic!("{event:?} is not a notice");
    };
    assert_eq!(
        notice.result.r#type,
        Field::Value(SystemNoticeType::Upgrade)
    );
}
