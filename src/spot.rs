//! The spot market of Gate, at the spot host group, `https://api.gateio.ws` by default.
//!
//! [`GateClient::spot`] returns the view [`Spot`], and each endpoint of the spot section of Gate's
//! documentation is a method of the view. Gate documents the spot section as one list of
//! operations without subsections, so the endpoint files sit directly in this module. A response
//! object that several endpoints return is in [`types`], and the value sets of the fields are in
//! [`enums`].
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section.

use hfat_core::bytes::Bytes;
use hfat_core::{ClockSync, Endpoint, SyncedClock, Transport};
use serde::de::DeserializeOwned;

use crate::query::Query;
use crate::{Error, GateClient, Response};

mod cancel_all_spot_orders;
mod cancel_all_spot_price_triggered_orders;
mod cancel_spot_order;
mod cancel_spot_price_triggered_order;
mod create_spot_order;
mod create_spot_price_triggered_order;
pub mod enums;
mod get_currency;
mod get_currency_pair;
mod get_order_book;
mod get_spot_candlesticks;
mod get_spot_order;
mod get_spot_price_triggered_order;
mod get_spot_tickers;
mod list_currencies;
mod list_currency_pairs;
mod list_spot_accounts;
mod list_spot_my_trades;
mod list_spot_open_orders;
mod list_spot_orders;
mod list_spot_price_triggered_orders;
mod list_spot_trades;
pub mod types;
#[cfg(feature = "ws")]
pub mod ws;

pub use cancel_all_spot_orders::{CancelAllSpotOrders, OrderCancellation};
pub use cancel_all_spot_price_triggered_orders::CancelAllSpotPriceTriggeredOrders;
pub use cancel_spot_order::CancelSpotOrder;
pub use cancel_spot_price_triggered_order::CancelSpotPriceTriggeredOrder;
pub use create_spot_order::CreateSpotOrder;
pub use create_spot_price_triggered_order::{
    CreateSpotPricePutOrder, CreateSpotPriceTrigger, CreateSpotPriceTriggeredOrder,
    PriceTriggeredOrderId,
};
pub use get_currency::GetCurrency;
pub use get_currency_pair::GetCurrencyPair;
pub use get_order_book::{GetOrderBook, OrderBook, PriceLevel};
pub use get_spot_candlesticks::{Candlestick, GetSpotCandlesticks};
pub use get_spot_order::GetSpotOrder;
pub use get_spot_price_triggered_order::GetSpotPriceTriggeredOrder;
pub use get_spot_tickers::{GetSpotTickers, Ticker};
pub use list_spot_accounts::{ListSpotAccounts, SpotAccount};
pub use list_spot_my_trades::ListSpotMyTrades;
pub use list_spot_open_orders::{ListSpotOpenOrders, OpenOrders};
pub use list_spot_orders::ListSpotOrders;
pub use list_spot_price_triggered_orders::ListSpotPriceTriggeredOrders;
pub use list_spot_trades::ListSpotTrades;

/// Identifies one endpoint of the spot market. It is the payload of [`crate::EndpointId::Spot`],
/// and that type's documentation says how a [`Transport`] matches it.
///
/// The enum is deliberately not `#[non_exhaustive]`. A release that adds an endpoint adds a
/// variant, which is a minor release while the crate is `0.x`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndpointId {
    /// `GET /api/v4/spot/currency_pairs`, read by [`Spot::list_currency_pairs`].
    ListCurrencyPairs,
    /// `GET /api/v4/spot/currency_pairs/{currency_pair}`, read by [`Spot::get_currency_pair`].
    GetCurrencyPair,
    /// `GET /api/v4/spot/order_book`, read by [`Spot::get_order_book`].
    GetOrderBook,
    /// `GET /api/v4/spot/currencies`, read by [`Spot::list_currencies`].
    ListCurrencies,
    /// `GET /api/v4/spot/currencies/{currency}`, read by [`Spot::get_currency`].
    GetCurrency,
    /// `GET /api/v4/spot/trades`, read by [`Spot::list_spot_trades`].
    ListSpotTrades,
    /// `GET /api/v4/spot/candlesticks`, read by [`Spot::get_spot_candlesticks`].
    GetSpotCandlesticks,
    /// `GET /api/v4/spot/tickers`, read by [`Spot::get_spot_tickers`].
    GetSpotTickers,
    /// `GET /api/v4/spot/accounts`, read by [`Spot::list_spot_accounts`]. It is signed.
    ListSpotAccounts,
    /// `GET /api/v4/spot/orders/{order_id}`, read by [`Spot::get_spot_order`]. It is signed.
    GetSpotOrder,
    /// `GET /api/v4/spot/open_orders`, read by [`Spot::list_spot_open_orders`]. It is signed.
    ListSpotOpenOrders,
    /// `GET /api/v4/spot/orders`, read by [`Spot::list_spot_orders`]. It is signed.
    ListSpotOrders,
    /// `GET /api/v4/spot/my_trades`, read by [`Spot::list_spot_my_trades`]. It is signed.
    ListSpotMyTrades,
    /// `POST /api/v4/spot/orders`, sent by [`Spot::create_spot_order`]. It is signed.
    CreateSpotOrder,
    /// `DELETE /api/v4/spot/orders/{order_id}`, sent by [`Spot::cancel_spot_order`]. It is signed.
    CancelSpotOrder,
    /// `DELETE /api/v4/spot/orders`, sent by [`Spot::cancel_all_spot_orders`]. It is signed.
    CancelAllSpotOrders,
    /// `POST /api/v4/spot/price_orders`, sent by [`Spot::create_spot_price_triggered_order`]. It
    /// is signed.
    CreateSpotPriceTriggeredOrder,
    /// `GET /api/v4/spot/price_orders`, read by [`Spot::list_spot_price_triggered_orders`]. It is
    /// signed.
    ListSpotPriceTriggeredOrders,
    /// `DELETE /api/v4/spot/price_orders`, sent by
    /// [`Spot::cancel_all_spot_price_triggered_orders`]. It is signed.
    CancelAllSpotPriceTriggeredOrders,
    /// `GET /api/v4/spot/price_orders/{order_id}`, read by
    /// [`Spot::get_spot_price_triggered_order`]. It is signed.
    GetSpotPriceTriggeredOrder,
    /// `DELETE /api/v4/spot/price_orders/{order_id}`, sent by
    /// [`Spot::cancel_spot_price_triggered_order`]. It is signed.
    CancelSpotPriceTriggeredOrder,
}

/// The endpoints of the spot market. Get it from [`GateClient::spot`].
///
/// The view borrows the client, so a call is `client.spot().list_currency_pairs().await`.
pub struct Spot<'client, T: Transport<crate::EndpointId>> {
    client: &'client GateClient<T>,
}

impl<T: Transport<crate::EndpointId>> std::fmt::Debug for Spot<'_, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Spot").finish_non_exhaustive()
    }
}

impl<T: Transport<crate::EndpointId>> GateClient<T> {
    /// The spot market of this client.
    #[must_use]
    pub fn spot(&self) -> Spot<'_, T> {
        Spot { client: self }
    }
}

impl<T: Transport<crate::EndpointId>> Spot<'_, T> {
    /// Reads the server time and applies the offset to the local clock to `clock`.
    ///
    /// Gate serves this section on the host of the spot group, and a signed request is checked
    /// against the clock of that host. The call needs no credentials.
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

    /// Sends a request without a body to the spot base URL. `path` is the path of the request with
    /// every parameter filled in.
    async fn call<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<crate::EndpointId>,
        path: &str,
        query: Query,
    ) -> Result<Response<R>, Error> {
        self.call_with_body(endpoint, path, query, Bytes::new())
            .await
    }

    /// Sends a request with the JSON `body` to the spot base URL. The client signs the same bytes
    /// that it sends.
    async fn call_with_body<R: DeserializeOwned>(
        &self,
        endpoint: &Endpoint<crate::EndpointId>,
        path: &str,
        query: Query,
        body: Bytes,
    ) -> Result<Response<R>, Error> {
        self.client
            .call(endpoint, self.client.spot_base_url(), path, query, body)
            .await
    }
}
