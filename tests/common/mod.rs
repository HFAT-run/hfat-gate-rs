//! What the integration tests share: a transport that answers from a script, and the table of
//! answer fixtures with an extra key.
#![allow(
    dead_code,
    reason = "each integration test file compiles this module and uses part of it"
)]

#[cfg(any(
    feature = "spot",
    feature = "futures",
    feature = "wallet",
    feature = "unified",
    feature = "margin",
    feature = "account",
    feature = "rebate"
))]
pub mod extra_keys;

pub mod answer_elements;

use hfat_gate::EndpointId;
use hfat_gate::hfat_core::bytes::Bytes;
use hfat_gate::hfat_core::http::Response;
use hfat_gate::hfat_core::{BuildRequest, Endpoint, Transport, TransportError};

/// Answers every call with the same body and status 200.
pub struct Fixed(pub &'static str);

impl Transport<EndpointId> for Fixed {
    #[allow(
        clippy::unused_async_trait_impl,
        reason = "the trait method returns a future, and this transport has no I/O to await"
    )]
    async fn send(
        &self,
        _endpoint: &Endpoint<EndpointId>,
        build: &BuildRequest<'_>,
    ) -> Result<Response<Bytes>, TransportError> {
        build()?;
        Ok(Response::new(Bytes::from_static(self.0.as_bytes())))
    }
}
