# Speed of three Rust clients of Gate

These programs time the three calls of the section "Speed" in the [README](../README.md) of `hfat-gate`, through `hfat-gate`, `gateio-rs` 0.1.0 and `ccxt` 4.5.98.

## Run it

You need Rust, Python 3.9 or newer, and a C compiler for the TLS library. From the root of the repository:

```sh
python3 benchmarks/run.py
```

The first run downloads the packages from crates.io and builds every client with fat LTO, which takes several minutes. Then the script checks the signature of the order that each client sends, runs each program six times in turn, and prints the medians with their quartiles. `--rounds` and `--seconds` change the length of a run.

## What it measures

Each program starts an HTTP server on 127.0.0.1, and its client sends every request there. Nothing is sent to Gate. The API key and the secret are test values that open no account.

| Case | The call |
|---|---|
| `futures_tickers` | Read all USDT futures tickers. `gateio-rs` has no futures. |
| `spot_order_book` | Read 100 levels a side of `BTC_USDT`. |
| `spot_order` | Build, sign and send a limit order, and read the answer. |

- **The clients do different work.** `hfat-gate` returns structs with `Decimal`, `ccxt` returns structs with `f64`, and `gateio-rs` returns the JSON text. The row `gateio-rs + serde_json::Value` adds an untyped parse of that text.
- **The way to Gate is not in the figures.** One call runs at a time, over an open connection and without TLS.
- **`ccxt` runs without its rate limiter**, because the waits would hide the time of the library. It loads its markets before the timing starts.
- **Each client is built on its own**, so no client gets a feature that another one asks for.
- **Compare the clients within one run.** The figures move with the machine and its load. The versions of the other clients are fixed, and the versions of their dependencies are those that cargo picks on the day of the build.

## The data

`data/` holds public market data, recorded from `https://api.gateio.ws/api/v4` on 2026-12-22 and unchanged. Two files are constructed: `spot_order.json` is test data in the shape of an order answer, and `account_detail.json` answers a request that `ccxt` makes while it loads its markets. `ccxt` also asks for the option contracts, and gets an empty list.
