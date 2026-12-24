//! The one rule by which every channel of changes states its sequence.

use hfat_core::ws::SequenceLink;

pub(crate) fn sequence_link(full: Option<bool>, first: Option<u64>, last: u64) -> SequenceLink {
    let last = last.into();
    if full == Some(true) {
        return SequenceLink::Snapshot { last };
    }
    match first {
        Some(first) => SequenceLink::Range {
            first: first.into(),
            last,
        },
        None => SequenceLink::Unstated,
    }
}
