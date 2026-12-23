//! The identity of an endpoint, as a [`Transport`](hfat_core::Transport) sees it.

/// Identifies one Gate endpoint to a [`Transport`](hfat_core::Transport).
///
/// A transport that serves Gate implements `Transport<EndpointId>` and matches the id
/// exhaustively, for example to choose the rate-limit budget of each endpoint. The enum is
/// deliberately not `#[non_exhaustive]`: a release that adds an endpoint adds a variant, and the
/// build of such a transport then fails until it decides what the new endpoint costs.
///
/// A section exists only when its feature is on, so the match of a program that enables a subset of
/// the sections has only their variants. The variants of the sections hold the ids of their routes.
///
/// invariant: one route has one id, whichever view sends it. The route `GET /api/v4/spot/time` is
/// read by `sync_clock` of every view, so its id is not in a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndpointId {
    /// `GET /api/v4/spot/time`, read by the `sync_clock` method of every market view.
    ///
    /// Gate has no server-time route for futures, so a futures view reads this route too, from
    /// the host of the spot group.
    ServerTime,
    /// An endpoint of the spot market.
    #[cfg(feature = "spot")]
    Spot(crate::spot::EndpointId),
    /// An endpoint of the futures market.
    #[cfg(feature = "futures")]
    Futures(crate::futures::EndpointId),
    /// An endpoint of the wallet section.
    #[cfg(feature = "wallet")]
    Wallet(crate::wallet::EndpointId),
    /// An endpoint of the unified account section.
    #[cfg(feature = "unified")]
    Unified(crate::unified::EndpointId),
    /// An endpoint of the margin section.
    #[cfg(feature = "margin")]
    Margin(crate::margin::EndpointId),
    /// An endpoint of the account section.
    #[cfg(feature = "account")]
    Account(crate::account::EndpointId),
    /// An endpoint of the rebate section.
    #[cfg(feature = "rebate")]
    Rebate(crate::rebate::EndpointId),
}
