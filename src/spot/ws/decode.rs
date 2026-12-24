//! The decoder of the spot market: the type of the data of each channel.

use std::convert::Infallible;

use hfat_core::ws::{Batch, Message, Vocabulary};

use super::{
    Acknowledgement, Balance, BookTicker, Candlestick, Channel, CrossLoan, FundingBalance,
    MarginBalance, ObuUpdate, Order, OrderBook, OrderBookUpdate, OrderV2, PriceOrder, Push,
    Refusal, SystemNotice, Ticker, Trade, Usertrade, UsertradeV2,
};
use crate::websocket::decode::{list, push, read};

const PONG: &str = "spot.pong";

/// What one message of the spot WebSocket says.
pub type Event = hfat_core::ws::Event<SpotVocabulary>;

/// The types that the spot WebSocket puts into an [`Event`].
///
/// A subscription needs no login of the connection, and Gate does not end a subscription on its own,
/// so no value of those two variants exists.
#[derive(Debug)]
pub enum SpotVocabulary {}

impl Vocabulary for SpotVocabulary {
    type Data = Data;
    type Acknowledgement = Acknowledgement;
    type LoggedIn = Infallible;
    type Refusal = Refusal;
    type SubscriptionEnd = Infallible;
    type Notice = Push<SystemNotice>;
}

/// The data of a push, with one variant per channel.
///
/// The elements of a [`Batch`] stand alone. An element that cannot be read is an `Err` at its place,
/// and the push is still data.
#[derive(Debug)]
#[non_exhaustive]
pub enum Data {
    /// A whole order book, from [`Channel::OrderBook`].
    OrderBook(Push<OrderBook>),
    /// A change of an order book, from [`Channel::OrderBookUpdate`].
    OrderBookUpdate(Push<OrderBookUpdate>),
    /// The best bid and the best ask, from [`Channel::BookTicker`].
    BookTicker(Push<BookTicker>),
    /// A whole order book or a change of one, from [`Channel::Obu`].
    Obu(Push<ObuUpdate>),
    /// The last price and the statistics of a currency pair, from [`Channel::Tickers`].
    Tickers(Push<Ticker>),
    /// A public trade, from [`Channel::Trades`].
    Trades(Push<Trade>),
    /// A public trade, from [`Channel::TradesV2`].
    TradesV2(Push<Trade>),
    /// A candlestick, from [`Channel::Candlesticks`].
    Candlesticks(Push<Candlestick>),
    /// Orders of the account, from [`Channel::Orders`].
    Orders(Push<Batch<Order>>),
    /// Orders of the account without the amounts of the fee, from [`Channel::OrdersV2`].
    OrdersV2(Push<Batch<OrderV2>>),
    /// Fills of the account, from [`Channel::Usertrades`].
    Usertrades(Push<Batch<Usertrade>>),
    /// Fills of the account without the fee, from [`Channel::UsertradesV2`].
    UsertradesV2(Push<Batch<UsertradeV2>>),
    /// Changes of the balances of the spot account, from [`Channel::Balances`].
    Balances(Push<Batch<Balance>>),
    /// Changes of the balances of the margin accounts, from [`Channel::MarginBalances`].
    MarginBalances(Push<Batch<MarginBalance>>),
    /// Changes of the funding balances, from [`Channel::FundingBalances`].
    FundingBalances(Push<Batch<FundingBalance>>),
    /// Changes of the balances of the cross margin account, from [`Channel::CrossBalances`].
    CrossBalances(Push<Batch<Balance>>),
    /// A loan or a repayment of the cross margin account, from [`Channel::CrossLoan`].
    CrossLoan(Push<CrossLoan>),
    /// A price-triggered order of the account, from [`Channel::Priceorders`]. The box keeps the events
    /// of the other channels small.
    Priceorders(Push<Box<PriceOrder>>),
}

pub(super) fn decode(message: &Message) -> Event {
    crate::websocket::decode::decode(message, data)
}

/// Reads a message that answers no subscription.
fn data(message: &Message, channel: &Channel) -> Event {
    match channel {
        Channel::OrderBook => push(message, channel, Data::OrderBook),
        Channel::OrderBookUpdate => push(message, channel, Data::OrderBookUpdate),
        Channel::BookTicker => push(message, channel, Data::BookTicker),
        Channel::Obu => push(message, channel, Data::Obu),
        Channel::Tickers => push(message, channel, Data::Tickers),
        Channel::Trades => push(message, channel, Data::Trades),
        Channel::TradesV2 => push(message, channel, Data::TradesV2),
        Channel::Candlesticks => push(message, channel, Data::Candlesticks),
        Channel::Orders => list(message, channel, Data::Orders),
        Channel::OrdersV2 => list(message, channel, Data::OrdersV2),
        Channel::Usertrades => list(message, channel, Data::Usertrades),
        Channel::UsertradesV2 => list(message, channel, Data::UsertradesV2),
        Channel::Balances => list(message, channel, Data::Balances),
        Channel::MarginBalances => list(message, channel, Data::MarginBalances),
        Channel::FundingBalances => list(message, channel, Data::FundingBalances),
        Channel::CrossBalances => list(message, channel, Data::CrossBalances),
        Channel::CrossLoan => push(message, channel, Data::CrossLoan),
        Channel::Priceorders => push(message, channel, Data::Priceorders),
        Channel::System => read(message, channel, Event::Notice),
        Channel::Unknown(name) if name == PONG => Event::Pong,
        Channel::Unknown(_) => Event::Unknown(message.clone()),
    }
}

#[cfg(test)]
mod private_push_tests;
#[cfg(test)]
mod push_tests;
#[cfg(test)]
mod sequence_tests;
#[cfg(test)]
mod tests;
