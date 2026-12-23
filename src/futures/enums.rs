//! The value sets of the futures answers and requests. Each enum keeps a value that this release
//! does not name as `Unknown` with the text that Gate sent, so a new value never fails an answer,
//! and a request can send a value that this release does not name.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the parameter and
//! response tables of the futures section.

hfat_core::unknown_token_enum! {
    /// The kind of a contract, in `type` of a [`Contract`](super::types::Contract).
    ///
    /// values: `direct`, `inverse`.
    pub enum ContractType {
        /// A linear contract.
        Direct = "direct",
        /// An inverse contract.
        Inverse = "inverse",
    }
}

hfat_core::unknown_token_enum! {
    /// How Gate derives the mark price of a contract, in `mark_type` of a
    /// [`Contract`](super::types::Contract).
    ///
    /// values: `internal`, `index`.
    pub enum MarkType {
        /// Gate derives the mark price internally.
        Internal = "internal",
        /// Gate derives the mark price from the index price.
        Index = "index",
    }
}

hfat_core::unknown_token_enum! {
    /// The trading status of a contract, in `status` of a [`Contract`](super::types::Contract).
    ///
    /// values: `prelaunch`, `trading`, `delisting`, `delisted`, `circuit_breaker`. Gate has also
    /// sent `settling` (sourced 2026-05-15) and `suspend` (sourced 2026-07-15), which its text does
    /// not list, and they read as `Unknown`.
    pub enum ContractStatus {
        /// The contract is listed and not yet open for trading.
        Prelaunch = "prelaunch",
        /// The contract is open for trading.
        Trading = "trading",
        /// The contract is being delisted.
        Delisting = "delisting",
        /// The contract is delisted.
        Delisted = "delisted",
        /// The circuit breaker of the contract is triggered.
        CircuitBreaker = "circuit_breaker",
    }
}

hfat_core::unknown_token_enum! {
    /// The auto-deleveraging risk state of a contract, in `state` of a
    /// [`ContractAdlRiskState`](super::ContractAdlRiskState).
    ///
    /// values: `normal`, `warning`, `adl_risk`. Gate glosses them only as "ADL risk state". The
    /// state belongs to the contract and not to the account of the caller.
    pub enum AdlRiskState {
        /// The state `normal`.
        Normal = "normal",
        /// The state `warning`.
        Warning = "warning",
        /// The state `adl_risk`.
        AdlRisk = "adl_risk",
    }
}

hfat_core::unknown_token_enum! {
    /// The position mode of the futures account, in `position_mode` of a
    /// [`FuturesAccount`](super::FuturesAccount), of a
    /// [`SetPositionHoldingMode`](super::SetPositionHoldingMode), of a
    /// [`TrailOrder`](super::types::TrailOrder) and of a
    /// [`CreateFuturesTrailOrder`](super::CreateFuturesTrailOrder).
    ///
    /// values: `single`, `dual`, `dual_plus`. Gate's table of the account lists `single` and
    /// `dual`, and its route that sets the mode adds `dual_plus`.
    pub enum PositionMode {
        /// Gate's "Single Direction" mode, one position per contract.
        Single = "single",
        /// Gate's "Dual Direction" mode, a long and a short position per contract.
        Dual = "dual",
        /// Gate's "Split Position" mode. The account field `enable_dual_plus` says whether the
        /// account supports it.
        DualPlus = "dual_plus",
    }
}

hfat_core::unknown_token_enum! {
    /// The mode of one position, in `mode` of a [`Position`](super::types::Position).
    ///
    /// values: `single`, `dual_long`, `dual_short`. It is a different value set from
    /// [`PositionMode`] of the account.
    pub enum PositionSide {
        /// The position of an account in one-way mode.
        Single = "single",
        /// The long position of an account in hedge mode.
        DualLong = "dual_long",
        /// The short position of an account in hedge mode.
        DualShort = "dual_short",
    }
}

hfat_core::unknown_token_enum! {
    /// The margin mode of one position, in `pos_margin_mode` of a
    /// [`Position`](super::types::Position), in `margin_mode` of a
    /// [`SetLeverageForMode`](super::SetLeverageForMode), in `pos_margin_mode` of a
    /// [`GetLeverageForMode`](super::GetLeverageForMode) and in `pos_margin_mode` of a
    /// [`FuturesPriceTriggeredOrder`](super::types::FuturesPriceTriggeredOrder), of a
    /// [`CreateFuturesPriceTriggeredOrder`](super::CreateFuturesPriceTriggeredOrder), of a
    /// [`TrailOrder`](super::types::TrailOrder) and of a
    /// [`CreateFuturesTrailOrder`](super::CreateFuturesTrailOrder).
    ///
    /// values: `cross`, `isolated`. A recorded trail order carried the empty string, which reads
    /// as `Unknown("")` (sourced 2026-10-30). The margin-mode switch writes the same modes in capitals, in
    /// [`CrossMode`].
    pub enum PositionMarginMode {
        /// Cross margin.
        Cross = "cross",
        /// Isolated margin.
        Isolated = "isolated",
    }
}

hfat_core::unknown_token_enum! {
    /// The position of an account in hedge mode that a leverage request names, in `dual_side` of
    /// a [`SetLeverageForMode`](super::SetLeverageForMode) and of a
    /// [`GetLeverageForMode`](super::GetLeverageForMode).
    ///
    /// values: `dual_long`, `dual_short`. A position reports the same tokens in `mode`, in
    /// [`PositionSide`].
    pub enum DualSide {
        /// The long position.
        DualLong = "dual_long",
        /// The short position.
        DualShort = "dual_short",
    }
}

hfat_core::unknown_token_enum! {
    /// The margin mode that the margin-mode switch sets, in `mode` of a
    /// [`SwitchPositionMarginMode`](super::SwitchPositionMarginMode) and of a
    /// [`SwitchPositionMarginModeHedge`](super::SwitchPositionMarginModeHedge).
    ///
    /// values: `ISOLATED`, `CROSS`. Gate writes them in capitals in this body, and a position
    /// reports its margin mode in lowercase, in [`PositionMarginMode`].
    pub enum CrossMode {
        /// Isolated margin.
        Isolated = "ISOLATED",
        /// Cross margin.
        Cross = "CROSS",
    }
}

hfat_core::unknown_token_enum! {
    /// The hedging status of a position under Gate's Delta-neutral strategy, in `hedge_status` of
    /// a [`Position`](super::types::Position).
    ///
    /// values: `partial_hedged`, `full_hedged`.
    pub enum HedgeStatus {
        /// Partially hedged.
        PartialHedged = "partial_hedged",
        /// Fully hedged.
        FullHedged = "full_hedged",
    }
}

hfat_core::unknown_code_enum! {
    /// The margin mode of the account, the number in `margin_mode` of a
    /// [`FuturesAccount`](super::FuturesAccount).
    ///
    /// values: `0` classic, `1` cross-currency, `2` portfolio, `3` single-currency. Gate writes
    /// the number bare, and the enum reads only a JSON integer.
    pub enum AccountMarginMode {
        /// The classic account.
        Classic = 0,
        /// The cross-currency margin mode of the unified account.
        MultiCurrency = 1,
        /// The portfolio margin mode of the unified account.
        Portfolio = 2,
        /// The single-currency margin mode of the unified account.
        SingleCurrency = 3,
    }
}

hfat_core::unknown_token_enum! {
    /// The margin mode of the account as text, in `margin_mode_name` of a
    /// [`FuturesAccount`](super::FuturesAccount). It names the number of [`AccountMarginMode`].
    ///
    /// values: `classic`, `multi_currency`, `portfolio`, `single_currency`, the tokens of the mode
    /// of the unified account.
    pub enum MarginModeName {
        /// The classic account.
        Classic = "classic",
        /// The cross-currency margin mode.
        MultiCurrency = "multi_currency",
        /// The portfolio margin mode.
        Portfolio = "portfolio",
        /// The single-currency margin mode.
        SingleCurrency = "single_currency",
    }
}

hfat_core::unknown_token_enum! {
    /// The state of a futures order, in `status` of a [`FuturesOrder`](super::types::FuturesOrder)
    /// and of a [`FuturesOrderTimerange`](super::FuturesOrderTimerange), the price-triggered
    /// orders that a [`ListFuturesPriceTriggeredOrders`](super::ListFuturesPriceTriggeredOrders)
    /// asks for, and the simplified state in `status` of a
    /// [`TrailOrder`](super::types::TrailOrder).
    ///
    /// values: `open`, `finished`. A price-triggered order reports its own state with the tokens of
    /// [`PriceOrderStatus`].
    pub enum OrderStatus {
        /// The order waits to be filled.
        Open = "open",
        /// The order is filled or cancelled, and `finish_as` says how it finished.
        Finished = "finished",
    }
}

hfat_core::unknown_token_enum! {
    /// The time in force of a futures order, in `tif` of a
    /// [`FuturesOrder`](super::types::FuturesOrder) and of a
    /// [`FuturesOrderTimerange`](super::FuturesOrderTimerange).
    ///
    /// values: `gtc`, `ioc`, `poc`, `fok`. Gate states that a price of `0` with `ioc` is a market
    /// order.
    pub enum TimeInForce {
        /// Good till cancelled.
        Gtc = "gtc",
        /// Immediate or cancelled, taker only.
        Ioc = "ioc",
        /// Pending or cancelled: a post-only order, which Gate always charges the maker fee.
        Poc = "poc",
        /// Fill or kill: the order fills completely or not at all.
        Fok = "fok",
    }
}

hfat_core::unknown_token_enum! {
    /// How a futures order finished, in `finish_as` of a
    /// [`FuturesOrder`](super::types::FuturesOrder) and of a
    /// [`FuturesOrderTimerange`](super::FuturesOrderTimerange). It is a different value set from
    /// the one of a spot order.
    ///
    /// values: `filled`, `cancelled`, `liquidated`, `ioc`, `auto_deleveraged`, `reduce_only`,
    /// `position_closed`, `reduce_out` and `stp`, the values of Gate's order model, and `fok`,
    /// `poc` and `price_rate_proteced`, which Gate's answers carry and its order model does not
    /// list. `price_rate_proteced` is Gate's spelling.
    pub enum FinishAs {
        /// The order is fully filled.
        Filled = "filled",
        /// The user cancelled the order.
        Cancelled = "cancelled",
        /// Gate cancelled the order because of a liquidation.
        Liquidated = "liquidated",
        /// Gate's "time in force is `IOC`, finish immediately".
        Ioc = "ioc",
        /// Gate's "finished by ADL", the auto-deleveraging.
        AutoDeleveraged = "auto_deleveraged",
        /// Gate's "cancelled because of increasing position while `reduce-only` set".
        ReduceOnly = "reduce_only",
        /// Gate cancelled the order because the position was closed.
        PositionClosed = "position_closed",
        /// Gate's "only reduce positions by excluding hard-to-fill orders".
        ReduceOut = "reduce_out",
        /// Gate cancelled the order to prevent a self-trade.
        Stp = "stp",
        /// A fill-or-kill order that did not fill completely and that Gate cancelled.
        Fok = "fok",
        /// A post-only order, time in force `poc`, that Gate cancelled.
        Poc = "poc",
        /// Gate cancelled the order by the price-rate protection of the contract. The token keeps
        /// Gate's spelling.
        PriceRateProteced = "price_rate_proteced",
    }
}

hfat_core::unknown_token_enum! {
    /// The self-trade prevention action of a futures order, in `stp_act` of a
    /// [`FuturesOrder`](super::types::FuturesOrder) and of a
    /// [`FuturesOrderTimerange`](super::FuturesOrderTimerange).
    ///
    /// values: `cn`, `co`, `cb`, `-`. Gate states that an order placed without `stp_act` carries
    /// `-`.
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
    /// The position of an account in hedge mode that an order closes, in `auto_size` of a
    /// [`FuturesOrder`](super::types::FuturesOrder) and of a
    /// [`FuturesInitialOrder`](super::types::FuturesInitialOrder).
    ///
    /// values: `close_long`, `close_short`. Gate states that the order then has `size` `0`.
    pub enum AutoSize {
        /// The order closes the long position.
        CloseLong = "close_long",
        /// The order closes the short position.
        CloseShort = "close_short",
    }
}

hfat_core::unknown_token_enum! {
    /// The processing mode of the request that placed a futures order, in `action_mode` of a
    /// [`FuturesOrder`](super::types::FuturesOrder). Gate writes it in capitals.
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

hfat_core::unknown_token_enum! {
    /// The side of the orders that a cancellation of all orders cancels, in `side` of a
    /// [`CancelAllFuturesOrders`](super::CancelAllFuturesOrders).
    ///
    /// values: `bid`, `ask`, the two values that Gate's text of the parameter names. They are
    /// not the `buy` and `sell` of a spot order.
    pub enum CancelSide {
        /// Gate's "set to bid to cancel all buy orders".
        Bid = "bid",
        /// Gate's "set to ask to cancel all sell orders".
        Ask = "ask",
    }
}

hfat_core::unknown_token_enum! {
    /// The role of the account in a fill, in `role` of a [`MyFuturesTrade`](super::MyFuturesTrade)
    /// and of a [`MyFuturesTradeTimeRange`](super::MyFuturesTradeTimeRange).
    ///
    /// values: `taker`, `maker`.
    pub enum TradeRole {
        /// The account took liquidity.
        Taker = "taker",
        /// The account made liquidity.
        Maker = "maker",
    }
}

hfat_core::unknown_token_enum! {
    /// The asset class of a contract, in `contract_type` of a
    /// [`Contract`](super::types::Contract).
    ///
    /// values: `stocks`, `metals`, `indices`, `forex`, `commodities` and the empty string, the
    /// values that Gate's answers carried (sourced 2026-10-28).
    pub enum ContractCategory {
        /// The empty string, which Gate sends on a contract outside these classes, for example
        /// `BTC_USDT`.
        Empty = "",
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
    /// The side of a closed position, in `side` of a [`PositionClose`](super::PositionClose).
    ///
    /// values: `long`, `short`.
    pub enum PositionCloseSide {
        /// A long position.
        Long = "long",
        /// A short position.
        Short = "short",
    }
}

hfat_core::unknown_token_enum! {
    /// The kind of a change of the futures account balance, in `type` of a
    /// [`FuturesAccountBook`](super::FuturesAccountBook).
    ///
    /// values: `dnw`, `pnl`, `fee`, `refr`, `fund`, `point_dnw`, `point_fee`, `point_refr`,
    /// `bonus_offset` and `dividend`, the values of Gate's model of the record.
    pub enum AccountBookType {
        /// Gate's "Deposit and withdrawal".
        Dnw = "dnw",
        /// Gate's "Profit and loss from position reduction".
        Pnl = "pnl",
        /// Gate's "Trading fees".
        Fee = "fee",
        /// Gate's "Referrer rebates".
        Refr = "refr",
        /// Gate's "Funding fees".
        Fund = "fund",
        /// Gate's "Point card deposit and withdrawal".
        PointDnw = "point_dnw",
        /// Gate's "Point card trading fees".
        PointFee = "point_fee",
        /// Gate's "Point card referrer rebates".
        PointRefr = "point_refr",
        /// Gate's "Trial fund deduction".
        BonusOffset = "bonus_offset",
        /// Gate's "Dividend payout".
        Dividend = "dividend",
    }
}

hfat_core::unknown_code_enum! {
    /// The strategy of a price trigger, the number in `strategy_type` of a
    /// [`FuturesPriceTrigger`](super::types::FuturesPriceTrigger) and of a
    /// [`CreateFuturesPriceTrigger`](super::CreateFuturesPriceTrigger).
    ///
    /// values: `0` price, `1` price spread. Gate's text adds "Currently only supports 0".
    pub enum PriceTriggerStrategyType {
        /// `0`: Gate's "triggered when price meets conditions".
        Price = 0,
        /// `1`: Gate's "the difference between the latest price specified in `price_type` and the
        /// second-last price".
        PriceSpread = 1,
    }
}

hfat_core::unknown_code_enum! {
    /// The reference price of a price trigger, the number in `price_type` of a
    /// [`FuturesPriceTrigger`](super::types::FuturesPriceTrigger) and of a
    /// [`CreateFuturesPriceTrigger`](super::CreateFuturesPriceTrigger).
    ///
    /// values: `0` latest trade price, `1` mark price, `2` index price.
    pub enum PriceTriggerPriceType {
        /// `0`: the latest trade price.
        LatestTrade = 0,
        /// `1`: the mark price.
        Mark = 1,
        /// `2`: the index price.
        Index = 2,
    }
}

hfat_core::unknown_code_enum! {
    /// The condition of a futures price trigger, the number in `rule` of a
    /// [`FuturesPriceTrigger`](super::types::FuturesPriceTrigger) and of a
    /// [`CreateFuturesPriceTrigger`](super::CreateFuturesPriceTrigger). The price is the one that
    /// `strategy_type` and `price_type` name.
    ///
    /// values: `1` greater than or equal, `2` less than or equal.
    pub enum PriceTriggerRule {
        /// `1`: the trigger fires when the price is greater than or equal to the trigger price.
        /// Gate states that the trigger price must then be above the last price.
        GreaterThanOrEqual = 1,
        /// `2`: the trigger fires when the price is less than or equal to the trigger price. Gate
        /// states that the trigger price must then be below the last price.
        LessThanOrEqual = 2,
    }
}

hfat_core::unknown_token_enum! {
    /// The time in force of the order that a futures price trigger places, in `tif` of a
    /// [`FuturesInitialOrder`](super::types::FuturesInitialOrder) and of a
    /// [`CreateFuturesInitialOrder`](super::CreateFuturesInitialOrder).
    ///
    /// values: `gtc`, `ioc`. Gate offers fewer values here than in [`TimeInForce`], and its text
    /// states that a market order supports only `ioc`.
    pub enum PriceOrderTimeInForce {
        /// Good till cancelled, Gate's default.
        Gtc = "gtc",
        /// Immediate or cancelled.
        Ioc = "ioc",
    }
}

hfat_core::unknown_token_enum! {
    /// The state of a futures price-triggered order, in `status` of a
    /// [`FuturesPriceTriggeredOrder`](super::types::FuturesPriceTriggeredOrder).
    ///
    /// values: `open`, `finished`, `inactive`, `invalid`. The list request asks with the tokens of
    /// [`OrderStatus`].
    pub enum PriceOrderStatus {
        /// The trigger is running.
        Open = "open",
        /// The price-triggered order is finished, and `finish_as` says how.
        Finished = "finished",
        /// Gate's "Inactive, only applies to order take-profit/stop-loss".
        Inactive = "inactive",
        /// Gate's "Invalid, only applies to order take-profit/stop-loss".
        Invalid = "invalid",
    }
}

hfat_core::unknown_token_enum! {
    /// How a futures price-triggered order finished, in `finish_as` of a
    /// [`FuturesPriceTriggeredOrder`](super::types::FuturesPriceTriggeredOrder). It is not the
    /// value set of a futures order, [`FinishAs`].
    ///
    /// values: `cancelled`, `succeeded`, `failed`, `expired`.
    pub enum PriceOrderFinishAs {
        /// The price-triggered order was cancelled.
        Cancelled = "cancelled",
        /// Gate's "Succeeded".
        Succeeded = "succeeded",
        /// Gate's "Failed".
        Failed = "failed",
        /// Gate's "Expired". The trigger waits at most its `expiration`.
        Expired = "expired",
    }
}

hfat_core::unknown_token_enum! {
    /// The kind of take-profit or stop-loss of a futures price-triggered order, in `order_type` of
    /// a [`FuturesPriceTriggeredOrder`](super::types::FuturesPriceTriggeredOrder).
    ///
    /// values: `close-long-order`, `close-short-order`, `close-long-position`,
    /// `close-short-position`, `plan-close-long-position`, `plan-close-short-position`. Gate states
    /// that the two order kinds are read-only, so a request takes the other four, in
    /// [`CreatePriceOrderType`].
    pub enum PriceOrderType {
        /// Gate's "Order take-profit/stop-loss, close long position".
        CloseLongOrder = "close-long-order",
        /// Gate's "Order take-profit/stop-loss, close short position".
        CloseShortOrder = "close-short-order",
        /// Gate's "Position take-profit/stop-loss, used to close all long positions".
        CloseLongPosition = "close-long-position",
        /// Gate's "Position take-profit/stop-loss, used to close all short positions".
        CloseShortPosition = "close-short-position",
        /// Gate's "Position plan take-profit/stop-loss, used to close all or partial long
        /// positions".
        PlanCloseLongPosition = "plan-close-long-position",
        /// Gate's "Position plan take-profit/stop-loss, used to close all or partial short
        /// positions".
        PlanCloseShortPosition = "plan-close-short-position",
    }
}

hfat_core::unknown_token_enum! {
    /// The kind of take-profit or stop-loss that a
    /// [`CreateFuturesPriceTriggeredOrder`](super::CreateFuturesPriceTriggeredOrder) sends in
    /// `order_type`.
    ///
    /// values: `close-long-position`, `close-short-position`, `plan-close-long-position`,
    /// `plan-close-short-position`. Gate states that `close-long-order` and `close-short-order`
    /// are read-only and cannot be passed in a request, so they are only in [`PriceOrderType`].
    pub enum CreatePriceOrderType {
        /// Gate's "Position take-profit/stop-loss, used to close all long positions".
        CloseLongPosition = "close-long-position",
        /// Gate's "Position take-profit/stop-loss, used to close all short positions".
        CloseShortPosition = "close-short-position",
        /// Gate's "Position plan take-profit/stop-loss, used to close all or partial long
        /// positions". Gate states that a partial close of the long position has a negative
        /// `size`.
        PlanCloseLongPosition = "plan-close-long-position",
        /// Gate's "Position plan take-profit/stop-loss, used to close all or partial short
        /// positions". Gate states that a partial close of the short position has a positive
        /// `size`.
        PlanCloseShortPosition = "plan-close-short-position",
    }
}

hfat_core::unknown_code_enum! {
    /// The reference price of a trail order, the number in `price_type` of a
    /// [`TrailOrder`](super::types::TrailOrder) and of a
    /// [`TrailChangeLog`](super::TrailChangeLog).
    ///
    /// values: `0` unknown, `1` latest price, `2` index price, `3` mark price. The numbers differ
    /// from those of [`PriceTriggerPriceType`], where `1` is the mark price. A request takes the
    /// three prices without `0`, in [`CreateTrailOrderPriceType`].
    pub enum TrailOrderPriceType {
        /// `0`: Gate's "unknown". The name is not `Unknown`, because that variant keeps a number
        /// that this enum does not name.
        UnknownPriceType = 0,
        /// `1`: the latest trade price.
        Latest = 1,
        /// `2`: the index price.
        Index = 2,
        /// `3`: the mark price.
        Mark = 3,
    }
}

hfat_core::unknown_code_enum! {
    /// The reference price that a [`CreateFuturesTrailOrder`](super::CreateFuturesTrailOrder) and
    /// an [`UpdateFuturesTrailOrder`](super::UpdateFuturesTrailOrder) send in `price_type`.
    ///
    /// values: `1` latest price, `2` index price, `3` mark price. The answer adds `0` unknown, in
    /// [`TrailOrderPriceType`]. The update adds `0` for no change, which leaving the value out
    /// also means.
    pub enum CreateTrailOrderPriceType {
        /// `1`: the latest trade price.
        Latest = 1,
        /// `2`: the index price.
        Index = 2,
        /// `3`: the mark price.
        Mark = 3,
    }
}

hfat_core::unknown_token_enum! {
    /// The state of a trail order as a code, in `status_code` of a
    /// [`TrailOrder`](super::types::TrailOrder). `status` carries the simplified state, open or
    /// finished, in [`OrderStatus`].
    ///
    /// values: `pending`, `success`, `cancelled`. Gate publishes no list for the field. Its
    /// examples print `pending` and `success`, and a recorded answer carried `cancelled` on a
    /// stopped order (sourced 2026-10-30).
    pub enum TrailOrderStatusCode {
        /// Gate's examples print it beside the state `open`.
        Pending = "pending",
        /// Gate's examples print it beside the state `finished`.
        Success = "success",
        /// A recorded answer carried it beside the state `finished` on an order that
        /// [`Futures::stop_futures_trail_order`](super::Futures::stop_futures_trail_order)
        /// stopped. Gate's text does not list it (sourced 2026-10-30).
        Cancelled = "cancelled",
    }
}

hfat_core::unknown_code_enum! {
    /// The position side that a [`ListFuturesTrailOrders`](super::ListFuturesTrailOrders) asks
    /// for, the number in `related_position` and in `side`, and the one that a
    /// [`StopAllFuturesTrailOrders`](super::StopAllFuturesTrailOrders) stops, in
    /// `related_position`.
    ///
    /// values: `1` long position, `2` short position.
    pub enum TrailOrderPosition {
        /// `1`: the long position.
        Long = 1,
        /// `2`: the short position.
        Short = 2,
    }
}

hfat_core::unknown_code_enum! {
    /// The sort field that a [`ListFuturesTrailOrders`](super::ListFuturesTrailOrders) sends in
    /// `sort_by`.
    ///
    /// values: `1` creation time, `2` end time. Gate's default is `1`.
    pub enum TrailOrderSortBy {
        /// `1`: sort by the creation time.
        CreationTime = 1,
        /// `2`: sort by the end time.
        EndTime = 2,
    }
}

hfat_core::unknown_code_enum! {
    /// The reduce-only filter that a [`ListFuturesTrailOrders`](super::ListFuturesTrailOrders)
    /// sends in `reduce_only`. The create body sends `reduce_only` as a boolean.
    ///
    /// values: `1` yes, `2` no.
    pub enum TrailOrderReduceOnlyFilter {
        /// `1`: only the orders that are reduce only.
        Yes = 1,
        /// `2`: only the orders that are not reduce only.
        No = 2,
    }
}
