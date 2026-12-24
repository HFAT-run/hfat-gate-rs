//! The futures market of Gate, at the futures host group, `https://api.gateio.ws` by default.
//!
//! [`GateClient::futures`] returns the view [`Futures`] for one settlement currency. Gate puts the
//! settlement currency in the path of every futures route, so the view holds a [`Settle`] and fills
//! it into each path. Each endpoint of the futures section of Gate's documentation is a method of
//! the view. Gate documents the section as one list of operations without subsections, so the
//! endpoint files sit directly in this module. A response object that several endpoints return is
//! in [`types`], and the value sets of the fields are in [`enums`]. The account, position, order
//! and fill reads, the fee, position-close and account-book reads, the order writes, the
//! price-triggered orders, the trail orders and the writes of the leverage, the position mode and
//! the margin mode are signed and need credentials. The trail order routes answer with an
//! envelope whose `code` states the outcome, and they go through `Futures::call_enveloped`.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures section.

use hfat_core::bytes::Bytes;
use hfat_core::{ClockSync, Endpoint, SyncedClock, Transport};
use serde::de::DeserializeOwned;

use crate::query::Query;
use crate::{Error, GateClient, Response};

mod cancel_all_futures_orders;
mod cancel_all_futures_price_triggered_orders;
mod cancel_futures_order;
mod cancel_futures_price_triggered_order;
mod create_futures_order;
mod create_futures_price_triggered_order;
mod create_futures_trail_order;
pub mod enums;
mod get_depth_snapshot;
mod get_funding_rate_history;
mod get_futures_account;
mod get_futures_adl_risk_states;
mod get_futures_contract;
mod get_futures_fees;
mod get_futures_klines;
mod get_futures_my_trades;
mod get_futures_order;
mod get_futures_position;
mod get_futures_price_triggered_order;
mod get_futures_tickers;
mod get_futures_trail_order_change_log;
mod get_futures_trail_order_detail;
mod get_leverage_for_mode;
mod get_my_trades_with_time_range;
mod get_orders_with_time_range;
mod get_position_close;
mod list_futures_account_book;
mod list_futures_contracts;
mod list_futures_orders;
mod list_futures_positions;
mod list_futures_price_triggered_orders;
mod list_futures_trades;
mod list_futures_trail_orders;
mod set_leverage_for_mode;
mod set_position_holding_mode;
mod stop_all_futures_trail_orders;
mod stop_futures_trail_order;
mod switch_position_margin_mode;
mod switch_position_margin_mode_hedge;
pub mod types;
mod update_futures_trail_order;
#[cfg(feature = "ws")]
pub mod ws;

pub use cancel_all_futures_orders::CancelAllFuturesOrders;
pub use cancel_all_futures_price_triggered_orders::CancelAllFuturesPriceTriggeredOrders;
pub use cancel_futures_order::CancelFuturesOrder;
pub use cancel_futures_price_triggered_order::CancelFuturesPriceTriggeredOrder;
pub use create_futures_order::{CreateFuturesOrder, OrderSide};
pub use create_futures_price_triggered_order::{
    CreateFuturesInitialOrder, CreateFuturesPriceTrigger, CreateFuturesPriceTriggeredOrder,
};
pub use create_futures_trail_order::{
    CreateFuturesTrailOrder, CreateTrailOrderResponse, CreateTrailOrderResult,
};
pub use get_depth_snapshot::{FuturesOrderBook, GetDepthSnapshot, PriceLevel};
pub use get_funding_rate_history::{FundingRateRecord, GetFundingRateHistory};
pub use get_futures_account::{FuturesAccount, FuturesAccountHistory};
pub use get_futures_adl_risk_states::{AdlRiskStates, ContractAdlRiskState};
pub use get_futures_contract::GetFuturesContract;
pub use get_futures_fees::{FuturesFee, GetFuturesFees};
pub use get_futures_klines::{FuturesCandlestick, GetFuturesKlines};
pub use get_futures_my_trades::{GetFuturesMyTrades, MyFuturesTrade};
pub use get_futures_order::GetFuturesOrder;
pub use get_futures_position::{ContractPosition, GetFuturesPosition};
pub use get_futures_price_triggered_order::GetFuturesPriceTriggeredOrder;
pub use get_futures_tickers::{FuturesTicker, GetFuturesTickers};
pub use get_futures_trail_order_change_log::{
    GetFuturesTrailOrderChangeLog, TrailChangeLog, TrailOrderChangeLogAnswer,
    TrailOrderChangeLogResponse,
};
pub use get_futures_trail_order_detail::GetFuturesTrailOrderDetail;
pub use get_leverage_for_mode::{FuturesLeverage, GetLeverageForMode};
pub use get_my_trades_with_time_range::{GetMyTradesWithTimeRange, MyFuturesTradeTimeRange};
pub use get_orders_with_time_range::{FuturesOrderTimerange, GetOrdersWithTimeRange};
pub use get_position_close::{GetPositionClose, PositionClose};
pub use list_futures_account_book::{FuturesAccountBook, ListFuturesAccountBook};
pub use list_futures_contracts::ListFuturesContracts;
pub use list_futures_orders::ListFuturesOrders;
pub use list_futures_positions::ListFuturesPositions;
pub use list_futures_price_triggered_orders::ListFuturesPriceTriggeredOrders;
pub use list_futures_trades::{FuturesTrade, ListFuturesTrades};
pub use list_futures_trail_orders::ListFuturesTrailOrders;
pub use set_leverage_for_mode::SetLeverageForMode;
pub use set_position_holding_mode::SetPositionHoldingMode;
pub use stop_all_futures_trail_orders::StopAllFuturesTrailOrders;
pub use stop_futures_trail_order::StopFuturesTrailOrder;
pub use switch_position_margin_mode::SwitchPositionMarginMode;
pub use switch_position_margin_mode_hedge::SwitchPositionMarginModeHedge;
pub use update_futures_trail_order::UpdateFuturesTrailOrder;

/// The settlement currency of a futures contract, the `{settle}` of the futures paths.
///
/// values: `usdt` and `btc`, the two settlement currencies of the futures section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Settle {
    /// `usdt`: contracts settled in USDT.
    Usdt,
    /// `btc`: contracts settled in BTC.
    Btc,
}

impl Settle {
    /// The text of the settlement currency in a path, such as `usdt`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Usdt => "usdt",
            Self::Btc => "btc",
        }
    }
}

/// Identifies one endpoint of the futures market. It is the payload of
/// [`crate::EndpointId::Futures`], and that type's documentation says how a [`Transport`] matches
/// it.
///
/// One variant serves both settlement currencies, because Gate documents the same route for each.
/// The enum is deliberately not `#[non_exhaustive]`. A release that adds an endpoint adds a
/// variant, which is a minor release while the crate is `0.x`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndpointId {
    /// `GET /api/v4/futures/{settle}/contracts`, read by [`Futures::list_futures_contracts`].
    ListFuturesContracts,
    /// `GET /api/v4/futures/{settle}/contracts/{contract}`, read by
    /// [`Futures::get_futures_contract`].
    GetFuturesContract,
    /// `GET /api/v4/futures/{settle}/order_book`, read by [`Futures::get_depth_snapshot`].
    GetDepthSnapshot,
    /// `GET /api/v4/futures/{settle}/trades`, read by [`Futures::list_futures_trades`].
    ListFuturesTrades,
    /// `GET /api/v4/futures/{settle}/tickers`, read by [`Futures::get_futures_tickers`].
    GetFuturesTickers,
    /// `GET /api/v4/futures/{settle}/candlesticks`, read by [`Futures::get_futures_klines`].
    GetFuturesKlines,
    /// `GET /api/v4/futures/{settle}/funding_rate`, read by
    /// [`Futures::get_funding_rate_history`].
    GetFundingRateHistory,
    /// `GET /api/v4/futures/{settle}/adl_risk_states`, read by
    /// [`Futures::get_futures_adl_risk_states`].
    GetFuturesAdlRiskStates,
    /// `GET /api/v4/futures/{settle}/accounts`, read by [`Futures::get_futures_account`].
    GetFuturesAccount,
    /// `GET /api/v4/futures/{settle}/positions`, read by [`Futures::list_futures_positions`].
    ListFuturesPositions,
    /// `GET /api/v4/futures/{settle}/positions/{contract}`, read by
    /// [`Futures::get_futures_position`].
    GetFuturesPosition,
    /// `GET /api/v4/futures/{settle}/orders/{order_id}`, read by [`Futures::get_futures_order`].
    GetFuturesOrder,
    /// `GET /api/v4/futures/{settle}/orders`, read by [`Futures::list_futures_orders`].
    ListFuturesOrders,
    /// `GET /api/v4/futures/{settle}/orders_timerange`, read by
    /// [`Futures::get_orders_with_time_range`].
    GetOrdersWithTimeRange,
    /// `GET /api/v4/futures/{settle}/my_trades`, read by [`Futures::get_futures_my_trades`].
    GetFuturesMyTrades,
    /// `GET /api/v4/futures/{settle}/my_trades_timerange`, read by
    /// [`Futures::get_my_trades_with_time_range`].
    GetMyTradesWithTimeRange,
    /// `POST /api/v4/futures/{settle}/orders`, sent by [`Futures::create_futures_order`].
    CreateFuturesOrder,
    /// `DELETE /api/v4/futures/{settle}/orders/{order_id}`, sent by
    /// [`Futures::cancel_futures_order`].
    CancelFuturesOrder,
    /// `DELETE /api/v4/futures/{settle}/orders`, sent by [`Futures::cancel_all_futures_orders`].
    CancelAllFuturesOrders,
    /// `POST /api/v4/futures/{settle}/positions/{contract}/set_leverage`, sent by
    /// [`Futures::set_leverage_for_mode`].
    SetLeverageForMode,
    /// `GET /api/v4/futures/{settle}/get_leverage/{contract}`, read by
    /// [`Futures::get_leverage_for_mode`].
    GetLeverageForMode,
    /// `POST /api/v4/futures/{settle}/set_position_mode`, sent by
    /// [`Futures::set_position_holding_mode`].
    SetPositionHoldingMode,
    /// `POST /api/v4/futures/{settle}/positions/cross_mode`, sent by
    /// [`Futures::switch_position_margin_mode`].
    SwitchPositionMarginMode,
    /// `POST /api/v4/futures/{settle}/dual_comp/positions/cross_mode`, sent by
    /// [`Futures::switch_position_margin_mode_hedge`].
    SwitchPositionMarginModeHedge,
    /// `GET /api/v4/futures/{settle}/fee`, read by [`Futures::get_futures_fees`].
    GetFuturesFees,
    /// `GET /api/v4/futures/{settle}/position_close`, read by [`Futures::get_position_close`].
    GetPositionClose,
    /// `GET /api/v4/futures/{settle}/account_book`, read by
    /// [`Futures::list_futures_account_book`].
    ListFuturesAccountBook,
    /// `POST /api/v4/futures/{settle}/price_orders`, sent by
    /// [`Futures::create_futures_price_triggered_order`].
    CreateFuturesPriceTriggeredOrder,
    /// `GET /api/v4/futures/{settle}/price_orders`, read by
    /// [`Futures::list_futures_price_triggered_orders`].
    ListFuturesPriceTriggeredOrders,
    /// `DELETE /api/v4/futures/{settle}/price_orders`, sent by
    /// [`Futures::cancel_all_futures_price_triggered_orders`].
    CancelAllFuturesPriceTriggeredOrders,
    /// `GET /api/v4/futures/{settle}/price_orders/{order_id}`, read by
    /// [`Futures::get_futures_price_triggered_order`].
    GetFuturesPriceTriggeredOrder,
    /// `DELETE /api/v4/futures/{settle}/price_orders/{order_id}`, sent by
    /// [`Futures::cancel_futures_price_triggered_order`].
    CancelFuturesPriceTriggeredOrder,
    /// `POST /api/v4/futures/{settle}/autoorder/v1/trail/create`, sent by
    /// [`Futures::create_futures_trail_order`].
    CreateFuturesTrailOrder,
    /// `POST /api/v4/futures/{settle}/autoorder/v1/trail/stop`, sent by
    /// [`Futures::stop_futures_trail_order`].
    StopFuturesTrailOrder,
    /// `GET /api/v4/futures/{settle}/autoorder/v1/trail/list`, read by
    /// [`Futures::list_futures_trail_orders`].
    ListFuturesTrailOrders,
    /// `GET /api/v4/futures/{settle}/autoorder/v1/trail/detail`, read by
    /// [`Futures::get_futures_trail_order_detail`].
    GetFuturesTrailOrderDetail,
    /// `POST /api/v4/futures/{settle}/autoorder/v1/trail/stop_all`, sent by
    /// [`Futures::stop_all_futures_trail_orders`].
    StopAllFuturesTrailOrders,
    /// `POST /api/v4/futures/{settle}/autoorder/v1/trail/update`, sent by
    /// [`Futures::update_futures_trail_order`].
    UpdateFuturesTrailOrder,
    /// `GET /api/v4/futures/{settle}/autoorder/v1/trail/change_log`, read by
    /// [`Futures::get_futures_trail_order_change_log`].
    GetFuturesTrailOrderChangeLog,
}

/// The endpoints of the futures market for one settlement currency. Get it from
/// [`GateClient::futures`].
///
/// The view borrows the client, so a call is `client.futures(Settle::Usdt).sync_clock(&clock).await`.
pub struct Futures<'client, T: Transport<crate::EndpointId>> {
    client: &'client GateClient<T>,
    settle: Settle,
}

impl<T: Transport<crate::EndpointId>> std::fmt::Debug for Futures<'_, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Futures")
            .field("settle", &self.settle)
            .finish_non_exhaustive()
    }
}

impl<T: Transport<crate::EndpointId>> GateClient<T> {
    /// The futures market of this client, for contracts settled in `settle`.
    #[must_use]
    pub fn futures(&self, settle: Settle) -> Futures<'_, T> {
        Futures {
            client: self,
            settle,
        }
    }
}

impl<T: Transport<crate::EndpointId>> Futures<'_, T> {
    /// The settlement currency that this view sends in its paths.
    #[must_use]
    pub fn settle(&self) -> Settle {
        self.settle
    }

    /// Reads the server time and applies the offset to the local clock to `clock`.
    ///
    /// Gate has no server-time route for futures, so this call reads the spot route and sends it
    /// to the spot base URL, not to the futures base URL. A signed futures request is checked
    /// against the clock of its own host, and the spot host is the one that Gate documents for the
    /// time. The call needs no credentials.
    ///
    /// Pass the [`SyncedClock`] that the client was built with, and call this again from time to
    /// time, because a local clock drifts. A clock that has drifted draws the label
    /// [`Label::RequestExpired`](crate::Label::RequestExpired).
    ///
    /// - request: `GET /api/v4/spot/time`, no parameters, sent to the spot base URL.
    /// - security: none.
    ///
    /// # Errors
    ///
    /// - [`Error`]: the call for the server time failed, and the offset stays as it was.
    /// - [`Error::Decode`](hfat_core::Error::Decode): the server time is outside the range of
    ///   times that this platform represents.
    pub async fn sync_clock(&self, clock: &SyncedClock) -> Result<ClockSync, Error> {
        self.client.sync_clock_from_spot_time(clock).await
    }

    /// The path template of `endpoint` with `{settle}` filled in. A template with another
    /// parameter keeps it for the endpoint to fill.
    fn settle_path(&self, endpoint: &Endpoint<crate::EndpointId>) -> String {
        endpoint
            .path_template
            .replace("{settle}", self.settle.as_str())
    }

    /// Sends a request without a body to the futures base URL. `path` is the path of the request
    /// with every parameter filled in.
    async fn call<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<crate::EndpointId>,
        path: &str,
        query: Query,
    ) -> Result<Response<R>, Error> {
        self.call_with_body(endpoint, path, query, Bytes::new())
            .await
    }

    /// Sends a request with the JSON `body` to the futures base URL. The client signs the same
    /// bytes that it sends.
    async fn call_with_body<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<crate::EndpointId>,
        path: &str,
        query: Query,
        body: Bytes,
    ) -> Result<Response<R>, Error> {
        self.client
            .call(endpoint, self.client.futures_base_url(), path, query, body)
            .await
    }

    /// Sends a request to a route of the futures base URL that answers with Gate's envelope of
    /// `code`, `message`, `data` and `timestamp`, the trail order routes. `body` is empty for a
    /// request without a body. The outcomes are those of [`GateClient::call_enveloped`].
    async fn call_enveloped<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<crate::EndpointId>,
        path: &str,
        query: Query,
        body: Bytes,
    ) -> Result<Response<R>, Error> {
        self.client
            .call_enveloped(endpoint, self.client.futures_base_url(), path, query, body)
            .await
    }
}

#[cfg(test)]
mod tests;
