//! The parts that every benchmark program shares: the recorded answers, the server on 127.0.0.1 and
//! the timing loop. It uses the standard library only, so it adds nothing to the packages of a
//! client.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A test value. The requests go to 127.0.0.1 only.
pub const API_KEY: &str = "benchmark-key-that-is-not-secret";

/// A test value. The requests go to 127.0.0.1 only.
pub const API_SECRET: &str = "benchmark-secret-that-is-a-test-value-and-opens-no-account";

/// The id in the constructed answer to an order.
pub const ORDER_ID: &str = "12345678902";

/// The number of tickers in the recorded answer.
pub const TICKERS: usize = 1036;

/// The number of levels on each side of the recorded order book.
pub const LEVELS: usize = 100;

/// The bytes of a file of `data/`.
pub fn data(name: &str) -> Vec<u8> {
    let path = format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// A server on 127.0.0.1 that answers each path from memory, over connections that stay open.
pub struct Loopback {
    pub base_url: String,
    last_request: Arc<Mutex<Vec<u8>>>,
}

fn answer(body: &[u8], status: &str) -> Vec<u8> {
    let mut bytes = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

impl Loopback {
    /// Each route is a path without its query, and the body of its answer.
    pub fn start(routes: Vec<(&'static str, Vec<u8>)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port exists");
        let address = listener.local_addr().expect("the port is bound");
        let last_request = Arc::new(Mutex::new(Vec::new()));
        let routes: Arc<Vec<(&'static str, Vec<u8>)>> = Arc::new(
            routes
                .into_iter()
                .map(|(path, body)| (path, answer(&body, "200 OK")))
                .collect(),
        );
        let record = last_request.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let routes = routes.clone();
                let record = record.clone();
                std::thread::spawn(move || serve(stream, &routes, &record));
            }
        });
        Self {
            base_url: format!("http://{address}"),
            last_request,
        }
    }

    /// With the argument `check`, prints the secret and the last request, for the check of the
    /// signature in `run.py`, and returns true. The program then times nothing.
    pub fn printed_the_check(&self) -> bool {
        let is_check = std::env::args().any(|argument| argument == "check");
        if is_check {
            let request = self
                .last_request
                .lock()
                .expect("no thread panicked with the lock");
            print!("{API_SECRET}\n{}", String::from_utf8_lossy(&request));
        }
        is_check
    }
}

fn content_length(head: &str) -> Option<usize> {
    head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name.eq_ignore_ascii_case("content-length") {
            value.trim().parse().ok()
        } else {
            None
        }
    })
}

fn serve(mut stream: TcpStream, routes: &[(&'static str, Vec<u8>)], record: &Mutex<Vec<u8>>) {
    stream.set_nodelay(true).expect("the socket is open");
    let not_found = answer(
        b"{\"label\":\"NOT_RECORDED\",\"message\":\"\"}",
        "404 Not Found",
    );
    let mut request = Vec::with_capacity(8192);
    let mut chunk = [0u8; 8192];
    loop {
        request.clear();
        let head_end = loop {
            if let Some(end) = request.windows(4).position(|four| four == b"\r\n\r\n") {
                break end + 4;
            }
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => return,
                Ok(count) => request.extend_from_slice(&chunk[..count]),
            }
        };
        let head = String::from_utf8_lossy(&request[..head_end]).into_owned();
        let length = content_length(&head).unwrap_or(0);
        while request.len() < head_end + length {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => return,
                Ok(count) => request.extend_from_slice(&chunk[..count]),
            }
        }
        let target = head.split(' ').nth(1).expect("a request line has a target");
        let path = target.split('?').next().expect("split yields one part");
        let recorded = routes.iter().find(|(route, _)| *route == path);
        if recorded.is_none() {
            eprintln!("no recorded answer: {target}");
        }
        {
            let mut record = record.lock().expect("no thread panicked with the lock");
            record.clear();
            record.extend_from_slice(&request);
        }
        if stream
            .write_all(recorded.map_or(&not_found, |(_, answer)| answer))
            .is_err()
        {
            return;
        }
    }
}

/// Runs `call` for a fixed time after a warm-up, and prints one JSON line with the median of its
/// wall time in nanoseconds. The variable `BENCH_SECONDS` sets the time, and the default is 1.
pub fn measure(client: &str, case: &str, mut call: impl FnMut()) {
    let seconds: f64 = std::env::var("BENCH_SECONDS")
        .map_or(1.0, |text| text.parse().expect("BENCH_SECONDS is a number"));
    let warm_up = Instant::now();
    while warm_up.elapsed() < Duration::from_secs_f64(seconds / 4.0) {
        call();
    }
    let mut samples: Vec<u64> = Vec::with_capacity(1 << 20);
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs_f64(seconds) {
        let one = Instant::now();
        call();
        samples.push(u64::try_from(one.elapsed().as_nanos()).expect("a call is short"));
    }
    samples.sort_unstable();
    let median = samples[(samples.len() - 1) / 2];
    println!(
        "{{\"client\":\"{client}\",\"case\":\"{case}\",\"samples\":{},\"median_nanoseconds\":{median}}}",
        samples.len()
    );
}
