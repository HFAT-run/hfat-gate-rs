//! [`Channel`], the word with which Gate says what a message is about.

use hfat_core::unknown_token_enum;

unknown_token_enum! {
    /// A channel of the futures WebSocket.
    ///
    /// [`Channel::Unknown`] holds the name of any other channel, so
    /// [`Subscription::raw`](super::Subscription::raw) can subscribe to one that this release does
    /// not name. Its data arrives as [`Unknown`](hfat_core::ws::Event::Unknown).
    ///
    /// verify: the names are those of the sections of the vendor's page
    /// <https://www.gate.com/docs/developers/futures/ws/en/>.
    pub enum Channel {
        /// Whole order books of a limited depth. Gate calls the channel "Legacy".
        OrderBook = "futures.order_book",
        /// Changes of an order book that starts from a REST answer.
        OrderBookUpdate = "futures.order_book_update",
        /// The best bid and the best ask.
        BookTicker = "futures.book_ticker",
        /// "Order Book V2": a whole order book and then its changes, on one channel.
        Obu = "futures.obu",
        /// The same as [`Channel::OrderBook`] for the RPI (Retail Price Improvement) order book.
        RpiOrderBook = "futures.rpi_order_book",
        /// The same as [`Channel::Obu`] for the RPI (Retail Price Improvement) order book.
        RpiObu = "futures.rpi_obu",
        /// The prices, the funding and the 24-hour statistics of a contract.
        Tickers = "futures.tickers",
        /// The public trades.
        Trades = "futures.trades",
        /// The candlesticks of the trades, of the mark price or of the index price.
        Candlesticks = "futures.candlesticks",
        /// The liquidation orders of all accounts.
        PublicLiquidates = "futures.public_liquidates",
        /// The precision and the risk limits of a contract.
        ContractInfo = "futures.contract_info",
        /// The liquidations, the open interest and the long/short ratios of a contract.
        ContractStats = "futures.contract_stats",
        /// The auto-deleveraging risk of a contract market.
        AdlWarning = "futures.adl_warning",
        /// The orders of the account. Private.
        Orders = "futures.orders",
        /// The fills of the account. Private.
        Usertrades = "futures.usertrades",
        /// The positions of the account. Private.
        Positions = "futures.positions",
        /// The changes of the balance of the account. Private.
        Balances = "futures.balances",
        /// The liquidations of the account. Private.
        Liquidates = "futures.liquidates",
        /// The auto-deleveragings of the account. Private.
        AutoDeleverages = "futures.auto_deleverages",
        /// The closes of the positions of the account. Private.
        PositionCloses = "futures.position_closes",
        /// The reductions of the risk limits of the account. Private.
        ReduceRiskLimits = "futures.reduce_risk_limits",
        /// The place of the positions of the account in the queue of the auto-deleveraging. Private.
        PositionAdlRank = "futures.position_adl_rank",
        /// "Orders V2": the orders of the account before the clearing. Private.
        OrdersV2 = "futures.orders_v2",
        /// What Gate says about the connection. It needs no subscription, and its messages arrive as
        /// [`Notice`](hfat_core::ws::Event::Notice).
        System = "futures.system",
    }
}
