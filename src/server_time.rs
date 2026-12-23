//! The read of the server time that every `sync_clock` of the crate shares.
//!
//! Gate has one route for the server time, `GET /api/v4/spot/time`, and it sits on the spot host
//! group. A signed request of any section is checked against the clock of the host that receives
//! it, so the `sync_clock` of every view delegates here, and the futures view sends the read to
//! the spot base URL as well. The read has its own endpoint id, [`EndpointId::ServerTime`], because
//! one route gets one id whichever view reached it.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the operation
//! that returns the server time.

use std::time::{Duration, UNIX_EPOCH};

use hfat_core::bytes::Bytes;
use hfat_core::http::Method;
use hfat_core::{AuthKind, ClockSync, Endpoint, SyncedClock, Transport};
use serde::Deserialize;

use crate::query::Query;
use crate::{EndpointId, Error, GateClient};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::ServerTime,
    Method::GET,
    "/api/v4/spot/time",
    AuthKind::Public,
);

/// The answer of `GET /api/v4/spot/time`.
///
/// unit: milliseconds since the epoch.
///
/// verify: the answer of the vendor's REST page holds `server_time` as a thirteen-digit number,
/// which is a count of milliseconds.
#[derive(Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
struct ServerTime {
    server_time: u64,
}

impl<T: Transport<EndpointId>> GateClient<T> {
    /// Reads `GET /api/v4/spot/time` from the spot base URL and applies the offset to the server to
    /// `clock`.
    ///
    /// - side effects: sends one request, and stores the offset in `clock` when it succeeds.
    /// - invariant: the offset stays as it was when the call fails.
    ///
    /// # Errors
    ///
    /// - [`Error`]: the call for the server time failed.
    /// - [`Error::Decode`](hfat_core::Error::Decode): the server time is outside the range of
    ///   times that this platform represents.
    pub(crate) async fn sync_clock_from_spot_time(
        &self,
        clock: &SyncedClock,
    ) -> Result<ClockSync, Error> {
        clock
            .sync(|| async {
                let answer = self
                    .call::<ServerTime>(
                        &ENDPOINT,
                        self.spot_base_url(),
                        ENDPOINT.path_template,
                        Query::new(),
                        Bytes::new(),
                    )
                    .await?;
                UNIX_EPOCH
                    .checked_add(Duration::from_millis(answer.data.server_time))
                    .ok_or_else(|| Error::Decode {
                        status: answer.status,
                        acceptance_stated: true,
                        body: Bytes::new(),
                        source: "the server time is outside the range of times that this platform \
                                 represents"
                            .into(),
                    })
            })
            .await
    }
}

#[cfg(test)]
mod tests;
