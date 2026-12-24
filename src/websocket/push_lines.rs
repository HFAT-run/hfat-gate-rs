//! The form in which the tests of both markets write a push of a private channel, to compare it with a
//! file `*.expected.txt` that a separate reader wrote.

use std::fmt::Display;

use hfat_core::ws::{Batch, Field, UndecodableElement};
use rust_decimal::Decimal;

use super::Push;

/// A value as the file writes it.
///
/// - none: Gate sent no value. The line then lacks the key, because `-` is a value of Gate here.
pub(crate) trait Show {
    fn show(&self) -> Option<String>;
}

macro_rules! show_as_text {
    ($($type:ty),* $(,)?) => {
        $(impl $crate::websocket::push_lines::Show for $type {
            fn show(&self) -> Option<String> {
                Some(self.to_string())
            }
        })*
    };
}
pub(crate) use show_as_text;

show_as_text!(u64, i64, bool, String);

impl Show for Decimal {
    fn show(&self) -> Option<String> {
        Some(self.normalize().to_string())
    }
}

impl<T: Show> Show for Field<T> {
    fn show(&self) -> Option<String> {
        assert!(!self.is_unreadable());
        self.value().and_then(Show::show)
    }
}

/// The line of one element, with the keys in the order of the call.
macro_rules! fields {
    ($value:expr, $($field:ident)*) => {{
        let fields = [$((stringify!($field), $crate::websocket::push_lines::Show::show(&$value.$field))),*];
        let shown: Vec<String> = fields
            .into_iter()
            .filter_map(|(name, value)| Some(format!("{}={}", name.trim_start_matches("r#"), value?)))
            .collect();
        format!("  {}", shown.join(" "))
    }};
}
pub(crate) use fields;

fn head<T, C: Display>(push: &Push<T, C>) -> String {
    format!(
        "{} {} {} {} time_us={}",
        push.channel,
        push.event.value().unwrap(),
        push.time.value().unwrap(),
        push.time_ms.value().unwrap(),
        push.time_us.show().as_deref().unwrap_or("-")
    )
}

/// The lines of a push whose data is a list.
pub(crate) fn list<T, C: Display>(
    push: Push<Batch<T>, C>,
    line: impl Fn(T) -> String,
) -> Vec<String> {
    let head = head(&push);
    let elements = push
        .result
        .into_iter()
        .map(|element| line(element.unwrap()));
    std::iter::once(head).chain(elements).collect()
}

/// The lines of a push whose data is one object.
#[cfg(feature = "spot")]
pub(crate) fn object<T, C: Display>(push: Push<T, C>, line: impl Fn(T) -> String) -> Vec<String> {
    vec![head(&push), line(push.result)]
}

/// The failure of each element of a batch.
pub(crate) fn failures<T>(batch: Batch<T>) -> Vec<Option<UndecodableElement>> {
    batch.into_iter().map(Result::err).collect()
}
