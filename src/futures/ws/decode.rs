//! The decoder of the futures market: the type of the data of each channel.

use std::convert::Infallible;

use hfat_core::ws::{Batch, Message, Vocabulary};

use super::{
    Acknowledgement, AdlWarning, AutoDeleverage, Balance, BookTicker, Candlestick, Channel,
    ContractInfo, ContractStats, Liquidate, ObuUpdate, Order, OrderBook, OrderBookUpdate, OrderV2,
    Position, PositionAdlRank, PositionClose, PublicLiquidate, Push, ReduceRiskLimit, Refusal,
    SystemNotice, Ticker, Trade, Usertrade,
};
use crate::websocket::decode::{list, push, read};

const PONG: &str = "futures.pong";

/// What one message of the futures WebSocket says.
pub type Event = hfat_core::ws::Event<FuturesVocabulary>;

/// The types that the futures WebSocket puts into an [`Event`].
///
/// Gate has no login for the connection and does not end a subscription on its own, so no value of
/// those two variants exists.
#[derive(Debug)]
pub enum FuturesVocabulary {}

impl Vocabulary for FuturesVocabulary {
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
    /// A whole RPI order book, from [`Channel::RpiOrderBook`].
    RpiOrderBook(Push<OrderBook>),
    /// A whole RPI order book or a change of one, from [`Channel::RpiObu`].
    RpiObu(Push<ObuUpdate>),
    /// The state of contracts, from [`Channel::Tickers`].
    Tickers(Push<Batch<Ticker>>),
    /// Public trades, from [`Channel::Trades`].
    Trades(Push<Batch<Trade>>),
    /// Candlesticks, from [`Channel::Candlesticks`].
    Candlesticks(Push<Batch<Candlestick>>),
    /// Liquidation orders of one contract, from [`Channel::PublicLiquidates`].
    PublicLiquidates(Push<Batch<PublicLiquidate>>),
    /// The precision and the risk limits of a contract, from [`Channel::ContractInfo`].
    ContractInfo(Push<ContractInfo>),
    /// The statistics of a contract, from [`Channel::ContractStats`].
    ContractStats(Push<Batch<ContractStats>>),
    /// The auto-deleveraging risk of a contract market, from [`Channel::AdlWarning`].
    AdlWarning(Push<AdlWarning>),
    /// Orders of the account, from [`Channel::Orders`].
    Orders(Push<Batch<Order>>),
    /// Fills of the account, from [`Channel::Usertrades`].
    Usertrades(Push<Batch<Usertrade>>),
    /// Positions of the account, from [`Channel::Positions`].
    Positions(Push<Batch<Position>>),
    /// Changes of the balance of the account, from [`Channel::Balances`].
    Balances(Push<Batch<Balance>>),
    /// Liquidations of the account, from [`Channel::Liquidates`].
    Liquidates(Push<Batch<Liquidate>>),
    /// Auto-deleveragings of the account, from [`Channel::AutoDeleverages`].
    AutoDeleverages(Push<Batch<AutoDeleverage>>),
    /// Closes of positions of the account, from [`Channel::PositionCloses`].
    PositionCloses(Push<Batch<PositionClose>>),
    /// Reductions of risk limits of the account, from [`Channel::ReduceRiskLimits`].
    ReduceRiskLimits(Push<Batch<ReduceRiskLimit>>),
    /// The place of positions of the account in the queue of the auto-deleveraging, from
    /// [`Channel::PositionAdlRank`].
    PositionAdlRank(Push<Batch<PositionAdlRank>>),
    /// Orders of the account before the clearing, from [`Channel::OrdersV2`].
    OrdersV2(Push<Batch<OrderV2>>),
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
        Channel::RpiOrderBook => push(message, channel, Data::RpiOrderBook),
        Channel::RpiObu => push(message, channel, Data::RpiObu),
        Channel::Tickers => list(message, channel, Data::Tickers),
        Channel::Trades => list(message, channel, Data::Trades),
        Channel::Candlesticks => list(message, channel, Data::Candlesticks),
        Channel::PublicLiquidates => list(message, channel, Data::PublicLiquidates),
        Channel::ContractInfo => push(message, channel, Data::ContractInfo),
        Channel::ContractStats => list(message, channel, Data::ContractStats),
        Channel::AdlWarning => push(message, channel, Data::AdlWarning),
        Channel::Orders => list(message, channel, Data::Orders),
        Channel::Usertrades => list(message, channel, Data::Usertrades),
        Channel::Positions => list(message, channel, Data::Positions),
        Channel::Balances => list(message, channel, Data::Balances),
        Channel::Liquidates => list(message, channel, Data::Liquidates),
        Channel::AutoDeleverages => list(message, channel, Data::AutoDeleverages),
        Channel::PositionCloses => list(message, channel, Data::PositionCloses),
        Channel::ReduceRiskLimits => list(message, channel, Data::ReduceRiskLimits),
        Channel::PositionAdlRank => list(message, channel, Data::PositionAdlRank),
        Channel::OrdersV2 => list(message, channel, Data::OrdersV2),
        Channel::System => read(message, channel, Event::Notice),
        Channel::Unknown(name) if name == PONG => Event::Pong,
        Channel::Unknown(_) => Event::Unknown(message.clone()),
    }
}

#[cfg(test)]
mod market_push_tests;
#[cfg(test)]
mod private_push_tests;
#[cfg(test)]
mod push_tests;
#[cfg(test)]
mod tests;
