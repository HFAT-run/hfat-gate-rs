//! [`Subscription`], what a program asks Gate to push, and the value sets of its parameters.

use hfat_core::{AuthKind, unknown_token_enum};

use super::{CandlestickInterval, Channel, ObuLevel, OrderBookUpdateFrequency, Topic};

/// One subscription. One request carries one subscription.
///
/// The same value subscribes and unsubscribes.
///
/// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/>, the section of each
/// channel.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Subscription {
    topic: Topic,
    auth: AuthKind,
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a call reads `ObuLevel::Level50`, as every other request of the crate takes its enums"
)]
impl Subscription {
    /// A subscription in Gate's own words, for a channel or a parameter that has no constructor
    /// here.
    ///
    /// - `auth`: [`AuthKind::Signed`] for a private channel, which needs credentials, and
    ///   [`AuthKind::Public`] for a public one.
    #[must_use]
    pub fn raw(channel: Channel, payload: Vec<String>, auth: AuthKind) -> Self {
        Self {
            topic: Topic { channel, payload },
            auth,
        }
    }

    /// Whole order books of `currency_pair` with `depth` levels per side, one every `interval`, on
    /// [`Channel::OrderBook`].
    #[must_use]
    pub fn order_book(
        currency_pair: impl Into<String>,
        depth: OrderBookDepth,
        interval: OrderBookInterval,
    ) -> Self {
        Self::public(
            Channel::OrderBook,
            vec![
                currency_pair.into(),
                depth.to_string(),
                interval.to_string(),
            ],
        )
    }

    /// Changes of the order book of `currency_pair`, on [`Channel::OrderBookUpdate`].
    ///
    /// The book itself comes from [`Spot::get_order_book`](crate::spot::Spot::get_order_book) with
    /// [`with_id`](crate::spot::GetOrderBook::with_id).
    ///
    /// - `interval`: the time between two messages. Gate documents 20 levels per side for
    ///   [`Milliseconds20`](OrderBookUpdateFrequency::Milliseconds20) and 100 for
    ///   [`Milliseconds100`](OrderBookUpdateFrequency::Milliseconds100).
    #[must_use]
    pub fn order_book_update(
        currency_pair: impl Into<String>,
        interval: OrderBookUpdateFrequency,
    ) -> Self {
        Self::public(
            Channel::OrderBookUpdate,
            vec![currency_pair.into(), interval.to_string()],
        )
    }

    /// The best bid and the best ask of each of `currency_pairs`, on [`Channel::BookTicker`].
    #[must_use]
    pub fn book_ticker<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::currency_pairs(Channel::BookTicker, currency_pairs)
    }

    /// The order book of each of `currency_pairs` and then its changes, on [`Channel::Obu`].
    #[must_use]
    pub fn obu<P: AsRef<str>>(
        currency_pairs: impl IntoIterator<Item = P>,
        level: ObuLevel,
    ) -> Self {
        let streams = currency_pairs
            .into_iter()
            .map(|currency_pair| format!("ob.{}.{level}", currency_pair.as_ref()))
            .collect();
        Self::public(Channel::Obu, streams)
    }

    /// The last price and the 24-hour statistics of each of `currency_pairs`, on
    /// [`Channel::Tickers`].
    #[must_use]
    pub fn tickers<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::currency_pairs(Channel::Tickers, currency_pairs)
    }

    /// The public trades of each of `currency_pairs`, on [`Channel::Trades`].
    #[must_use]
    pub fn trades<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::currency_pairs(Channel::Trades, currency_pairs)
    }

    /// The public trades of each of `currency_pairs`, on [`Channel::TradesV2`]. Gate marks the
    /// channel deprecated, and [`Subscription::trades`] carries the same fields.
    #[must_use]
    pub fn trades_v2<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::currency_pairs(Channel::TradesV2, currency_pairs)
    }

    /// The candlesticks of `currency_pair`, on [`Channel::Candlesticks`].
    #[must_use]
    pub fn candlesticks(currency_pair: impl Into<String>, interval: CandlestickInterval) -> Self {
        Self::public(
            Channel::Candlesticks,
            vec![interval.to_string(), currency_pair.into()],
        )
    }

    /// The orders of the account in each of `currency_pairs`, on [`Channel::Orders`]. The request is
    /// signed.
    ///
    /// - `currency_pairs`: `["!all"]` for every currency pair.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#orders-channel>
    #[must_use]
    pub fn orders<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::of_account(Channel::Orders, currency_pairs)
    }

    /// The fills of the account in each of `currency_pairs`, on [`Channel::Usertrades`]. The request
    /// is signed.
    ///
    /// - `currency_pairs`: `["!all"]` for every currency pair.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#user-trades-channel>
    #[must_use]
    pub fn usertrades<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::of_account(Channel::Usertrades, currency_pairs)
    }

    /// The changes of the balances of the spot account, on [`Channel::Balances`]. The request is
    /// signed. Gate takes no parameter here and sends the changes of every currency.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#spot-balance-channel>
    #[must_use]
    pub fn balances() -> Self {
        Self::of_whole_account(Channel::Balances)
    }

    /// The price-triggered orders of the account in each of `currency_pairs`, on
    /// [`Channel::Priceorders`]. The request is signed.
    ///
    /// - `currency_pairs`: `["!all"]` for every currency pair.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#priceorders-channel>
    #[must_use]
    pub fn priceorders<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::of_account(Channel::Priceorders, currency_pairs)
    }

    /// The orders of the account without the amounts of the fee, on [`Channel::OrdersV2`]. The
    /// request is signed.
    ///
    /// The parameters are those of [`orders`](Self::orders).
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#orders-channel-v2-lite>
    #[must_use]
    pub fn orders_v2<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::of_account(Channel::OrdersV2, currency_pairs)
    }

    /// The fills of the account without the fee, on [`Channel::UsertradesV2`]. The request is
    /// signed.
    ///
    /// The parameters are those of [`usertrades`](Self::usertrades).
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#user-trades-channel-v2-lite>
    #[must_use]
    pub fn usertrades_v2<P: Into<String>>(currency_pairs: impl IntoIterator<Item = P>) -> Self {
        Self::of_account(Channel::UsertradesV2, currency_pairs)
    }

    /// The changes of the balances of the margin accounts, on [`Channel::MarginBalances`]. The
    /// request is signed. Gate takes no parameter here.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#margin-balance-channel>
    #[must_use]
    pub fn margin_balances() -> Self {
        Self::of_whole_account(Channel::MarginBalances)
    }

    /// The changes of the funding balances, on [`Channel::FundingBalances`]. The request is signed.
    /// Gate takes no parameter here.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#funding-balance-channel>
    #[must_use]
    pub fn funding_balances() -> Self {
        Self::of_whole_account(Channel::FundingBalances)
    }

    /// The changes of the balances of the cross margin account, on [`Channel::CrossBalances`]. The
    /// request is signed. Gate takes no parameter here.
    ///
    /// Gate states that an open order changes no balance here until it is filled, at least in part.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#cross-margin-balance-channel>
    #[must_use]
    pub fn cross_balances() -> Self {
        Self::of_whole_account(Channel::CrossBalances)
    }

    /// The loans and the repayments of the cross margin account, on [`Channel::CrossLoan`]. The
    /// request is signed. Gate takes no parameter here.
    ///
    /// Gate marks the channel deprecated, because its data "was out of date".
    /// [`cross_balances`](Self::cross_balances) reports the same changes without the amount borrowed.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/apiv4/ws/en/#cross-margin-loan-channel-deprecated>
    #[must_use]
    pub fn cross_loan() -> Self {
        Self::of_whole_account(Channel::CrossLoan)
    }

    /// The channel and the parameters.
    #[must_use]
    pub fn topic(&self) -> &Topic {
        &self.topic
    }

    /// Whether the request is signed.
    #[must_use]
    pub fn auth(&self) -> AuthKind {
        self.auth
    }

    fn public(channel: Channel, payload: Vec<String>) -> Self {
        Self::raw(channel, payload, AuthKind::Public)
    }

    fn currency_pairs<P: Into<String>>(
        channel: Channel,
        currency_pairs: impl IntoIterator<Item = P>,
    ) -> Self {
        Self::public(
            channel,
            currency_pairs.into_iter().map(Into::into).collect(),
        )
    }

    fn of_account<P: Into<String>>(
        channel: Channel,
        currency_pairs: impl IntoIterator<Item = P>,
    ) -> Self {
        let payload = currency_pairs.into_iter().map(Into::into).collect();
        Self::raw(channel, payload, AuthKind::Signed)
    }

    /// A private channel that takes no parameter.
    fn of_whole_account(channel: Channel) -> Self {
        Self::raw(channel, Vec::new(), AuthKind::Signed)
    }
}

unknown_token_enum! {
    /// The number of levels per side of [`Subscription::order_book`].
    ///
    /// verify: the parameters of the channel `spot.order_book` on
    /// <https://www.gate.com/docs/developers/apiv4/ws/en/>.
    pub enum OrderBookDepth {
        /// 5 levels.
        Depth5 = "5",
        /// 10 levels.
        Depth10 = "10",
        /// 20 levels.
        Depth20 = "20",
        /// 50 levels.
        Depth50 = "50",
        /// 100 levels.
        Depth100 = "100",
    }
}

unknown_token_enum! {
    /// How often Gate pushes the book of [`Subscription::order_book`].
    ///
    /// verify: the parameters of the channel `spot.order_book` on
    /// <https://www.gate.com/docs/developers/apiv4/ws/en/>.
    pub enum OrderBookInterval {
        /// Every 100 ms.
        Milliseconds100 = "100ms",
        /// Every 1000 ms.
        Milliseconds1000 = "1000ms",
    }
}
