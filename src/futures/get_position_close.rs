//! The history of the closed positions: `GET /api/v4/futures/{settle}/position_close`.

use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::lenient::{
    option_decimal_from_str_or_number, option_whole_number_from_str_or_number,
};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::futures::enums::PositionCloseSide;
use crate::futures::{self, Futures};
use crate::query::{Query, WholeSeconds};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Futures(futures::EndpointId::GetPositionClose),
    Method::GET,
    "/api/v4/futures/{settle}/position_close",
    AuthKind::Signed,
);

/// The parameters of [`Futures::get_position_close`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetPositionClose {
    contract: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
    from: Option<Duration>,
    to: Option<Duration>,
    side: Option<String>,
    pnl: Option<String>,
}

impl GetPositionClose {
    /// Asks for the closed positions of every contract of the settlement currency.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for the closed positions of one contract, for example `BTC_USDT`.
    #[must_use]
    pub fn contract(mut self, contract: impl Into<String>) -> Self {
        self.contract = Some(contract.into());
        self
    }

    /// Sets the largest number of records in one answer, from 1 to 1000. Gate's default is 100.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the offset of the list, from 0. Gate's default is 0.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets the start of the time range, as the time since 1970-01-01 UTC. The client sends it in whole seconds and drops a smaller remainder. Gate's text names no unit, and its example is in seconds.
    ///
    /// Gate states that without it the start is the one that [`to`](Self::to) and
    /// [`limit`](Self::limit) give.
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the time range, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as it does for [`from`](Self::from), and drops a smaller remainder. Gate's default is the current time.
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    /// Asks for the positions of one side only. Gate's text is "Query side. long or shot", and
    /// it lists no other value.
    #[must_use]
    pub fn side(mut self, side: impl Into<String>) -> Self {
        self.side = Some(side.into());
        self
    }

    /// Asks for the positions by their profit or loss. Gate's text is "Query profit or loss",
    /// and it lists no value.
    #[must_use]
    pub fn pnl(mut self, pnl: impl Into<String>) -> Self {
        self.pnl = Some(pnl.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("contract", self.contract.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("offset", self.offset.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query.push_option("side", self.side.as_ref());
        query.push_option("pnl", self.pnl.as_ref());
        query
    }
}

/// One closed position, an element of the answer of [`Futures::get_position_close`].
///
/// - unit: `time` and `first_open_time` are seconds since 1970-01-01 UTC, a price is in the
///   quote currency, and a size is a number of contracts.
///
/// verify: the field names are those of the response table of the operation that lists the
/// position close history on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/#futures>. Gate marks `time`, `contract`,
/// `pnl` and `side` as required, and every field is an `Option` until a recorded answer carries
/// them, because one missing required field would fail every record of the page.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct PositionClose {
    /// Gate's "Position close time".
    ///
    /// Gate types it as a number with a fraction, so it is a `Decimal` and a fraction decodes.
    /// Gate's example carries whole seconds (sourced 2026-10-29).
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub time: Option<Decimal>,
    /// A key that Gate's table does not list. A live answer carried a JSON number in it beside
    /// `time` (sourced 2026-10-30). Gate states neither its unit nor its meaning, so it is a
    /// `Decimal`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub time_us: Option<Decimal>,
    /// The contract, for example `BTC_USDT`.
    pub contract: Option<String>,
    /// The side of the position.
    pub side: Option<PositionCloseSide>,
    /// The profit and loss of the closed position. Gate's table gives it no description.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl: Option<Decimal>,
    /// Gate's "PNL - Position P/L".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_pnl: Option<Decimal>,
    /// Gate's "PNL - Funding Fees".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_fund: Option<Decimal>,
    /// Gate's "PNL - Transaction Fees".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_fee: Option<Decimal>,
    /// A key that Gate's table does not list. A live answer carried decimal text in it beside
    /// `pnl_fee` (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub pnl_dividend: Option<Decimal>,
    /// A value that Gate's table lists without a description.
    pub text: Option<String>,
    /// Gate's "Max Trade Size".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub max_size: Option<Decimal>,
    /// Gate's "Cumulative closed position volume".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub accum_size: Option<Decimal>,
    /// Gate's "First Open Time".
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub first_open_time: Option<u64>,
    /// Gate states that it is the opening average price when `side` is `long`, and the closing
    /// average price when `side` is `short`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub long_price: Option<Decimal>,
    /// Gate states that it is the closing average price when `side` is `long`, and the opening
    /// average price when `side` is `short`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub short_price: Option<Decimal>,
    /// A key that Gate's table does not list. A live answer carried decimal text in it
    /// (sourced 2026-10-30), and Gate states no meaning for it. The answer also carries
    /// [`lever`](Self::lever), and the two are separate fields.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub leverage: Option<Decimal>,
    /// A key that Gate's table does not list. A live answer carried decimal text in it
    /// (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub lever: Option<Decimal>,
    /// A key that Gate's table does not list. A live answer carried a JSON string in it
    /// (sourced 2026-10-30). Gate lists no value set for it in this table, so the crate keeps
    /// the text.
    pub margin_mode: Option<String>,
    /// A key that Gate's table does not list. A live answer carried a whole number in it
    /// (sourced 2026-10-30), and Gate states no meaning for it.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub voucher_id: Option<u64>,
}

impl<T: Transport<EndpointId>> Futures<'_, T> {
    /// Returns the closed positions of the futures account of the settlement currency of this
    /// view, with the parts of their profit and loss.
    ///
    /// - request: `GET /api/v4/futures/{settle}/position_close`, with the parameters of
    ///   [`GetPositionClose`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each private futures read, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/#futures>, the futures
    ///   section, the operation that lists the position close history.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_position_close(
        &self,
        request: GetPositionClose,
    ) -> Result<Response<Vec<PositionClose>>, Error> {
        self.call(&ENDPOINT, &self.settle_path(&ENDPOINT), request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests;
