use hfat_core::ws::{Continuity, ContinuityCheck, Message, Protocol, SequenceLink};

use crate::futures::Settle;
use crate::futures::ws::{Channel, Data, Event, FuturesWebSocket};

/// The links of the pushes of one channel in a recorded capture, in the order of their arrival.
fn recorded(capture: &str, wanted: &Channel) -> Vec<SequenceLink> {
    let named = format!(r#""channel":"{wanted}""#);
    capture
        .lines()
        .filter(|line| line.contains(&named))
        .map(link)
        .collect()
}

fn link(text: &str) -> SequenceLink {
    match FuturesWebSocket::new(Settle::Usdt).decode(&Message::text(text)) {
        Event::Data(Data::Obu(push)) => push.result.sequence_link(),
        Event::Data(Data::OrderBookUpdate(push)) => push.result.sequence_link(),
        Event::Data(Data::OrderBook(push)) => push.result.sequence_link(),
        other => panic!("{other:?} states no sequence: {text}"),
    }
}

const USDT: &str =
    include_str!("../../../../tests/fixtures/futures/ws/book_pushes_usdt__2026-08-11.jsonl");

/// The recorded stream is a whole book with the id 121453186619 and the changes 121453186620 and
/// 121453186621 to 121453186638. Both changes carry no side, and they still move the id.
#[test]
fn a_recorded_obu_stream_chains_and_a_lost_message_is_a_gap() {
    let links = recorded(USDT, &Channel::Obu);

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
            expected: 121_453_186_620_u64.into(),
            received: 121_453_186_621_u64.into(),
        }
    );
    assert_eq!(check.check(links[0]), Continuity::Snapshot);
}

/// The recorded changes are 121453186476 to 121453186551, then to 121453186580, then to
/// 121453186621. The ids of the REST books are constructed.
#[test]
fn recorded_changes_follow_the_id_of_a_rest_book() {
    let links = recorded(USDT, &Channel::OrderBookUpdate);

    let mut check = ContinuityCheck::new();
    check.anchor(121_453_186_560_u64);
    let verdicts: Vec<Continuity> = links.iter().map(|link| check.check(*link)).collect();
    assert_eq!(
        verdicts,
        [
            Continuity::BeforeAnchor,
            Continuity::Chained,
            Continuity::Chained
        ]
    );

    let mut check = ContinuityCheck::new();
    check.anchor(121_453_186_400_u64);
    assert_eq!(
        check.check(links[0]),
        Continuity::Gap {
            expected: 121_453_186_401_u64.into(),
            received: 121_453_186_476_u64.into(),
        }
    );
}

#[test]
fn each_legacy_book_is_a_snapshot_of_its_own_id() {
    assert_eq!(
        recorded(USDT, &Channel::OrderBook)[0],
        SequenceLink::Snapshot {
            last: 121_453_185_929_u64.into()
        }
    );
}

/// Constructed: `full` with `U` is still a whole book, and `full: false`, which Gate says it leaves
/// out, is a change.
#[test]
fn full_decides_before_the_first_id_and_a_change_without_it_states_no_place() {
    let update = |fields: &str| {
        link(&format!(
            r#"{{"channel":"futures.order_book_update","result":{{"s":"X",{fields},"u":9}}}}"#
        ))
    };
    let last = 9_u64.into();

    assert_eq!(
        update(r#""full":true,"U":5"#),
        SequenceLink::Snapshot { last }
    );
    assert_eq!(
        update(r#""full":false,"U":5"#),
        SequenceLink::Range {
            first: 5_u64.into(),
            last
        }
    );
    assert_eq!(update(r#""full":false"#), SequenceLink::Unstated);
}
