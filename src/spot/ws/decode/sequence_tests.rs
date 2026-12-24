//! The sequence of each channel that carries an order book, from the recorded messages.

use hfat_core::ws::{Continuity, ContinuityCheck, Message, SequenceLink};

use super::{Data, Event, decode};
use crate::spot::ws::Channel;

const RECORDED: &str =
    include_str!("../../../../tests/fixtures/spot/ws/book_pushes_microseconds__2026-12-23.jsonl");

/// The links of the first three recorded pushes of a channel, in the order of their arrival.
fn recorded(channel: &Channel) -> Vec<SequenceLink> {
    let named = format!(r#""channel":"{channel}""#);
    RECORDED
        .lines()
        .filter(|line| line.contains(&named))
        .take(3)
        .map(|line| match decode(&Message::text(line)) {
            Event::Data(Data::OrderBook(push)) => push.result.sequence_link(),
            Event::Data(Data::OrderBookUpdate(push)) => push.result.sequence_link(),
            Event::Data(Data::Obu(push)) => push.result.sequence_link(),
            other => panic!("{other:?} states no sequence: {line}"),
        })
        .collect()
}

/// The recorded stream is a whole book with the id 43214418053 and the changes 43214418054 to 43214418088 and 43214418089 to 43214418158.
#[test]
fn a_recorded_obu_stream_chains_and_a_lost_message_is_a_gap() {
    let links = recorded(&Channel::Obu);

    let mut check = ContinuityCheck::new();
    let verdicts: Vec<Continuity> = links.iter().map(|link| check.check(*link)).collect();
    assert_eq!(
        verdicts,
        [
            Continuity::Snapshot,
            Continuity::Chained,
            Continuity::Chained
        ]
    );

    let mut check = ContinuityCheck::new();
    assert_eq!(check.check(links[0]), Continuity::Snapshot);
    assert_eq!(
        check.check(links[2]),
        Continuity::Gap {
            expected: 43_214_418_054_u64.into(),
            received: 43_214_418_089_u64.into(),
        }
    );
}

/// The recorded changes start with 43214418054 to 43214418088. The id of the REST book is constructed.
#[test]
fn recorded_changes_follow_the_id_of_a_rest_book() {
    let links = recorded(&Channel::OrderBookUpdate);

    let mut check = ContinuityCheck::new();
    check.anchor(43_214_418_090_u64);
    let verdicts: Vec<Continuity> = links.iter().map(|link| check.check(*link)).collect();
    assert_eq!(
        verdicts,
        [
            Continuity::BeforeAnchor,
            Continuity::Chained,
            Continuity::Chained
        ]
    );
}

#[test]
fn each_book_of_a_limited_depth_is_a_snapshot_of_its_own_id() {
    assert_eq!(
        recorded(&Channel::OrderBook)[0],
        SequenceLink::Snapshot {
            last: 43_214_418_353_u64.into()
        }
    );
}
