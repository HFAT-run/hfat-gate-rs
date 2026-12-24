//! The part of the decoder that both markets share: which kind of message a text is. It keeps no
//! state, so the order of the messages does not matter to it.

use std::borrow::Cow;
use std::fmt::Display;

use hfat_core::unknown_token_enum;
use hfat_core::ws::{Batch, Event, Field, Message, Undecodable, Vocabulary, batch_from_json};
use serde::Deserialize;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::value::RawValue;

use super::answer::{Acknowledgement, Answer, Refusal};
use super::push::Push;

unknown_token_enum! {
    /// The `event` of any message of Gate.
    enum MessageEvent {
        Subscribe = "subscribe",
        Unsubscribe = "unsubscribe",
        Update = "update",
        All = "all",
    }
}

/// The part of a message that says how to read the rest.
#[derive(Deserialize)]
struct Head<C> {
    channel: Option<C>,
    event: Field<MessageEvent>,
    error: Option<IgnoredAny>,
}

/// Reads an answer to a request, and hands any other message of a channel to `data`.
pub(crate) fn decode<C, V>(
    message: &Message,
    data: impl FnOnce(&Message, &C) -> Event<V>,
) -> Event<V>
where
    C: DeserializeOwned + Display,
    V: Vocabulary<Acknowledgement = Acknowledgement<C>, Refusal = Refusal<C>>,
{
    let Message::Text(text) = message else {
        return Event::Unknown(message.clone());
    };
    let head: Head<C> = match serde_json::from_slice(text) {
        Ok(head) => head,
        Err(source) => {
            return Event::Undecodable(Undecodable::new(message.clone(), None, source));
        }
    };
    let Some(channel) = head.channel else {
        return Event::Unknown(message.clone());
    };
    if head.error.is_some() {
        return read(message, &channel, |answer: Answer<C>| {
            Event::Refused(answer.into_refusal())
        });
    }
    match head.event {
        Field::Value(MessageEvent::Subscribe) => read(message, &channel, |answer: Answer<C>| {
            Event::Subscribed(answer.into_acknowledgement())
        }),
        Field::Value(MessageEvent::Unsubscribe) => read(message, &channel, |answer: Answer<C>| {
            Event::Unsubscribed(answer.into_acknowledgement())
        }),
        _ => data(message, &channel),
    }
}

/// Reads a push whose data is one object.
pub(crate) fn push<T, C, V>(
    message: &Message,
    channel: &C,
    data: impl FnOnce(Push<T, C>) -> V::Data,
) -> Event<V>
where
    T: DeserializeOwned,
    C: DeserializeOwned + Display,
    V: Vocabulary,
{
    read(message, channel, |push| Event::Data(data(push)))
}

/// Reads a push whose data is a list, element by element.
pub(crate) fn list<T, C, V>(
    message: &Message,
    channel: &C,
    data: impl FnOnce(Push<Batch<T>, C>) -> V::Data,
) -> Event<V>
where
    T: DeserializeOwned,
    C: DeserializeOwned + Display,
    V: Vocabulary,
{
    read(message, channel, |push: Push<&RawValue, C>| {
        let result = push.result.get();
        let array = if result.starts_with('{') {
            Cow::Owned(format!("[{result}]"))
        } else {
            Cow::Borrowed(result)
        };
        match batch_from_json(message, &array) {
            Ok(result) => Event::Data(data(Push {
                channel: push.channel,
                event: push.event,
                time: push.time,
                time_ms: push.time_ms,
                time_us: push.time_us,
                result,
            })),
            Err(source) => Event::Undecodable(Undecodable::new(
                message.clone(),
                Some(channel.to_string()),
                source,
            )),
        }
    })
}

/// Reads the whole message into `T`. A message that does not fit names its channel.
pub(crate) fn read<'a, T: Deserialize<'a>, V: Vocabulary>(
    message: &'a Message,
    channel: &impl Display,
    event: impl FnOnce(T) -> Event<V>,
) -> Event<V> {
    match serde_json::from_slice(message.as_bytes()) {
        Ok(content) => event(content),
        Err(source) => Event::Undecodable(Undecodable::new(
            message.clone(),
            Some(channel.to_string()),
            source,
        )),
    }
}
