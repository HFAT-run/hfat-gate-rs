//! The value sets of the subscription parameters that take the same values in both markets.

use hfat_core::unknown_token_enum;

unknown_token_enum! {
    /// How often Gate pushes the changes of an order book, on the channels `spot.order_book_update`
    /// and `futures.order_book_update`.
    ///
    /// verify: the parameter `interval` of the channel `spot.order_book_update` on
    /// <https://www.gate.com/docs/developers/apiv4/ws/en/>, and the parameter `frequency` of
    /// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-update-subscription>.
    pub enum OrderBookUpdateFrequency {
        /// Every 20 ms.
        Milliseconds20 = "20ms",
        /// Every 100 ms.
        Milliseconds100 = "100ms",
    }
}

unknown_token_enum! {
    /// The length of a candlestick, on the channels `spot.candlesticks` and `futures.candlesticks`.
    ///
    /// verify: the parameter `interval` of the channel `spot.candlesticks` on
    /// <https://www.gate.com/docs/developers/apiv4/ws/en/>, and the parameter `interval` of
    /// <https://www.gate.com/docs/developers/futures/ws/en/#candlesticks-subscription>.
    pub enum CandlestickInterval {
        /// 10 seconds.
        Seconds10 = "10s",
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
        /// 7 days.
        Days7 = "7d",
    }
}

unknown_token_enum! {
    /// The number of levels per side, on the channels `spot.obu`, `futures.obu` and `futures.rpi_obu`.
    ///
    /// verify: the levels of the channel `spot.obu` on
    /// <https://www.gate.com/docs/developers/apiv4/ws/en/>, and the "level enum values" of
    /// <https://www.gate.com/docs/developers/futures/ws/en/#order-book-v2-subscription>.
    pub enum ObuLevel {
        /// 50 levels. Gate documents an update every 20 ms.
        Level50 = "50",
        /// 400 levels. Gate documents an update every 100 ms.
        Level400 = "400",
    }
}
