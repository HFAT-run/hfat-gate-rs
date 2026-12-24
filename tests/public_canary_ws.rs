//! The live canary of the public WebSocket channels: for each market one connection to Gate, one
//! subscription to each public channel, and every message decoded with the strict mode of the crate.
//!
//! - run: `cargo nextest run -p hfat-gate --all-features --features hfat-core/ws-tungstenite --test
//!   public_canary_ws --run-ignored all --success-output immediate`. The live test is `#[ignore]`, so
//!   a plain test run never reaches the network.
//! - output: one line per channel with the number of its messages, of the messages that did not decode
//!   and of the breaks in its sequence, and the first failure. The run fails on any failure and on a
//!   channel that sent nothing. A channel that Gate can leave silent for minutes has the verdict `no
//!   message` then. It is neither passed nor failed, because nothing of it was checked.
//! - failure: the reason names the key, for example `at result.l: ...`. The canary then decodes recorded
//!   messages of the channel, so it also says whether Gate or the crate changed.
//! - no connection: a handshake that is refused with HTTP 5xx or 429, or that is not answered within
//!   10 seconds, is tried again twice, after 5 and then 15 seconds, and each try is printed. After the
//!   third the run fails, because no message was checked. Every other failure ends the run at once.
//! - record: every message is written into `HFAT_CANARY_RECORD_DIR`, or into `public-canary-ws` under
//!   the test temporary directory of cargo when it is not set.
//! - bounds: the test of a market opens one connection, never a second one. It ends within 40 seconds
//!   when the first handshake is answered, and within 90 seconds when it takes all three tries.
//! - keyless: the client holds no credentials, and every subscription is `AuthKind::Public`.

use std::fmt::{Debug, Display};
use std::future::Future;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hfat_gate::hfat_core::AuthKind;
use hfat_gate::hfat_core::http::{Request, StatusCode};
use hfat_gate::hfat_core::ws::{
    Batch, Connection, Connector, Continuity, ContinuityCheck, Error, Event, Message, Protocol,
    SequenceId, SequenceLink, Socket, TungsteniteConnector, Undecodable, Vocabulary,
};
use hfat_gate::websocket::{Acknowledgement, Refusal};
use serde::de::DeserializeOwned;
use tokio::time::{Instant, timeout, timeout_at};

#[path = "public_canary_ws/futures.rs"]
mod futures;
#[path = "public_canary_ws/spot.rs"]
mod spot;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Before the second and the third try of a handshake.
const RETRY_PAUSES: [Duration; 2] = [Duration::from_secs(5), Duration::from_secs(15)];
const READ_TIME: Duration = Duration::from_secs(20);
/// For the subscriptions, and again for the close frame.
const SEND_TIMEOUT: Duration = Duration::from_secs(5);

/// What the canary needs to know of one market.
trait Market: Sized {
    type Channel: Clone + Debug + Display;
    type Vocabulary: Vocabulary<
            Acknowledgement = Acknowledgement<Self::Channel>,
            Refusal = Refusal<Self::Channel>,
        >;
    type Protocol: Protocol<Vocabulary = Self::Vocabulary>;

    /// The name of the file that keeps the messages of a run.
    const RECORD_FILE: &'static str;
    /// Messages that decoded when they were recorded, at least one for each channel.
    const RECORDED: &'static str;

    fn protocol() -> Self::Protocol;
    /// One subscription to each public channel.
    fn subscriptions() -> Vec<Subscription<Self>>;
    fn channel(subscription: &Subscription<Self>) -> &Self::Channel;
    fn auth(subscription: &Subscription<Self>) -> AuthKind;
    /// Whether Gate can send nothing on the channel for longer than the canary reads.
    fn can_be_silent(channel: &Self::Channel) -> bool;
    /// - none: data of a channel that the canary does not subscribe to.
    fn content(data: &Data<Self>) -> Option<Content>;
    /// Says which key of a push did not decode.
    ///
    /// - none: the push decodes.
    fn locate(channel: &str, text: &str) -> Option<String>;
}

type Subscription<M> = <<M as Market>::Protocol as Protocol>::Subscription;
type Data<M> = <<M as Market>::Vocabulary as Vocabulary>::Data;

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Passed,
    NoMessage,
    Failed,
}

/// What the canary saw of one channel.
struct Tally {
    channel: String,
    can_be_silent: bool,
    is_subscribed: bool,
    messages: usize,
    /// Messages, and elements of a list, that did not decode.
    undecodable: usize,
    has_sequence: bool,
    breaks: usize,
    chain: ContinuityCheck,
    first_failure: Option<String>,
}

impl Tally {
    fn new(channel: String, can_be_silent: bool) -> Self {
        Self {
            channel,
            can_be_silent,
            is_subscribed: false,
            messages: 0,
            undecodable: 0,
            has_sequence: false,
            breaks: 0,
            chain: ContinuityCheck::new(),
            first_failure: None,
        }
    }

    fn fail(&mut self, reason: String) {
        self.first_failure.get_or_insert(reason);
    }

    /// Counts a message and compares its place in the sequence with the one before it.
    fn follow(&mut self, link: Option<SequenceLink>) {
        self.messages += 1;
        let Some(link) = link else { return };
        self.has_sequence = true;
        if self.messages == 1
            && self.channel.ends_with(".order_book_update")
            && let SequenceLink::Range { first, .. } = link
        {
            self.chain.anchor(whole(first) - 1);
        }
        let problem = match self.chain.check(link) {
            Continuity::Snapshot | Continuity::Chained => return,
            Continuity::Gap { expected, received } => {
                format!("a message is missing: `U` should be {expected} and is {received}")
            }
            Continuity::NoBase => "a change arrived before a whole book".to_owned(),
            other => format!("a message without a place in the sequence: {other:?}"),
        };
        self.breaks += 1;
        self.fail(problem);
        if let SequenceLink::Range { last, .. } = link {
            self.chain.anchor(whole(last));
        }
    }

    fn verdict(&self) -> Verdict {
        if !self.is_subscribed || self.first_failure.is_some() {
            Verdict::Failed
        } else if self.messages > 0 {
            Verdict::Passed
        } else if self.can_be_silent {
            Verdict::NoMessage
        } else {
            Verdict::Failed
        }
    }

    fn line(&self) -> String {
        let failure = match &self.first_failure {
            Some(failure) => failure.as_str(),
            None if !self.is_subscribed => "Gate did not acknowledge the subscription",
            None if self.messages == 0 => "Gate sent no message",
            None => "",
        };
        let sequence = if self.has_sequence {
            format!("{} breaks in the sequence", self.breaks)
        } else {
            "states no sequence".to_owned()
        };
        format!(
            "{:<10} {:<26} {:>5} messages, {} not decoded, {sequence}  {failure}",
            match self.verdict() {
                Verdict::Passed => "ok",
                Verdict::NoMessage => "no message",
                Verdict::Failed => "FAILED",
            },
            self.channel,
            self.messages,
            self.undecodable,
        )
    }
}

fn whole(id: SequenceId) -> u64 {
    u64::try_from(id.get()).expect("an id of Gate should fit, because its type holds a u64")
}

/// The verdict of a run: one tally per channel, and the failures that belong to no channel.
struct Report<M> {
    tallies: Vec<Tally>,
    other_failures: Vec<String>,
    market: PhantomData<M>,
}

impl<M: Market> Report<M> {
    fn new() -> Self {
        Self {
            tallies: M::subscriptions()
                .iter()
                .map(M::channel)
                .map(|channel| Tally::new(channel.to_string(), M::can_be_silent(channel)))
                .collect(),
            other_failures: Vec::new(),
            market: PhantomData,
        }
    }

    fn tally(&mut self, channel: &str) -> Option<&mut Tally> {
        self.tallies
            .iter_mut()
            .find(|tally| tally.channel == channel)
    }

    fn fail(&mut self, channel: &str, reason: String) {
        match self.tally(channel) {
            Some(tally) => tally.fail(reason),
            None => self.other_failures.push(format!("{channel}: {reason}")),
        }
    }

    fn read(&mut self, event: Event<M::Vocabulary>) {
        match event {
            Event::Data(data) => match M::content(&data) {
                Some(content) => {
                    let channel = content.channel.as_str();
                    match self.tally(channel) {
                        Some(tally) => {
                            tally.follow(content.link);
                            tally.undecodable += content.failures.len();
                        }
                        None => self.fail(channel, "not a subscribed channel".to_owned()),
                    }
                    if let Some(failure) = content.failures.first() {
                        self.fail(channel, format!("{failure}. {}", who_changed::<M>(channel)));
                    }
                }
                None => self
                    .other_failures
                    .push(format!("the canary does not know this data: {data:?}")),
            },
            Event::Subscribed(answer) => {
                let channel = answer.channel.to_string();
                match self.tally(&channel) {
                    Some(tally) => tally.is_subscribed = true,
                    None => self.fail(&channel, "not a subscribed channel".to_owned()),
                }
            }
            Event::Refused(refusal) => self.fail(
                &refusal.channel.to_string(),
                format!(
                    "Gate refused the subscription: {:?} {:?}",
                    refusal.code, refusal.message
                ),
            ),
            Event::Undecodable(failure) => {
                let channel = failure
                    .channel
                    .as_deref()
                    .unwrap_or("a message without a channel");
                if let Some(tally) = self.tally(channel) {
                    tally.undecodable += 1;
                }
                self.fail(channel, explain::<M>(channel, &failure));
            }
            Event::Notice(notice) => println!("notice of Gate: {notice:?}"),
            Event::Unknown(message) => self.other_failures.push(format!(
                "a message that the crate does not model: {}",
                text(&message)
            )),
            other => self
                .other_failures
                .push(format!("an event that nothing asked for: {other:?}")),
        }
    }

    /// Prints the verdicts and returns whether no channel failed.
    fn print(&self) -> bool {
        for tally in &self.tallies {
            println!("{}", tally.line());
        }
        for failure in &self.other_failures {
            println!("FAILED  {failure}");
        }
        self.other_failures.is_empty()
            && self
                .tallies
                .iter()
                .all(|tally| tally.verdict() != Verdict::Failed)
    }
}

/// What the canary reads of one push.
struct Content {
    channel: String,
    /// - none: the channel states no sequence.
    link: Option<SequenceLink>,
    /// The reasons of the elements that did not decode.
    failures: Vec<String>,
}

impl Content {
    fn new(channel: &impl Display, link: Option<SequenceLink>) -> Self {
        Self {
            channel: channel.to_string(),
            link,
            failures: Vec::new(),
        }
    }

    fn list<T: DeserializeOwned>(channel: &impl Display, batch: &Batch<T>) -> Self {
        let failures = batch
            .iter()
            .filter_map(|element| element.as_ref().err())
            .map(|failure| {
                let text = String::from_utf8_lossy(&failure.raw);
                path_of_failure::<T>(&text).unwrap_or_else(|| failure.to_string())
            })
            .collect();
        Self {
            channel: channel.to_string(),
            link: None,
            failures,
        }
    }
}

fn text(message: &Message) -> String {
    String::from_utf8_lossy(message.as_bytes()).into_owned()
}

/// Says which key of a message did not decode, and who changed.
fn explain<M: Market>(channel: &str, failure: &Undecodable) -> String {
    match locate::<M>(channel, &text(&failure.message)) {
        Some(reason) => format!("{reason}. {}", who_changed::<M>(channel)),
        None => format!("{} in {}", failure.source, text(&failure.message)),
    }
}

/// Decodes a text again with a decoder that tracks the path.
///
/// - none: the text decodes.
fn path_of_failure<T: DeserializeOwned>(text: &str) -> Option<String> {
    let mut decoder = serde_json::Deserializer::from_str(text);
    serde_path_to_error::deserialize::<_, T>(&mut decoder)
        .err()
        .map(|error| format!("at {}: {}", error.path(), error.inner()))
}

/// Says which key of a push did not decode.
///
/// - none: the message is an answer to a request, or it decodes.
fn locate<M: Market>(channel: &str, text: &str) -> Option<String> {
    let message: serde_json::Value = serde_json::from_str(text).ok()?;
    if matches!(message["event"].as_str(), Some("subscribe" | "unsubscribe")) {
        return None;
    }
    M::locate(channel, text)
}

/// Decodes the recorded messages of the channel. They decoded when they were recorded, so a failure
/// now is a change of the crate.
fn who_changed<M: Market>(channel: &str) -> &'static str {
    let gate = M::protocol();
    let decodes = |line: &str| match gate.decode(&Message::text(line)) {
        Event::Data(data) => M::content(&data).is_some_and(|content| content.failures.is_empty()),
        _ => false,
    };
    if recorded::<M>(channel).into_iter().all(decodes) {
        "The recorded messages still decode, so Gate changed"
    } else {
        "A recorded message does not decode either, so the crate changed"
    }
}

fn recorded<M: Market>(channel: &str) -> Vec<&'static str> {
    let name = format!("\"channel\":\"{channel}\"");
    let lines: Vec<&str> = M::RECORDED
        .lines()
        .filter(|line| line.contains(&name))
        .collect();
    assert!(!lines.is_empty(), "no recorded message of {channel}");
    lines
}

type Messages = Arc<Mutex<Vec<Message>>>;

/// Opens sockets through `inner` and keeps every message that arrives.
struct Recording<T> {
    inner: T,
    messages: Messages,
}

impl<C: Connector> Connector for Recording<C> {
    type Socket = Recording<C::Socket>;

    async fn connect(&self, request: Request<()>) -> Result<Self::Socket, Error> {
        Ok(Recording {
            inner: self.inner.connect(request).await?,
            messages: Arc::clone(&self.messages),
        })
    }
}

impl<S: Socket> Socket for Recording<S> {
    async fn receive(&mut self) -> Result<Message, Error> {
        let message = self.inner.receive().await?;
        self.messages.lock().unwrap().push(message.clone());
        Ok(message)
    }

    fn send(&mut self, message: Message) -> impl Future<Output = Result<(), Error>> + Send {
        self.inner.send(message)
    }

    fn close(&mut self) -> impl Future<Output = Result<(), Error>> + Send {
        self.inner.close()
    }
}

/// Writes one message per line and returns the file.
fn record(messages: &[Message], file: &str) -> PathBuf {
    let directory = std::env::var_os("HFAT_CANARY_RECORD_DIR").map_or_else(
        || Path::new(env!("CARGO_TARGET_TMPDIR")).join("public-canary-ws"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join(file);
    let lines: Vec<String> = messages.iter().map(text).collect();
    std::fs::write(&file, lines.join("\n")).unwrap();
    file
}

/// Opens the connection of a market. A handshake that is refused with HTTP 5xx or 429, or that does
/// not end within `connect_timeout`, is tried again after each pause.
///
/// - error: why there is no connection, after the last try or after a failure of another kind.
async fn open<M: Market, C: Connector>(
    connector: &C,
    connect_timeout: Duration,
    pauses: [Duration; 2],
) -> Result<Connection<M::Protocol, C::Socket>, String> {
    let mut pauses = pauses.into_iter();
    let mut attempt = 1;
    loop {
        let opened = timeout(connect_timeout, Connection::open(connector, M::protocol())).await;
        let failure = match opened {
            Ok(Ok(connection)) => {
                println!("try {attempt}: connected");
                return Ok(connection);
            }
            Ok(Err(Error::HandshakeRefused { status, .. }))
                if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS =>
            {
                format!("Gate refused the handshake with HTTP {status}")
            }
            Ok(Err(error)) => return Err(error.to_string()),
            Err(_) => format!("Gate did not answer the handshake within {connect_timeout:?}"),
        };
        println!("try {attempt}: {failure}");
        let Some(pause) = pauses.next() else {
            return Err(failure);
        };
        tokio::time::sleep(pause).await;
        attempt += 1;
    }
}

/// Reads the public channels of one market over one connection, and fails on any FAILED line.
async fn run<M: Market>() {
    let subscriptions = M::subscriptions();
    for subscription in &subscriptions {
        assert_eq!(M::auth(subscription), AuthKind::Public);
    }
    let messages = Messages::default();
    let connector = Recording {
        inner: TungsteniteConnector::new().unwrap(),
        messages: Arc::clone(&messages),
    };

    let mut connection = match open::<M, _>(&connector, CONNECT_TIMEOUT, RETRY_PAUSES).await {
        Ok(connection) => connection,
        Err(failure) => panic!("no connection, so no message was checked: {failure}"),
    };
    timeout(SEND_TIMEOUT, connection.subscribe(&subscriptions))
        .await
        .expect("the subscriptions should leave in time")
        .expect("the connection should take the subscriptions");

    let mut report = Report::<M>::new();
    let end = Instant::now() + READ_TIME;
    while let Ok(event) = timeout_at(end, connection.next()).await {
        match event {
            Ok(event) => report.read(event),
            Err(error) => {
                report
                    .other_failures
                    .push(format!("the connection ended early: {error}"));
                break;
            }
        }
    }
    let _ = timeout(SEND_TIMEOUT, connection.close()).await;

    let file = record(&messages.lock().unwrap(), M::RECORD_FILE);
    println!("messages recorded in {}", file.display());
    assert!(report.print(), "see the FAILED lines above");
}

fn report_of<'a, M: Market>(lines: impl IntoIterator<Item = &'a str>) -> Report<M> {
    let gate = M::protocol();
    let mut report = Report::new();
    for line in lines {
        report.read(gate.decode(&Message::text(line)));
    }
    report
}

/// Takes one step for each handshake: a status, where `101` accepts it, or no answer.
struct Scripted(Mutex<std::collections::VecDeque<Option<u16>>>);

struct Idle;

impl Connector for Scripted {
    type Socket = Idle;

    async fn connect(&self, _: Request<()>) -> Result<Idle, Error> {
        let step = self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .expect("one try too many");
        match step {
            Some(101) => Ok(Idle),
            Some(status) => Err(Error::HandshakeRefused {
                status: StatusCode::from_u16(status).unwrap(),
                headers: Box::default(),
                body: hfat_gate::hfat_core::bytes::Bytes::new(),
            }),
            None => std::future::pending().await,
        }
    }
}

impl Socket for Idle {
    async fn receive(&mut self) -> Result<Message, Error> {
        std::future::pending().await
    }

    fn send(&mut self, _: Message) -> impl Future<Output = Result<(), Error>> + Send {
        std::future::ready(Ok(()))
    }

    fn close(&mut self) -> impl Future<Output = Result<(), Error>> + Send {
        std::future::ready(Ok(()))
    }
}

#[tokio::test]
async fn a_handshake_is_tried_again_only_for_an_edge_refusal_and_at_most_twice() {
    let cases: [(&[Option<u16>], bool); 3] = [
        (&[None, Some(502), Some(101)], true),
        (&[Some(502), Some(429), Some(503)], false),
        (&[Some(403)], false),
    ];
    for (steps, is_connected) in cases {
        let connector = Scripted(Mutex::new(steps.iter().copied().collect()));
        let pauses = [Duration::ZERO; 2];
        let opened = open::<spot::Spot, _>(&connector, Duration::from_millis(20), pauses).await;
        assert_eq!(opened.is_ok(), is_connected, "{steps:?}");
        assert_eq!(connector.0.lock().unwrap().len(), 0, "{steps:?}");
    }
}
