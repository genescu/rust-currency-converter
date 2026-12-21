# exchange: currency converter for the command line

[![CI](https://github.com/genescu/currency-exchange/actions/workflows/ci.yml/badge.svg)](https://github.com/genescu/currency-exchange/actions/workflows/ci.yml)

`exchange` converts an amount between two currencies with the current rates from
[exchangerate-api.com](https://www.exchangerate-api.com/). It is a small, complete Rust
program: an async HTTP client with timeouts, typed errors, an offline cache and a test
suite that needs no internet.

```console
$ exchange 100 usd to dkk
100.00 USD = 699.00 DKK
```

## Why

Converting a price should take one command, not a browser tab. The project is also a
compact example of idiomatic Rust: a library with a thin binary on top, a trait for the rate source so
the conversion logic can be tested without the network, and careful error handling
for the slow or unreachable service.

## Features

- Converts any amount between the 160+ currencies the API knows (ISO 4217 codes,
  case-insensitive).
- Validates input: non-negative finite amounts, 3-letter currency codes, a clear usage
  message for anything else.
- Times out after 10 seconds (5 seconds to connect) instead of hanging.
- Keeps the last good rates per base currency in a cache. If the service is
  unreachable, times out or fails on its side (HTTP 429 or 5xx), it uses the cached
  rates and says so on stderr. An unknown currency (HTTP 404) is reported, not hidden
  by the cache.
- Converting a currency into itself works offline.
- Exit codes: `0` success, `1` conversion failed, `2` wrong arguments.

## Stack

| Part | Version |
| --- | --- |
| Rust | edition 2024, toolchain 1.100.1 (pinned in `rust-toolchain.toml`) |
| [tokio](https://tokio.rs/) | 1.54 (single-threaded runtime) |
| [reqwest](https://docs.rs/reqwest) | 0.13 with rustls (no OpenSSL needed) |
| [serde](https://serde.rs/) / serde_json | 1.0 |
| Rate source | `https://api.exchangerate-api.com/v4/latest/<BASE>` (free, no API key) |

## Install

You need Rust. [rustup](https://rustup.rs/) reads `rust-toolchain.toml` and installs
the pinned toolchain with clippy and rustfmt on first use.

```bash
git clone https://github.com/genescu/currency-exchange.git
cd currency-exchange
cargo install --path .        # puts `exchange` into ~/.cargo/bin
```

Or build without installing; the binary lands in `target/release/exchange`:

```bash
cargo build --release
./target/release/exchange 100 usd to eur
```

## Usage

```text
exchange <amount> <from_currency> to <to_currency>
exchange --help
```

Examples:

```console
$ exchange 1250 usd to ron
1250.00 USD = 6250.00 RON

$ exchange 19.99 USD to gbp
19.99 USD = 15.63 GBP

$ exchange 100 usd to xyz
error: no exchange rate from USD to XYZ

$ exchange 100 usd dkk
error: wrong arguments

Usage: exchange <amount> <from_currency> to <to_currency>
...
```

The results above use the rates of 21 December 2026; yours depend on the day's rates.

When the service cannot be reached but a cached copy exists:

```console
$ exchange 100 usd to eur
warning: the rate service did not answer in time; using cached rates from 2026-12-21
100.00 USD = 93.60 EUR
```

### Cache

The cache lives in `$XDG_CACHE_HOME/currency-exchange/`, or in
`~/.cache/currency-exchange/` when `XDG_CACHE_HOME` is not set, with one file per base
currency (`rates-USD.json`, ...). It is written after every successful request. Delete
the folder at any time; it is only a fallback.

## Run the checks

```bash
cargo test                                      # all tests, offline
cargo clippy --all-targets -- -D warnings       # lints, warnings are errors
cargo fmt --check                               # formatting
```

The tests never call the real API:

- `tests/cli_test.rs`: argument parsing and validation.
- `tests/converter_test.rs`: conversion math with an in-memory rate provider.
- `tests/api_parsing_test.rs`: parsing a real, trimmed API response
  (`tests/fixtures/latest_usd.json`) and rate lookup rules.
- `tests/provider_test.rs`: the HTTP provider against a local one-shot server:
  success, HTTP 404/500/503, timeouts, malformed bodies and the cache fallback.

GitHub Actions runs format, clippy, tests and a release build on every push and pull
request (`.github/workflows/ci.yml`).

## Project structure

```text
.
├── Cargo.toml                 package and dependencies
├── Cargo.lock                 exact dependency versions
├── rust-toolchain.toml        pinned Rust toolchain
├── src/
│   ├── main.rs                binary: wires parsing, provider and output together
│   ├── lib.rs                 library root
│   ├── cli.rs                 argument parsing and validation
│   ├── converter.rs           conversion on top of any rate provider
│   └── exchange_rate.rs       API client, response model, errors, cache
├── tests/                     integration tests and the API fixture
└── .github/workflows/ci.yml   continuous integration
```

## Data source

Rates come from the free, key-less endpoint of exchangerate-api.com, updated once a
day; see their [terms](https://www.exchangerate-api.com/terms). The rates are for
information, not for trading.
