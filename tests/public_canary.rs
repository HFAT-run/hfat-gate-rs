//! The live canary of the public endpoints: one real call to each endpoint that needs no API key
//! and no signature, decoded with the strict mode of the crate. Four endpoints get a second call:
//! the tickers of one pair with `timezone=all`, which carry keys that the list of every pair lacks,
//! the contracts and the tickers of `btc`, the second settlement currency of the futures view, and
//! the futures candlesticks of a mark price.
//!
//! - run: `cargo nextest run -p hfat-gate --all-features --test public_canary --run-ignored
//!   only --success-output immediate`. The test is `#[ignore]`, so a plain test run never reaches
//!   the network.
//! - output: one verdict per endpoint: `decoded strict`, `EMPTY` or `FAILED`. An `EMPTY` row
//!   decoded an answer with no element, so it checked no field, and the summary counts it apart.
//!   A failed row names the field that did not decode, for
//!   example `at [3].slippage: invalid type ...`.
//! - record: the raw body and the headers of each answer are written into `HFAT_CANARY_RECORD_DIR`,
//!   or into `public-canary` under the test temporary directory of cargo when it is not set. A
//!   failed answer or a new fixture comes from the same run. The crate has no logging, so these
//!   files are the log of the run.
//! - keyless: every request is checked after it is built. The endpoint is `AuthKind::Public`, and
//!   none of the headers `KEY`, `SIGN` and `Timestamp` is present.
//! - coverage: the maintainers check that this file calls every public endpoint of the crate and no
//!   other.
#![cfg(all(
    feature = "reqwest",
    feature = "deny-unknown-fields",
    feature = "spot",
    feature = "futures"
))]

mod common;

use common::answer_elements::answer_elements;
use std::fmt::Write as _;
use std::future::Future;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hfat_gate::futures::types::Contract;
use hfat_gate::futures::{
    AdlRiskStates, FundingRateRecord, FuturesCandlestick, FuturesOrderBook, FuturesTicker,
    FuturesTrade, GetDepthSnapshot, GetFundingRateHistory, GetFuturesContract, GetFuturesKlines,
    GetFuturesTickers, ListFuturesContracts, ListFuturesTrades, Settle,
};
use hfat_gate::hfat_core::SyncedClock;
use hfat_gate::hfat_core::bytes::Bytes;
use hfat_gate::hfat_core::http::{HeaderMap, Method};
use hfat_gate::hfat_core::{
    AuthKind, BuildRequest, Endpoint, SignError, Transport, TransportError,
};
use hfat_gate::spot::types::{Currency, CurrencyPair, Trade};
use hfat_gate::spot::{
    Candlestick, GetCurrency, GetCurrencyPair, GetOrderBook, GetSpotCandlesticks, GetSpotTickers,
    ListSpotTrades, OrderBook, Ticker,
};
use hfat_gate::{EndpointId, Error};

/// How long one call may wait for Gate.
const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// The headers by which a signed request carries the key, the signature and the time.
const CREDENTIAL_HEADERS: [&str; 3] = ["key", "sign", "timestamp"];

/// One request and its answer, as the transport saw them.
#[derive(Clone)]
struct Exchange {
    id: EndpointId,
    method: Method,
    path: &'static str,
    auth: AuthKind,
    /// `None` when the client failed before it built the request.
    uri: Option<String>,
    sent_credentials: bool,
    status: u16,
    headers: HeaderMap,
    body: Bytes,
}

type Exchanges = Arc<Mutex<Vec<Exchange>>>;

/// Sends through `inner` and keeps every request and answer.
struct Recording<T> {
    inner: T,
    exchanges: Exchanges,
}

impl<T: Transport<EndpointId>> Transport<EndpointId> for Recording<T> {
    async fn send(
        &self,
        endpoint: &Endpoint<EndpointId>,
        build: &BuildRequest<'_>,
    ) -> Result<hfat_gate::hfat_core::http::Response<Bytes>, TransportError> {
        let request_facts: Mutex<Option<(String, bool)>> = Mutex::new(None);
        let capture = || -> Result<_, SignError> {
            let request = build()?;
            let sent_credentials = CREDENTIAL_HEADERS
                .iter()
                .any(|name| request.headers().contains_key(*name));
            *request_facts.lock().unwrap() = Some((request.uri().to_string(), sent_credentials));
            Ok(request)
        };
        let answer = self.inner.send(endpoint, &capture).await?;
        let request_facts = request_facts.lock().unwrap().take();
        self.exchanges.lock().unwrap().push(Exchange {
            id: endpoint.id,
            method: endpoint.method.clone(),
            path: endpoint.path_template,
            auth: endpoint.auth,
            sent_credentials: request_facts.as_ref().is_some_and(|(_, sent)| *sent),
            uri: request_facts.map(|(uri, _)| uri),
            status: answer.status().as_u16(),
            headers: answer.headers().clone(),
            body: answer.body().clone(),
        });
        Ok(answer)
    }
}

/// The outcome of one call.
struct Row {
    label: &'static str,
    exchange: Option<Exchange>,
    /// `Ok` when the answer decoded strictly, and the reason when it did not.
    verdict: Result<(), String>,
}

/// The members of an answer object that hold its list. Gate sends every list as a bare array, so it names none.
const LIST_MEMBERS: &[&str] = &[];

/// What a row says about its call. An answer with no element decodes and checks no field, so it
/// is neither a pass nor a failure.
#[derive(Debug, PartialEq, Eq)]
enum Outcome<'row> {
    /// The answer decoded strictly and holds an element, or holds a body that has no count.
    Decoded,
    /// The answer decoded and holds no element.
    Empty,
    /// The call or the decode failed, for this reason.
    Failed(&'row str),
}

impl Row {
    fn outcome(&self) -> Outcome<'_> {
        if let Err(reason) = &self.verdict {
            return Outcome::Failed(reason);
        }
        let elements = self
            .exchange
            .as_ref()
            .and_then(|exchange| answer_elements(&exchange.body, LIST_MEMBERS));
        if elements == Some(0) {
            Outcome::Empty
        } else {
            Outcome::Decoded
        }
    }
}

/// Says why a call failed. `locate` finds the field of a body that did not decode, or returns
/// `None` and leaves the message of the decoder.
fn describe(error: Error, locate: impl FnOnce(&[u8]) -> Option<String>) -> String {
    match error {
        hfat_gate::hfat_core::Error::Decode { body, source, .. } => {
            locate(&body).unwrap_or_else(|| {
                source
                    .decoder_error()
                    .map_or_else(|| source.to_string(), ToString::to_string)
            })
        }
        other => other.to_string(),
    }
}

/// Decodes the body again with a decoder that tracks the path, so the reason names the field.
fn locate_in<R: serde::de::DeserializeOwned>(body: &[u8]) -> Option<String> {
    let mut deserializer = serde_json::Deserializer::from_slice(body);
    serde_path_to_error::deserialize::<_, R>(&mut deserializer)
        .err()
        .map(|error| format!("at {}: {}", error.path(), error.inner()))
}

/// Runs one call and judges it. The call is awaited here, so the calls run one after another.
/// `T` is what the call returns: the answer of an endpoint, or the result of a clock sync.
async fn step<T>(
    label: &'static str,
    exchanges: &Exchanges,
    call: impl Future<Output = Result<T, Error>>,
    locate: fn(&[u8]) -> Option<String>,
) -> Row {
    let sent_before = exchanges.lock().unwrap().len();
    let verdict = match tokio::time::timeout(CALL_TIMEOUT, call).await {
        Err(_) => Err(format!("no answer within {CALL_TIMEOUT:?}")),
        Ok(Ok(_)) => Ok(()),
        Ok(Err(error)) => Err(describe(error, locate)),
    };
    let exchange = exchanges.lock().unwrap().get(sent_before).cloned();
    Row {
        label,
        exchange,
        verdict,
    }
}

/// Prints one line per row and returns the number of failed rows.
fn report(rows: &[Row]) -> usize {
    println!("public canary: {} calls", rows.len());
    for row in rows {
        let (verdict, detail) = match row.outcome() {
            Outcome::Decoded => ("decoded strict", String::new()),
            Outcome::Empty => (
                "EMPTY",
                "  the answer holds no element, nothing was checked".to_owned(),
            ),
            Outcome::Failed(reason) => ("FAILED", format!("  {reason}")),
        };
        let mut line = format!("{verdict:<15} {:<36}", row.label);
        if let Some(exchange) = &row.exchange {
            let _ = write!(
                line,
                " {:<32} {} {} {} bytes",
                format!("{:?}", exchange.id),
                exchange.method,
                exchange.status,
                exchange.body.len()
            );
        }
        println!("{line}{detail}");
    }
    let failed = rows.iter().filter(|row| row.verdict.is_err()).count();
    let empty = rows
        .iter()
        .filter(|row| row.outcome() == Outcome::Empty)
        .count();
    println!(
        "public canary: {} decoded strict, {empty} empty, {failed} failed",
        rows.len() - failed - empty
    );
    failed
}

/// Writes the raw body and the headers of every answer into `directory`.
fn record(directory: &Path, rows: &[Row]) {
    std::fs::create_dir_all(directory).unwrap();
    for (number, row) in rows.iter().enumerate() {
        let Some(exchange) = &row.exchange else {
            continue;
        };
        let stem = format!(
            "{number:02}_{}",
            exchange
                .path
                .trim_start_matches('/')
                .replace(['/', '{', '}'], "_")
        );
        std::fs::write(directory.join(format!("{stem}.json")), &exchange.body).unwrap();
        let mut headers = format!(
            "{} {}\n",
            exchange.status,
            exchange.uri.as_deref().unwrap_or("")
        );
        for (name, value) in &exchange.headers {
            let _ = writeln!(
                headers,
                "{name}: {}",
                String::from_utf8_lossy(value.as_bytes())
            );
        }
        std::fs::write(directory.join(format!("{stem}.headers.txt")), headers).unwrap();
    }
}

/// A request without a key and without a signature is the only request this canary may send.
fn assert_keyless(exchanges: &[Exchange]) {
    for exchange in exchanges {
        assert_eq!(
            exchange.auth,
            AuthKind::Public,
            "{:?} is not a public endpoint",
            exchange.id
        );
        assert!(
            !exchange.sent_credentials,
            "{:?} sent a key, a signature or a time in a header",
            exchange.id
        );
    }
}

type LiveClient = hfat_gate::GateClient<Recording<hfat_gate::hfat_core::ReqwestTransport>>;

/// The calls of the futures view, one after another.
async fn futures_rows(client: &LiveClient, clock: &SyncedClock, exchanges: &Exchanges) -> Vec<Row> {
    let futures = client.futures(Settle::Usdt);
    let mut rows = vec![
        step(
            "futures.sync_clock",
            exchanges,
            futures.sync_clock(clock),
            |_| None,
        )
        .await,
        step(
            "futures.list_futures_contracts",
            exchanges,
            futures.list_futures_contracts(ListFuturesContracts::new()),
            locate_in::<Vec<Contract>>,
        )
        .await,
        step(
            "futures.list_futures_contracts(btc)",
            exchanges,
            client
                .futures(Settle::Btc)
                .list_futures_contracts(ListFuturesContracts::new()),
            locate_in::<Vec<Contract>>,
        )
        .await,
        step(
            "futures.get_futures_contract",
            exchanges,
            futures.get_futures_contract(GetFuturesContract::new("BTC_USDT")),
            locate_in::<Contract>,
        )
        .await,
        step(
            "futures.get_depth_snapshot",
            exchanges,
            futures.get_depth_snapshot(GetDepthSnapshot::new("BTC_USDT").limit(5).with_id(true)),
            locate_in::<FuturesOrderBook>,
        )
        .await,
    ];
    rows.extend(futures_market_data_rows(client, exchanges).await);
    rows
}

/// The market data calls of the futures view that follow the contract calls.
async fn futures_market_data_rows(client: &LiveClient, exchanges: &Exchanges) -> Vec<Row> {
    let futures = client.futures(Settle::Usdt);
    vec![
        step(
            "futures.list_futures_trades",
            exchanges,
            futures.list_futures_trades(ListFuturesTrades::new("BTC_USDT").limit(5)),
            locate_in::<Vec<FuturesTrade>>,
        )
        .await,
        step(
            "futures.get_futures_tickers",
            exchanges,
            futures.get_futures_tickers(GetFuturesTickers::new()),
            locate_in::<Vec<FuturesTicker>>,
        )
        .await,
        step(
            "futures.get_futures_tickers(btc)",
            exchanges,
            client
                .futures(Settle::Btc)
                .get_futures_tickers(GetFuturesTickers::new().contract("BTC_USD")),
            locate_in::<Vec<FuturesTicker>>,
        )
        .await,
        step(
            "futures.get_futures_klines",
            exchanges,
            futures.get_futures_klines(GetFuturesKlines::new("BTC_USDT").interval("1m").limit(5)),
            locate_in::<Vec<FuturesCandlestick>>,
        )
        .await,
        step(
            "futures.get_futures_klines(mark)",
            exchanges,
            futures.get_futures_klines(
                GetFuturesKlines::new("mark_BTC_USDT")
                    .interval("1m")
                    .limit(3),
            ),
            locate_in::<Vec<FuturesCandlestick>>,
        )
        .await,
        step(
            "futures.get_funding_rate_history",
            exchanges,
            futures.get_funding_rate_history(GetFundingRateHistory::new("BTC_USDT").limit(5)),
            locate_in::<Vec<FundingRateRecord>>,
        )
        .await,
        step(
            "futures.get_futures_adl_risk_states",
            exchanges,
            futures.get_futures_adl_risk_states(),
            locate_in::<AdlRiskStates>,
        )
        .await,
    ]
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "calls the live Gate API"]
async fn every_public_endpoint_decodes_its_real_answer_strictly() {
    let exchanges: Exchanges = Arc::default();
    let clock = Arc::new(SyncedClock::new());
    let client = LiveClient::builder(Recording {
        inner: hfat_gate::hfat_core::ReqwestTransport::new().unwrap(),
        exchanges: Arc::clone(&exchanges),
    })
    .clock(clock.clone())
    .build();
    let spot = client.spot();
    let mut rows = vec![
        step(
            "spot.sync_clock",
            &exchanges,
            spot.sync_clock(&clock),
            |_| None,
        )
        .await,
        step(
            "spot.list_currency_pairs",
            &exchanges,
            spot.list_currency_pairs(),
            locate_in::<Vec<CurrencyPair>>,
        )
        .await,
        step(
            "spot.get_currency_pair",
            &exchanges,
            spot.get_currency_pair(GetCurrencyPair::new("BTC_USDT")),
            locate_in::<CurrencyPair>,
        )
        .await,
        step(
            "spot.get_order_book",
            &exchanges,
            spot.get_order_book(GetOrderBook::new("BTC_USDT").limit(5).with_id(true)),
            locate_in::<OrderBook>,
        )
        .await,
        step(
            "spot.list_currencies",
            &exchanges,
            spot.list_currencies(),
            locate_in::<Vec<Currency>>,
        )
        .await,
        step(
            "spot.get_currency",
            &exchanges,
            spot.get_currency(GetCurrency::new("BTC")),
            locate_in::<Currency>,
        )
        .await,
        step(
            "spot.list_spot_trades",
            &exchanges,
            spot.list_spot_trades(ListSpotTrades::new("BTC_USDT").limit(5)),
            locate_in::<Vec<Trade>>,
        )
        .await,
        step(
            "spot.get_spot_candlesticks",
            &exchanges,
            spot.get_spot_candlesticks(
                GetSpotCandlesticks::new("BTC_USDT").interval("1m").limit(5),
            ),
            locate_in::<Vec<Candlestick>>,
        )
        .await,
        step(
            "spot.get_spot_tickers",
            &exchanges,
            spot.get_spot_tickers(GetSpotTickers::new()),
            locate_in::<Vec<Ticker>>,
        )
        .await,
        step(
            "spot.get_spot_tickers(BTC_USDT, all)",
            &exchanges,
            spot.get_spot_tickers(
                GetSpotTickers::new()
                    .currency_pair("BTC_USDT")
                    .timezone("all"),
            ),
            locate_in::<Vec<Ticker>>,
        )
        .await,
    ];
    rows.extend(futures_rows(&client, &clock, &exchanges).await);

    assert_keyless(&exchanges.lock().unwrap());
    let directory = std::env::var_os("HFAT_CANARY_RECORD_DIR").map_or_else(
        || Path::new(env!("CARGO_TARGET_TMPDIR")).join("public-canary"),
        std::path::PathBuf::from,
    );
    record(&directory, &rows);
    println!("public canary: answers recorded in {}", directory.display());
    let failed = report(&rows);
    assert_eq!(
        failed, 0,
        "{failed} public endpoints did not decode strictly"
    );
}

/// The canary can fail, and it says where. The recorded answer decodes. The same answer with one
/// key that the type lacks fails, and the reason holds the path of that key.
#[tokio::test]
async fn a_key_the_type_lacks_fails_the_row_and_names_where() {
    use hfat_gate::GateClient;

    let recorded = include_str!("fixtures/spot/currency_pair_btc_usdt__2026-10-28.json");
    let with_extra_key = recorded.replacen("\"id\"", "\"extraKey\":1,\"id\"", 1);
    assert_ne!(with_extra_key, recorded);

    let mut verdicts = Vec::new();
    for body in [recorded, Box::leak(with_extra_key.into_boxed_str())] {
        let exchanges: Exchanges = Arc::default();
        let client = GateClient::new(Recording {
            inner: common::Fixed(body),
            exchanges: Arc::clone(&exchanges),
        });
        let row = step(
            "spot.get_currency_pair",
            &exchanges,
            client
                .spot()
                .get_currency_pair(GetCurrencyPair::new("BTC_USDT")),
            locate_in::<CurrencyPair>,
        )
        .await;
        verdicts.push(row.verdict);
    }

    assert_eq!(verdicts[0], Ok(()));
    let reason = verdicts[1].as_ref().unwrap_err();
    assert!(
        reason.starts_with("at extraKey: unknown field `extraKey`"),
        "unexpected reason: {reason}"
    );
}

/// Catches an answer with no element that reads as a pass: `[]` decodes as a list of currencies,
/// so a row that judges only the decode reports it `decoded strict`.
#[tokio::test]
async fn an_answer_with_no_element_is_an_empty_row_and_not_a_pass() {
    let exchanges: Exchanges = Arc::default();
    let client = hfat_gate::GateClient::new(Recording {
        inner: common::Fixed("[]"),
        exchanges: Arc::clone(&exchanges),
    });

    let row = step(
        "spot.list_currencies",
        &exchanges,
        client.spot().list_currencies(),
        locate_in::<Vec<Currency>>,
    )
    .await;

    assert_eq!(row.outcome(), Outcome::Empty);
}

/// Catches a row that calls an answer empty because it holds no list: the recorded currency pair
/// is one object, and it is a pass.
#[tokio::test]
async fn an_answer_with_an_object_is_a_pass() {
    let recorded = include_str!("fixtures/spot/currency_pair_btc_usdt__2026-10-28.json");
    let exchanges: Exchanges = Arc::default();
    let client = hfat_gate::GateClient::new(Recording {
        inner: common::Fixed(recorded),
        exchanges: Arc::clone(&exchanges),
    });

    let row = step(
        "spot.get_currency_pair",
        &exchanges,
        client
            .spot()
            .get_currency_pair(GetCurrencyPair::new("BTC_USDT")),
        locate_in::<CurrencyPair>,
    )
    .await;

    assert_eq!(row.outcome(), Outcome::Decoded);
}

/// Catches a count that reads the wrong arrays: every array (the lists inside the elements add to
/// the count), a wrapper whose named `data` is read as one element (`{"data":[]}` would pass), or a
/// record that holds an empty list or no member, which is read as an empty list (an order book with
/// two empty sides and the `{}` of a ping would be called empty).
#[test]
fn a_list_answer_counts_its_root_array_or_the_named_members_and_every_other_answer_is_one_record() {
    let elements = |body: &str, members: &[&str]| answer_elements(body.as_bytes(), members);

    assert_eq!(
        elements(r#"[{"pairs": ["a"]}, {"pairs": []}]"#, &[]),
        Some(2)
    );
    assert_eq!(elements("[]", &[]), Some(0));
    assert_eq!(
        elements(r#"{"code": 0, "data": [], "extra": [1, 2]}"#, &["data"]),
        Some(0)
    );
    assert_eq!(
        elements(r#"{"code": 0, "data": [1, 2, 3]}"#, &["data"]),
        Some(3)
    );
    assert_eq!(elements(r#"{"code": 0, "data": []}"#, &[]), Some(1));
    assert_eq!(
        elements(r#"{"lastUpdateId": 5, "bids": [], "asks": []}"#, &[]),
        Some(1)
    );
    assert_eq!(elements("{}", &[]), Some(1));
    assert_eq!(elements("<html>blocked</html>", &[]), None);
}
