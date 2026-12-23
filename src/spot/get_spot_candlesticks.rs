//! The candlesticks of one currency pair: `GET /api/v4/spot/candlesticks`.

use std::fmt;
use std::time::Duration;

use hfat_core::http::Method;
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, SeqAccess, Visitor};

use crate::query::{Query, WholeSeconds};
use crate::spot::{self, Spot};
use crate::wire::{Amount, Count};
use crate::{EndpointId, Error, Response};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Spot(spot::EndpointId::GetSpotCandlesticks),
    Method::GET,
    "/api/v4/spot/candlesticks",
    AuthKind::Public,
);

/// The parameters of [`Spot::get_spot_candlesticks`].
///
/// A parameter that is not set is not sent, and Gate applies its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetSpotCandlesticks {
    currency_pair: String,
    interval: Option<String>,
    limit: Option<u32>,
    from: Option<Duration>,
    to: Option<Duration>,
}

impl GetSpotCandlesticks {
    /// Asks for the candlesticks of `currency_pair`, written `BASE_QUOTE`, for example `BTC_USDT`.
    #[must_use]
    pub fn new(currency_pair: impl Into<String>) -> Self {
        Self {
            currency_pair: currency_pair.into(),
            interval: None,
            limit: None,
            from: None,
            to: None,
        }
    }

    /// Sets the time between two candlesticks, for example `1m`. Gate's default is `30m`, and the
    /// crate sends the text as it is. Gate states that `30d` is a calendar month and not an aligned
    /// 30 days.
    #[must_use]
    pub fn interval(mut self, interval: impl Into<String>) -> Self {
        self.interval = Some(interval.into());
        self
    }

    /// Sets the number of most recent candlesticks to return. Gate's default is 100.
    ///
    /// Gate's generated clients state that a request with `limit` and `from` or `to` is rejected.
    /// Gate's answers did not reject it (sourced 2026-09-01). They honoured `limit` when at most
    /// one of `from` and `to` was set, and ignored it when both were set.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the start of the window, as the time since 1970-01-01 UTC. The client sends it in
    /// whole seconds, as Gate's table requires, and drops a smaller remainder. Gate's default is
    /// `to` minus 100 intervals.
    #[must_use]
    pub fn from(mut self, since_epoch: Duration) -> Self {
        self.from = Some(since_epoch);
        self
    }

    /// Sets the end of the window, as the time since 1970-01-01 UTC. The client sends it in whole
    /// seconds, as Gate's table requires, and drops a smaller remainder. Gate's default is the
    /// current time.
    ///
    /// Gate refuses a `to` older than about 10000 intervals before now, and the refusal follows
    /// `to` and not `from` (sourced 2026-09-01).
    #[must_use]
    pub fn to(mut self, since_epoch: Duration) -> Self {
        self.to = Some(since_epoch);
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push("currency_pair", &self.currency_pair);
        query.push_option("interval", self.interval.as_ref());
        query.push_option("limit", self.limit.as_ref());
        query.push_option("from", self.from.map(WholeSeconds).as_ref());
        query.push_option("to", self.to.map(WholeSeconds).as_ref());
        query
    }
}

/// One candlestick, an element of the answer of [`Spot::get_spot_candlesticks`].
///
/// Gate sends a candlestick as an array of eight text values, with no key. The slots are the time,
/// the volume in the quote currency, the close, the high, the low, the open, the volume in the base
/// currency and the flag `win_complete`.
///
/// - unit: `time` is seconds since 1970-01-01 UTC.
///
/// verify: the slot order is the one of the vendor's page. In the recorded answer of the crate's
/// tests the `high` of each row is not below its `open` and `close`, and its `low` is not above
/// them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Candlestick {
    /// The time of the candlestick.
    pub time: u64,
    /// The volume in the quote currency.
    pub quote_volume: Decimal,
    /// The closing price.
    pub close: Decimal,
    /// The highest price.
    pub high: Decimal,
    /// The lowest price.
    pub low: Decimal,
    /// The opening price.
    pub open: Decimal,
    /// The volume in the base currency.
    pub base_volume: Decimal,
    /// Gate's text does not gloss the field. The candlestick of the interval that was still open
    /// carried `false`, and the closed ones carried `true` (sourced 2026-10-28).
    pub win_complete: bool,
}

impl<'de> Deserialize<'de> for Candlestick {
    /// Reads the eight slots in order. A value after the eighth never fails a release build. The
    /// strict mode of the tests and of the canary (the feature `deny-unknown-fields`) fails it,
    /// which is how a new value is noticed.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(CandlestickVisitor)
    }
}

/// The flag `win_complete`, which Gate writes as the text `true` or `false`.
struct WinComplete(bool);

impl<'de> Deserialize<'de> for WinComplete {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(WinCompleteVisitor)
    }
}

struct WinCompleteVisitor;

impl Visitor<'_> for WinCompleteVisitor {
    type Value = WinComplete;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the text true or false, or a boolean")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<WinComplete, E> {
        Ok(WinComplete(value))
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<WinComplete, E> {
        match text {
            "true" => Ok(WinComplete(true)),
            "false" => Ok(WinComplete(false)),
            other => Err(E::invalid_value(de::Unexpected::Str(other), &self)),
        }
    }
}

struct CandlestickVisitor;

impl<'de> Visitor<'de> for CandlestickVisitor {
    type Value = Candlestick;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an array of eight values, from the time to win_complete")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Candlestick, A::Error> {
        let time = sequence
            .next_element::<Count>()?
            .ok_or_else(|| de::Error::invalid_length(0, &self))?;
        let quote_volume = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(1, &self))?;
        let close = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(2, &self))?;
        let high = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(3, &self))?;
        let low = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(4, &self))?;
        let open = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(5, &self))?;
        let base_volume = sequence
            .next_element::<Amount>()?
            .ok_or_else(|| de::Error::invalid_length(6, &self))?;
        let win_complete = sequence
            .next_element::<WinComplete>()?
            .ok_or_else(|| de::Error::invalid_length(7, &self))?;
        while sequence.next_element::<IgnoredAny>()?.is_some() {
            if cfg!(any(test, feature = "deny-unknown-fields")) {
                return Err(de::Error::invalid_length(9, &self));
            }
        }
        Ok(Candlestick {
            time: time.0,
            quote_volume: quote_volume.0,
            close: close.0,
            high: high.0,
            low: low.0,
            open: open.0,
            base_volume: base_volume.0,
            win_complete: win_complete.0,
        })
    }
}

impl<T: Transport<EndpointId>> Spot<'_, T> {
    /// Returns the candlesticks of one currency pair, oldest first.
    ///
    /// Gate sends at most 1000 candlesticks per request, counted over the window and including
    /// both ends. A wider window draws the label `INVALID_PARAM_VALUE`, and a smaller `limit` does
    /// not rescue it (sourced 2026-09-01).
    ///
    /// - request: `GET /api/v4/spot/candlesticks`, with the parameters of [`GetSpotCandlesticks`].
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per IP on each public endpoint, and [`RateLimits`](crate::RateLimits) carries
    ///   what the answer reports.
    /// - security: none.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the spot section, the
    ///   operation that returns the market candlesticks.
    ///
    /// # Errors
    ///
    /// [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can have
    /// reached Gate. The label `INVALID_PARAM_VALUE` says that a parameter or the window is out of
    /// range.
    pub async fn get_spot_candlesticks(
        &self,
        request: GetSpotCandlesticks,
    ) -> Result<Response<Vec<Candlestick>>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use rust_decimal::Decimal;

    use super::GetSpotCandlesticks;
    use crate::GateClient;
    use crate::test_support::{Answer, MockTransport};

    /// The answer of a live call to `https://api.gateio.ws` with `interval=1m` and `limit=5`,
    /// sourced 2026-10-28.
    #[tokio::test]
    async fn the_recorded_answer_decodes_every_slot_of_every_row() {
        let transport = MockTransport::replying(Answer::json(
            include_str!(
                "../../tests/fixtures/spot/candlesticks_btc_usdt_1m_limit5__2026-10-28.json"
            ),
            &[
                ("x-gate-ratelimit-requests-remain", "199"),
                ("x-gate-ratelimit-limit", "200"),
                ("x-gate-ratelimit-reset-timestamp", "1793190112"),
            ],
        ));
        let client = GateClient::new(transport.clone());

        let answer = client
            .spot()
            .get_spot_candlesticks(GetSpotCandlesticks::new("BTC_USDT").interval("1m").limit(5))
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/candlesticks?currency_pair=BTC_USDT&interval=1m&limit=5"
        );
        assert_eq!(answer.rate_limits.reset_timestamp, Some(1_793_190_112));
        let rows = answer.data;
        assert_eq!(rows.len(), 5);

        let first = &rows[0];
        assert_eq!(first.time, 1_793_189_820);
        assert_eq!(first.quote_volume, Decimal::new(159_514_351_962_460, 8));
        assert_eq!(first.close, Decimal::new(810_254, 1));
        assert_eq!(first.high, Decimal::new(810_356, 1));
        assert_eq!(first.low, Decimal::new(810_132, 1));
        assert_eq!(first.open, Decimal::new(810_226, 1));
        assert_eq!(first.base_volume, Decimal::new(1_968_644_200, 8));
        assert!(first.win_complete);

        for row in &rows {
            assert!(row.high >= row.open.max(row.close), "{row:?}");
            assert!(row.low <= row.open.min(row.close), "{row:?}");
        }

        let still_open = &rows[4];
        assert_eq!(still_open.time, 1_793_190_060);
        assert!(!still_open.win_complete);
    }

    /// Each setter sets its own parameter, and the parameters go in the order of Gate's table.
    /// The window is sent in whole seconds, also when it is built from milliseconds.
    #[tokio::test]
    async fn every_parameter_is_sent_under_its_own_name() {
        let transport = MockTransport::replying(Answer::json("[]", &[]));
        let client = GateClient::new(transport.clone());

        client
            .spot()
            .get_spot_candlesticks(
                GetSpotCandlesticks::new("BTC_USDT")
                    .interval("1d")
                    .limit(3)
                    .from(Duration::from_secs(1_793_000_000))
                    .to(Duration::from_millis(1_793_190_100_999)),
            )
            .await
            .unwrap();

        assert_eq!(
            transport.only_request().uri(),
            "https://api.gateio.ws/api/v4/spot/candlesticks?currency_pair=BTC_USDT&interval=1d&limit=3&from=1793000000&to=1793190100"
        );
    }

    /// A row that lacks a slot fails the call and does not read as a candlestick with a zero. A
    /// row of numbers and a boolean, which Gate does not send, reads the same as the text form.
    #[tokio::test]
    async fn a_short_row_fails_and_the_number_forms_read_as_the_text_forms() {
        let answer_of = |body: &'static str| async move {
            GateClient::new(MockTransport::replying(Answer::json(body, &[])))
                .spot()
                .get_spot_candlesticks(GetSpotCandlesticks::new("BTC_USDT"))
                .await
        };

        let short = answer_of(r#"[["1793189820","1.5","2","3","1","2","0.5"]]"#).await;
        assert!(
            matches!(short, Err(hfat_core::Error::Decode { .. })),
            "{short:?}"
        );

        let numbers = answer_of(r#"[[1793189820,"1.5",2,3,1,2,0.5,false]]"#)
            .await
            .unwrap();
        assert_eq!(numbers.data[0].time, 1_793_189_820);
        assert_eq!(numbers.data[0].base_volume, Decimal::new(5, 1));
        assert!(!numbers.data[0].win_complete);
    }
}
