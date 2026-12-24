//! [`Subscription`], what a program asks Gate to push, and the value sets of its parameters.

use hfat_core::{AuthKind, unknown_token_enum};

use super::{CandlestickInterval, Channel, ObuLevel, OrderBookUpdateFrequency, Topic};

/// One subscription. One request carries one subscription.
///
/// The same value subscribes and unsubscribes.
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

    /// Whole order books of `contract` with `limit` levels per side, on [`Channel::OrderBook`].
    ///
    /// The request asks for the price interval `0`, the only one that Gate documents.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#legacy-order-book-subscription>
    #[must_use]
    pub fn order_book(contract: impl Into<String>, limit: OrderBookLimit) -> Self {
        Self::public(
            Channel::OrderBook,
            vec![contract.into(), limit.to_string(), "0".to_owned()],
        )
    }

    /// Changes of the order book of `contract`, on [`Channel::OrderBookUpdate`].
    ///
    /// The book itself comes from
    /// [`Futures::get_depth_snapshot`](crate::futures::Futures::get_depth_snapshot) with
    /// [`with_id`](crate::futures::GetDepthSnapshot::with_id). Gate asks for the same number of
    /// levels there as in `level`.
    ///
    /// - `level`: how many levels per side the changes cover. Gate documents only
    ///   [`Level20`](OrderBookUpdateLevel::Level20) beside
    ///   [`Milliseconds20`](OrderBookUpdateFrequency::Milliseconds20).
    /// - none: `level` is not sent, and Gate chooses.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-update-subscription>
    #[must_use]
    pub fn order_book_update(
        contract: impl Into<String>,
        frequency: OrderBookUpdateFrequency,
        level: Option<OrderBookUpdateLevel>,
    ) -> Self {
        let mut payload = vec![contract.into(), frequency.to_string()];
        payload.extend(level.map(|level| level.to_string()));
        Self::public(Channel::OrderBookUpdate, payload)
    }

    /// The best bid and the best ask of each of `contracts`, on [`Channel::BookTicker`].
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#best-ask-bid-subscription>
    #[must_use]
    pub fn book_ticker<C: Into<String>>(contracts: impl IntoIterator<Item = C>) -> Self {
        Self::contracts(Channel::BookTicker, contracts)
    }

    /// The order book of each of `contracts` and then its changes, on [`Channel::Obu`].
    ///
    /// Gate accepts one subscription per contract on one connection and refuses a second one.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-v2-subscription>
    #[must_use]
    pub fn obu<C: AsRef<str>>(contracts: impl IntoIterator<Item = C>, level: ObuLevel) -> Self {
        Self::public(Channel::Obu, stream_names("ob", contracts, &level))
    }

    /// Whole RPI order books of `contract` with `limit` levels per side, on
    /// [`Channel::RpiOrderBook`].
    ///
    /// The request asks for the price interval `0`, the only one that Gate supports.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#rpi-order-book-subscription>
    #[must_use]
    pub fn rpi_order_book(contract: impl Into<String>, limit: RpiOrderBookLimit) -> Self {
        Self::public(
            Channel::RpiOrderBook,
            vec![contract.into(), limit.to_string(), "0".to_owned()],
        )
    }

    /// The RPI order book of each of `contracts` and then its changes, on [`Channel::RpiObu`].
    ///
    /// Gate accepts one subscription per stream on one connection.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#rpi-order-book-v2-subscription>
    #[must_use]
    pub fn rpi_obu<C: AsRef<str>>(contracts: impl IntoIterator<Item = C>, level: ObuLevel) -> Self {
        Self::public(Channel::RpiObu, stream_names("rpi_ob", contracts, &level))
    }

    /// The state of each of `contracts`, on [`Channel::Tickers`].
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#tickers-subscription>
    #[must_use]
    pub fn tickers<C: Into<String>>(contracts: impl IntoIterator<Item = C>) -> Self {
        Self::contracts(Channel::Tickers, contracts)
    }

    /// The public trades of each of `contracts`, on [`Channel::Trades`].
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#trades-subscription>
    #[must_use]
    pub fn trades<C: Into<String>>(contracts: impl IntoIterator<Item = C>) -> Self {
        Self::contracts(Channel::Trades, contracts)
    }

    /// The candlesticks of `contract`, on [`Channel::Candlesticks`].
    ///
    /// - `contract`: `BTC_USDT` for the candlesticks of the trades, `mark_BTC_USDT` for those of the
    ///   mark price and `index_BTC_USDT` for those of the index price.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#candlesticks-subscription>
    #[must_use]
    pub fn candlesticks(contract: impl Into<String>, interval: CandlestickInterval) -> Self {
        Self::public(
            Channel::Candlesticks,
            vec![interval.to_string(), contract.into()],
        )
    }

    /// The liquidation orders in each of `contracts`, on [`Channel::PublicLiquidates`].
    ///
    /// - `contracts`: `["!all"]` for every contract of the settlement currency.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#public-liquidate-order-subscription>
    #[must_use]
    pub fn public_liquidates<C: Into<String>>(contracts: impl IntoIterator<Item = C>) -> Self {
        Self::contracts(Channel::PublicLiquidates, contracts)
    }

    /// The precision and the risk limits of each of `contracts`, on [`Channel::ContractInfo`].
    ///
    /// - `contracts`: `["!all"]` for every contract of the settlement currency.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#contract-info-subscription>
    #[must_use]
    pub fn contract_info<C: Into<String>>(contracts: impl IntoIterator<Item = C>) -> Self {
        Self::contracts(Channel::ContractInfo, contracts)
    }

    /// The statistics of `contract`, on [`Channel::ContractStats`].
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#contract-stats-subscription>
    #[must_use]
    pub fn contract_stats(contract: impl Into<String>, interval: ContractStatsInterval) -> Self {
        Self::public(
            Channel::ContractStats,
            vec![contract.into(), interval.to_string()],
        )
    }

    /// The auto-deleveraging risk of each of `contracts`, on [`Channel::AdlWarning`].
    ///
    /// - `contracts`: `["!all"]` for every contract of the settlement currency. Gate refuses it
    ///   beside the name of a contract, and it refuses an empty list.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#adl-risk-warning-subscription>
    #[must_use]
    pub fn adl_warning<C: Into<String>>(contracts: impl IntoIterator<Item = C>) -> Self {
        Self::contracts(Channel::AdlWarning, contracts)
    }

    /// The orders of the account in `contract`, on [`Channel::Orders`]. The request is signed.
    ///
    /// - `user_id`: the id of the account that owns the API key.
    /// - `contract`: `!all` for every contract of the settlement currency.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#orders-subscription>
    #[must_use]
    pub fn orders(user_id: u64, contract: impl Into<String>) -> Self {
        Self::of_user(Channel::Orders, user_id, [contract])
    }

    /// The fills of the account in `contract`, on [`Channel::Usertrades`]. The request is signed.
    ///
    /// The parameters are those of [`orders`](Self::orders).
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#user-trades-subscription>
    #[must_use]
    pub fn usertrades(user_id: u64, contract: impl Into<String>) -> Self {
        Self::of_user(Channel::Usertrades, user_id, [contract])
    }

    /// The positions of the account in `contract`, on [`Channel::Positions`]. The request is signed.
    ///
    /// The parameters are those of [`orders`](Self::orders). Gate states that `user_id` is only a
    /// placeholder on this channel.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#positions-subscription>
    #[must_use]
    pub fn positions(user_id: u64, contract: impl Into<String>) -> Self {
        Self::of_user(Channel::Positions, user_id, [contract])
    }

    /// The changes of the balance of the account, on [`Channel::Balances`]. The request is signed.
    ///
    /// - `user_id`: the id of the account that owns the API key.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#balances-subscription>
    #[must_use]
    pub fn balances(user_id: u64) -> Self {
        Self::of_user(Channel::Balances, user_id, [] as [String; 0])
    }

    /// The liquidations of the account in `contract`, on [`Channel::Liquidates`]. The request is
    /// signed.
    ///
    /// The parameters are those of [`orders`](Self::orders).
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#liquidates-subscription>
    #[must_use]
    pub fn liquidates(user_id: u64, contract: impl Into<String>) -> Self {
        Self::of_user(Channel::Liquidates, user_id, [contract])
    }

    /// The auto-deleveragings of the account in `contract`, on [`Channel::AutoDeleverages`]. The request is
    /// signed.
    ///
    /// The parameters are those of [`orders`](Self::orders).
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#auto-deleverages-subscription>
    #[must_use]
    pub fn auto_deleverages(user_id: u64, contract: impl Into<String>) -> Self {
        Self::of_user(Channel::AutoDeleverages, user_id, [contract])
    }

    /// The closes of the positions of the account in `contract`, on [`Channel::PositionCloses`]. The request is
    /// signed.
    ///
    /// The parameters are those of [`orders`](Self::orders).
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#position-closes-subscription>
    #[must_use]
    pub fn position_closes(user_id: u64, contract: impl Into<String>) -> Self {
        Self::of_user(Channel::PositionCloses, user_id, [contract])
    }

    /// The reductions of the risk limit of the account in `contract`, on [`Channel::ReduceRiskLimits`]. The request is
    /// signed.
    ///
    /// The parameters are those of [`orders`](Self::orders).
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#reduce-risk-limits-subscription>
    #[must_use]
    pub fn reduce_risk_limits(user_id: u64, contract: impl Into<String>) -> Self {
        Self::of_user(Channel::ReduceRiskLimits, user_id, [contract])
    }

    /// The place of the positions of the account in `contract` in the queue of the
    /// auto-deleveraging, on [`Channel::PositionAdlRank`]. The request is signed.
    ///
    /// Gate documents no user id among the parameters of this channel.
    ///
    /// - `contract`: `!all` for every contract of the settlement currency.
    ///
    /// Vendor page:
    /// <https://www.gate.com/docs/developers/futures/ws/en/#positions-adl-subscription>
    #[must_use]
    pub fn position_adl_rank(contract: impl Into<String>) -> Self {
        Self::raw(
            Channel::PositionAdlRank,
            vec![contract.into()],
            AuthKind::Signed,
        )
    }

    /// The orders of the account in each of `contracts` before the clearing, on
    /// [`Channel::OrdersV2`]. The request is signed.
    ///
    /// Gate serves the channel only for contracts settled in USDT and only to an account of its
    /// unified account version `UTA3.0`. It sends no order at the subscription, and it does not
    /// repeat a message that a program missed. An invalid contract refuses the whole request.
    ///
    /// - `user_id`: the id of the account that owns the API key. Gate states that it cannot select
    ///   another account.
    /// - `contracts`: `["!all"]` for every contract.
    ///
    /// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#orders-v2-subscription>
    #[must_use]
    pub fn orders_v2<C: Into<String>>(
        user_id: u64,
        contracts: impl IntoIterator<Item = C>,
    ) -> Self {
        Self::of_user(Channel::OrdersV2, user_id, contracts)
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

    fn contracts<C: Into<String>>(
        channel: Channel,
        contracts: impl IntoIterator<Item = C>,
    ) -> Self {
        Self::public(channel, contracts.into_iter().map(Into::into).collect())
    }

    fn of_user<C: Into<String>>(
        channel: Channel,
        user_id: u64,
        contracts: impl IntoIterator<Item = C>,
    ) -> Self {
        let payload = std::iter::once(user_id.to_string())
            .chain(contracts.into_iter().map(Into::into))
            .collect();
        Self::raw(channel, payload, AuthKind::Signed)
    }
}

fn stream_names<C: AsRef<str>>(
    prefix: &str,
    contracts: impl IntoIterator<Item = C>,
    level: &ObuLevel,
) -> Vec<String> {
    contracts
        .into_iter()
        .map(|contract| format!("{prefix}.{}.{level}", contract.as_ref()))
        .collect()
}

unknown_token_enum! {
    /// The number of levels per side of [`Subscription::order_book`].
    ///
    /// verify: the parameter `limit` of
    /// <https://www.gate.com/docs/developers/futures/ws/en/#legacy-order-book-subscription>.
    pub enum OrderBookLimit {
        /// 1 level.
        Limit1 = "1",
        /// 5 levels.
        Limit5 = "5",
        /// 10 levels.
        Limit10 = "10",
        /// 20 levels.
        Limit20 = "20",
        /// 50 levels.
        Limit50 = "50",
        /// 100 levels.
        Limit100 = "100",
    }
}

unknown_token_enum! {
    /// The number of levels per side of [`Subscription::rpi_order_book`].
    ///
    /// verify: the parameter `limit` of
    /// <https://www.gate.com/docs/developers/futures/ws/en/#rpi-order-book-subscription>.
    pub enum RpiOrderBookLimit {
        /// 5 levels.
        Limit5 = "5",
        /// 10 levels.
        Limit10 = "10",
        /// 20 levels.
        Limit20 = "20",
        /// 50 levels.
        Limit50 = "50",
        /// 100 levels.
        Limit100 = "100",
    }
}

unknown_token_enum! {
    /// The number of levels per side that the changes of [`Subscription::order_book_update`] cover.
    ///
    /// verify: the parameter `level` of
    /// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-update-subscription>.
    pub enum OrderBookUpdateLevel {
        /// 20 levels.
        Level20 = "20",
        /// 50 levels.
        Level50 = "50",
        /// 100 levels.
        Level100 = "100",
    }
}

unknown_token_enum! {
    /// The interval of [`Subscription::contract_stats`].
    ///
    /// verify: the parameter `interval` of
    /// <https://www.gate.com/docs/developers/futures/ws/en/#contract-stats-subscription>.
    pub enum ContractStatsInterval {
        /// 1 minute.
        Minutes1 = "1m",
        /// 5 minutes.
        Minutes5 = "5m",
        /// 15 minutes.
        Minutes15 = "15m",
        /// 30 minutes.
        Minutes30 = "30m",
        /// 1 hour.
        Hours1 = "1h",
        /// 4 hours.
        Hours4 = "4h",
        /// 8 hours.
        Hours8 = "8h",
        /// 1 day.
        Days1 = "1d",
        /// 3 days.
        Days3 = "3d",
        /// 7 days.
        Days7 = "7d",
    }
}
