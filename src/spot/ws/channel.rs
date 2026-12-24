//! [`Channel`], the word with which Gate says what a message is about.

use hfat_core::unknown_token_enum;

unknown_token_enum! {
    /// A channel of the spot WebSocket.
    ///
    /// [`Channel::Unknown`] holds the name of any other channel, so
    /// [`Subscription::raw`](super::Subscription::raw) can subscribe to one that this release does
    /// not name. Its data arrives as [`Unknown`](hfat_core::ws::Event::Unknown).
    ///
    /// verify: the names are those of the channels of the vendor's page
    /// <https://www.gate.com/docs/developers/apiv4/ws/en/>.
    pub enum Channel {
        /// Whole order books of a limited depth.
        OrderBook = "spot.order_book",
        /// Changes of an order book that starts from a REST answer.
        OrderBookUpdate = "spot.order_book_update",
        /// The best bid and the best ask.
        BookTicker = "spot.book_ticker",
        /// "Order Book V2": a whole order book and then its changes, on one channel.
        Obu = "spot.obu",
        /// The last price and the 24-hour statistics of a currency pair.
        Tickers = "spot.tickers",
        /// The public trades.
        Trades = "spot.trades",
        /// The public trades too. Gate marks this channel deprecated.
        TradesV2 = "spot.trades_v2",
        /// The candlesticks.
        Candlesticks = "spot.candlesticks",
        /// The orders of the account. Private.
        Orders = "spot.orders",
        /// The orders of the account without the amounts of the fee. Private.
        OrdersV2 = "spot.orders_v2",
        /// The fills of the account. Private.
        Usertrades = "spot.usertrades",
        /// The fills of the account without the fee. Private.
        UsertradesV2 = "spot.usertrades_v2",
        /// The changes of the balances of the spot account. Private.
        Balances = "spot.balances",
        /// The changes of the balances of the margin accounts. Private.
        MarginBalances = "spot.margin_balances",
        /// The changes of the funding balances. Private.
        FundingBalances = "spot.funding_balances",
        /// The changes of the balances of the cross margin account. Private.
        CrossBalances = "spot.cross_balances",
        /// The loans and the repayments of the cross margin account. Private. Gate marks this channel
        /// deprecated.
        CrossLoan = "spot.cross_loan",
        /// The price-triggered orders of the account. Private.
        Priceorders = "spot.priceorders",
        /// What Gate says about the connection. It needs no subscription, and its messages arrive as
        /// [`Notice`](hfat_core::ws::Event::Notice).
        System = "spot.system",
    }
}
