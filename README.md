# rust-currency-converter

[![CI](https://github.com/genescu/rust-currency-converter/actions/workflows/ci.yml/badge.svg)](https://github.com/genescu/rust-currency-converter/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.100.1-000000?logo=rust&logoColor=white)
![Edition](https://img.shields.io/badge/Edition-2024-B7410E?logo=rust&logoColor=white)
![tokio](https://img.shields.io/badge/tokio-1.54-463F35)
![reqwest](https://img.shields.io/badge/reqwest-0.13%20rustls-2E7D32)
![License](https://img.shields.io/badge/License-MIT-green)

---

## Overview

A currency converter for the command line, written in async Rust, that keeps working when the rate service does not.
It converts between 166 fiat currencies and Bitcoin, Ethereum and Monero.
A compact example of a library-plus-binary crate: typed errors, timeouts, an offline cache and tests without network.

```console
$ exchange 100 usd to dkk
100.00 USD = 699.00 DKK

$ exchange 1 btc to eur
1.00 BTC = 41990.83 EUR

$ exchange 100 eur to xmr
100.00 EUR = 0.28599852 XMR

$ exchange 1 eth to btc
1.00 ETH = 0.03288128 BTC

$ exchange 1 abc to eur
error: Unknown currency: ABC
Run `exchange --list` to see the supported codes.

$ exchange 100 usd to eur        # service down, cached rates exist
warning: the rate service did not answer in time; using cached rates from 2026-12-21
100.00 USD = 93.60 EUR
```

Fiat rates come from [exchangerate-api.com](https://www.exchangerate-api.com/) (free endpoint, no key, updated daily),
crypto prices from the [CoinGecko](https://www.coingecko.com/) simple-price API (public endpoint, no key); the numbers
above are from 21 December 2026. Rates are for information, not for trading; see the providers' terms
([exchangerate-api.com](https://www.exchangerate-api.com/terms), [CoinGecko](https://www.coingecko.com/en/terms)).

---

## What it does

- **166 fiat currencies** — the ISO 4217 codes the rate API serves, case-insensitive.
- **Bitcoin, Ethereum, Monero** — `BTC`, `ETH`, `XMR`, in any direction: crypto to fiat, fiat to crypto, crypto to
  crypto. Crypto prices are taken in US dollars and crossed with the fiat rates, so every fiat currency works; the
  result can differ by a fraction of a percent from a price quoted directly in that currency.
- **Clear errors for unknown codes** — `Unknown currency: XYZ` before any request is made; `exchange --list` shows the
  supported codes.
- **Readable amounts** — two decimals for fiat, up to eight for crypto (one satoshi is 0.00000001 BTC).
- **Input validation** — non-negative finite amounts, 3-letter codes, a usage message for anything else.
- **Timeouts** — 10 s per request (5 s to connect) instead of hanging.
- **Offline fallback** — the last good rates per base currency are cached; on timeout, connection error, HTTP 429 or
  5xx the cache is used and a warning goes to stderr. An error such as HTTP 404 is reported, never masked. Crypto
  prices are not cached: they are fetched fresh on every crypto conversion.
- **Script-friendly exit codes** — `0` success, `1` conversion failed, `2` wrong arguments or unknown currency.

---

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Language | Rust 1.100.1, edition 2024 (pinned in `rust-toolchain.toml`, with clippy and rustfmt) |
| Async runtime | tokio `1.54.2` (single-threaded runtime) |
| HTTP client | reqwest `0.13.5` with rustls (no OpenSSL) |
| Rate sources | exchangerate-api.com `v4/latest` (fiat), CoinGecko `v3/simple/price` (crypto) |
| Serialization | serde `1.0.230`, serde_json `1.0.157` |
| Test tooling | `cargo test`; tokio `net` / `io-util` / `time` for a local test server |
| Code quality | rustfmt, clippy |
| CI | GitHub Actions: fmt, clippy, tests, release build |

---

## Architecture

```
rust-currency-converter/
├── .github/workflows/ci.yml     # CI: fmt, clippy, tests, release build (--locked)
├── Cargo.toml                   # Crate "exchange", dependencies, release profile
├── Cargo.lock                   # Locked dependency versions
├── rust-toolchain.toml          # Pinned toolchain 1.100.1
├── src/
│   ├── main.rs                  # Binary: parsing, provider and output wired together
│   ├── lib.rs                   # Library root
│   ├── cli.rs                   # Argument parsing and validation
│   ├── currency.rs              # Supported fiat and crypto codes, amount formatting, --list text
│   ├── converter.rs             # Conversion on top of any rate provider (trait)
│   ├── exchange_rate.rs         # Fiat: HTTP client, response model, errors, cache
│   └── crypto.rs                # Crypto: CoinGecko client, routing of each pair to its source
└── tests/
    ├── cli_test.rs              # Argument parsing and validation
    ├── currency_test.rs         # Code lists, formatting, --list text
    ├── converter_test.rs        # Conversion math with an in-memory rate provider
    ├── api_parsing_test.rs      # A real, trimmed API response and rate lookup
    ├── provider_test.rs         # Fiat HTTP client against a local one-shot server
    ├── crypto_test.rs           # CoinGecko client against a local server, pair routing
    ├── binary_test.rs           # The built binary: exit codes, --list, unknown codes
    ├── common/mod.rs            # The local one-shot HTTP server used by the tests
    └── fixtures/                # The API responses used by the tests
```

---

## Requirements

- [rustup](https://rustup.rs/) — it reads `rust-toolchain.toml` and installs Rust 1.100.1 with clippy and rustfmt on
  first use
- Network access to `api.exchangerate-api.com` and `api.coingecko.com` for live rates (the tests need no network)

---

## Installation

### 1. Clone the repository

```bash
git clone https://github.com/genescu/rust-currency-converter.git
cd rust-currency-converter
```

### 2. Build and run

```bash
cargo run --release -- 100 usd to eur
```

### 3. Or install the binary

```bash
cargo install --path .          # puts `exchange` in ~/.cargo/bin
exchange --help
```

Usage:

```console
exchange <amount> <from_currency> to <to_currency>   # e.g. exchange 1 btc to eur
exchange --list                                      # all supported codes
exchange --help                                      # usage text
```

Exit codes: `0` success, `1` conversion failed (network, service error), `2` wrong arguments or unknown currency.

The cache lives in `$XDG_CACHE_HOME/currency-exchange/` (default `~/.cache/currency-exchange/`), one
`rates-<BASE>.json` per base currency; deleting it is always safe.

---

## Development Commands

| Command | Purpose |
|---------|---------|
| `cargo build` | Debug build |
| `cargo build --release --locked` | Optimized, stripped binary in `target/release/exchange` |
| `cargo run -- --help` | Show the usage text |
| `cargo run -- --list` | Show the supported currency codes |
| `cargo test` | Run all tests |
| `cargo fmt` | Format the code |
| `cargo clippy --all-targets -- -D warnings` | Lint, warnings as errors |

---

## Code Quality

```bash
cargo fmt --check                                     # rustfmt: no changes needed
cargo clippy --all-targets --locked -- -D warnings    # clippy: no warnings
```

GitHub Actions runs the same commands, the tests and a release build on every push to `main` and every pull request.

---

## Testing

```bash
cargo test --locked          # 60 tests, all offline
```

| Test file | Tests | Covers |
|-----------|-------|--------|
| `tests/cli_test.rs` | 14 | Argument parsing and validation, crypto codes, unknown codes, `--list`, arguments that are not UTF-8 |
| `tests/currency_test.rs` | 6 | Supported codes, CoinGecko ids, amount formatting, `--list` text |
| `tests/converter_test.rs` | 5 | Conversion math with an in-memory rate provider |
| `tests/api_parsing_test.rs` | 7 | A real, trimmed API response in `tests/fixtures/` and rate lookup |
| `tests/provider_test.rs` | 8 | Fiat HTTP client against a local one-shot server: 404/500/503, timeouts, bad bodies, cache fallback |
| `tests/crypto_test.rs` | 14 | CoinGecko client against a local server (request URL, 429, timeout, bad bodies), routing of every pair kind, an end-to-end BTC to EUR run against two local servers |
| `tests/binary_test.rs` | 6 | The built binary: `Unknown currency` message and exit code 2, `--list`, `--help`, exit codes, non-UTF-8 arguments, a closed output pipe |

---

## License

MIT — see [LICENSE](LICENSE).
