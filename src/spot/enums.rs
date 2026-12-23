//! The value sets of the spot answers. Each enum keeps a value that this release does not name
//! as `Unknown` with the text that Gate sent, so a new value never fails an answer.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the response tables of the spot
//! section.

hfat_core::unknown_token_enum! {
    /// How a currency pair can be traded, in `trade_status` of a [`CurrencyPair`](super::types::CurrencyPair).
    ///
    /// values: `tradable`, `buyable`, `sellable`, `untradable`.
    pub enum TradeStatus {
        /// The pair can be bought and sold.
        Tradable = "tradable",
        /// The pair can only be bought.
        Buyable = "buyable",
        /// The pair can only be sold.
        Sellable = "sellable",
        /// The pair can be neither bought nor sold.
        Untradable = "untradable",
    }
}

hfat_core::unknown_token_enum! {
    /// A category of a currency, in `category` of a [`Currency`](super::types::Currency).
    ///
    /// values: `stocks`, `metals`, `indices`, `forex`, `commodities`. Gate also sends `gstocks`,
    /// `ondo-stocks` and `xstocks` (sourced 2026-10-28), which its text does not list, and they
    /// read as `Unknown`.
    pub enum CurrencyCategory {
        /// Stocks.
        Stocks = "stocks",
        /// Metals.
        Metals = "metals",
        /// Indices.
        Indices = "indices",
        /// Forex.
        Forex = "forex",
        /// Commodities.
        Commodities = "commodities",
    }
}

hfat_core::unknown_token_enum! {
    /// The side of a trade or an order, in `side` of a [`Trade`](super::types::Trade), of an
    /// [`Order`](super::types::Order), of a [`CreateSpotOrder`](super::CreateSpotOrder) and of the
    /// order that a price trigger places. Gate documents one value set for all of them.
    ///
    /// values: `buy`, `sell`.
    pub enum TradeSide {
        /// The order bought.
        Buy = "buy",
        /// The order sold.
        Sell = "sell",
    }
}

hfat_core::unknown_token_enum! {
    /// The role of the account in a trade, in `role` of a [`Trade`](super::types::Trade).
    ///
    /// values: `taker`, `maker`.
    pub enum TradeRole {
        /// The order took liquidity.
        Taker = "taker",
        /// The order provided liquidity.
        Maker = "maker",
    }
}

hfat_core::unknown_token_enum! {
    /// The kind of a currency pair, in `type` of a [`CurrencyPair`](super::types::CurrencyPair).
    ///
    /// values: `normal`, `premarket`.
    pub enum CurrencyPairType {
        /// A pair of the regular market.
        Normal = "normal",
        /// A pair of Gate's pre-market trading, before the regular listing.
        Premarket = "premarket",
    }
}

hfat_core::unknown_token_enum! {
    /// The state of an order, in `status` of an [`Order`](super::types::Order).
    ///
    /// values: `open`, `closed`, `cancelled`.
    pub enum OrderStatus {
        /// The order waits to be filled.
        Open = "open",
        /// The order is closed.
        Closed = "closed",
        /// The order is cancelled.
        Cancelled = "cancelled",
    }
}

hfat_core::unknown_token_enum! {
    /// The type of an order, in `type` of an [`Order`](super::types::Order), of a
    /// [`CreateSpotOrder`](super::CreateSpotOrder) and of the order that a price trigger places.
    ///
    /// values: `limit`, `market`.
    pub enum OrderType {
        /// A limit order.
        Limit = "limit",
        /// A market order.
        Market = "market",
    }
}

hfat_core::unknown_token_enum! {
    /// The account of an order, in `account` of an [`Order`](super::types::Order) and of a
    /// [`CreateSpotOrder`](super::CreateSpotOrder).
    ///
    /// values: `spot`, `margin` and `unified`, which Gate's REST text on the order field lists,
    /// and `cross_margin`, which Gate's spot WebSocket API names for the account of an order.
    /// Gate does not state whether its REST order routes send `cross_margin`.
    pub enum OrderAccount {
        /// The spot account.
        Spot = "spot",
        /// The margin account, which Gate calls the leveraged account.
        Margin = "margin",
        /// The unified account.
        Unified = "unified",
        /// The cross margin account. The order channels of Gate's spot WebSocket API name this
        /// value, and Gate's REST text on the order field does not list it.
        CrossMargin = "cross_margin",
    }
}

hfat_core::unknown_token_enum! {
    /// The time in force of an order, in `time_in_force` of an [`Order`](super::types::Order) and
    /// of a [`CreateSpotOrder`](super::CreateSpotOrder).
    ///
    /// values: `gtc`, `ioc`, `poc`, `fok`. Gate supports only `ioc` and `fok` on a market order.
    pub enum TimeInForce {
        /// Good till cancelled.
        Gtc = "gtc",
        /// Immediate or cancelled, taker only.
        Ioc = "ioc",
        /// Pending or cancelled: a post-only order, which Gate charges the maker fee.
        Poc = "poc",
        /// Fill or kill: the order fills completely or not at all.
        Fok = "fok",
    }
}

hfat_core::unknown_token_enum! {
    /// The self-trade prevention action of an order, in `stp_act` of an
    /// [`Order`](super::types::Order) and of a [`CreateSpotOrder`](super::CreateSpotOrder).
    ///
    /// values: `cn`, `co`, `cb`, `-`.
    pub enum StpAct {
        /// Cancel newest: the newer of the two orders is cancelled.
        Cn = "cn",
        /// Cancel oldest: the older of the two orders is cancelled.
        Co = "co",
        /// Cancel both orders.
        Cb = "cb",
        /// Gate's token `-`: no self-trade prevention action is set.
        NotSet = "-",
    }
}

hfat_core::unknown_token_enum! {
    /// How an order finished, in `finish_as` of an [`Order`](super::types::Order).
    ///
    /// values: `open`, `filled`, `cancelled`, `liquidate_cancelled`, `depth_not_enough`,
    /// `trader_not_enough`, `small`, `ioc`, `poc`, `fok`, `stp`, `price_protect_cancelled`,
    /// `unknown`, and `unified_check_failed`, which the changelog of Gate's spot WebSocket API
    /// announces for `finish_as` and Gate's response table of the order does not list.
    ///
    /// Gate's token `unknown` is the variant [`UnknownReason`](Self::UnknownReason). The variant
    /// `Unknown` holds a token that this release does not name.
    pub enum FinishAs {
        /// Gate's token `open`: the order is pending processing.
        Open = "open",
        /// The order is fully filled.
        Filled = "filled",
        /// The user cancelled the order.
        Cancelled = "cancelled",
        /// Gate cancelled the order because of a liquidation.
        LiquidateCancelled = "liquidate_cancelled",
        /// Gate cancelled the order because the order book was not deep enough.
        DepthNotEnough = "depth_not_enough",
        /// Gate cancelled the order because the counterparty liquidity was not enough.
        TraderNotEnough = "trader_not_enough",
        /// The order size was too small.
        Small = "small",
        /// The order was not filled at once, and its time in force is `ioc`.
        Ioc = "ioc",
        /// The order did not meet the post-only requirement of time in force `poc`.
        Poc = "poc",
        /// The order was not filled completely at once, and its time in force is `fok`.
        Fok = "fok",
        /// Gate cancelled the order to prevent a self-trade.
        Stp = "stp",
        /// Gate cancelled the order by price protection.
        PriceProtectCancelled = "price_protect_cancelled",
        /// Gate finished the order because a check of the unified account failed.
        UnifiedCheckFailed = "unified_check_failed",
        /// Gate's token `unknown`, which Gate documents as an unknown reason.
        UnknownReason = "unknown",
    }
}

hfat_core::unknown_token_enum! {
    /// The condition of a price trigger, in `rule` of a
    /// [`SpotPriceTrigger`](super::types::SpotPriceTrigger) and of a
    /// [`CreateSpotPriceTrigger`](super::CreateSpotPriceTrigger).
    ///
    /// values: `>=`, `<=`.
    pub enum PriceTriggerRule {
        /// Gate's token `>=`: the trigger fires when the market price is greater than or equal to
        /// the trigger price.
        GreaterThanOrEqual = ">=",
        /// Gate's token `<=`: the trigger fires when the market price is less than or equal to
        /// the trigger price.
        LessThanOrEqual = "<=",
    }
}

hfat_core::unknown_token_enum! {
    /// The account of a price-triggered order, in `account` of a
    /// [`SpotPricePutOrder`](super::types::SpotPricePutOrder), of a
    /// [`CreateSpotPricePutOrder`](super::CreateSpotPricePutOrder) and of the requests
    /// [`ListSpotPriceTriggeredOrders`](super::ListSpotPriceTriggeredOrders) and
    /// [`CancelAllSpotPriceTriggeredOrders`](super::CancelAllSpotPriceTriggeredOrders).
    ///
    /// values: `normal`, `margin`, `unified`. Gate states that a unified account must send
    /// `unified`. The spot account is `normal` here and `spot` in [`OrderAccount`].
    pub enum PriceOrderAccount {
        /// Spot trading.
        Normal = "normal",
        /// Margin trading.
        Margin = "margin",
        /// The unified account.
        Unified = "unified",
    }
}

hfat_core::unknown_token_enum! {
    /// The time in force of the order that a price trigger places, in `time_in_force` of a
    /// [`SpotPricePutOrder`](super::types::SpotPricePutOrder) and of a
    /// [`CreateSpotPricePutOrder`](super::CreateSpotPricePutOrder).
    ///
    /// values: `gtc`, `ioc`. Gate offers fewer values here than in [`TimeInForce`].
    pub enum PriceOrderTimeInForce {
        /// Good till cancelled.
        Gtc = "gtc",
        /// Immediate or cancelled, taker only.
        Ioc = "ioc",
    }
}

hfat_core::unknown_token_enum! {
    /// The state of a price-triggered order, in `status` of a
    /// [`SpotPriceTriggeredOrder`](super::types::SpotPriceTriggeredOrder).
    ///
    /// values: `open`, `cancelled`, `finish`, `failed`, `expired`. Gate's printed examples carry
    /// an empty `status`, which reads as `Unknown`.
    pub enum PriceOrderStatus {
        /// The trigger is running.
        Open = "open",
        /// The user cancelled the price-triggered order.
        ///
        /// Gate's list prints `cancelled`, and a recorded answer of a cancelled order carried
        /// `canceled` on the cancel and on a later read (sourced 2026-10-30). Both spellings read
        /// as this variant, which writes `cancelled`.
        Cancelled = "cancelled" | "canceled",
        /// Gate's token `finish`: the price-triggered order completed successfully.
        Finish = "finish",
        /// Gate failed to execute the price-triggered order.
        Failed = "failed",
        /// The price-triggered order expired.
        Expired = "expired",
    }
}

hfat_core::unknown_token_enum! {
    /// The orders that [`ListSpotPriceTriggeredOrders`](super::ListSpotPriceTriggeredOrders) asks
    /// for, in its `status` parameter.
    ///
    /// values: `open`, `finished`. The answer writes the state of each order with the tokens of
    /// [`PriceOrderStatus`], in which the completed state is `finish`.
    pub enum PriceOrderListStatus {
        /// The price-triggered orders whose trigger is running.
        Open = "open",
        /// The price-triggered orders that are finished.
        Finished = "finished",
    }
}

hfat_core::unknown_token_enum! {
    /// The processing mode of an order request, in `action_mode` of an
    /// [`Order`](super::types::Order) and of the requests [`CreateSpotOrder`](super::CreateSpotOrder),
    /// [`CancelSpotOrder`](super::CancelSpotOrder) and
    /// [`CancelAllSpotOrders`](super::CancelAllSpotOrders). Gate writes it in capitals.
    ///
    /// values: `ACK`, `RESULT`, `FULL`.
    pub enum ActionMode {
        /// Asynchronous mode: Gate returns only the key fields of the order.
        Ack = "ACK",
        /// Gate returns the order without the clearing information.
        Result = "RESULT",
        /// Full mode, Gate's default.
        Full = "FULL",
    }
}
