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
A compact example of a library-plus-binary crate: typed errors, timeouts, an offline cache and tests without network.

```console
$ exchange 100 usd to dkk
100.00 USD = 699.00 DKK

$ exchange 100 usd to eur        # service down, cached rates exist
warning: the rate service did not answer in time; using cached rates from 2026-12-21
100.00 USD = 93.60 EUR
```

Rates come from [exchangerate-api.com](https://www.exchangerate-api.com/) (free endpoint, no key, updated daily); the
numbers above are from 21 December 2026. Rates are for information, not for trading; see the provider's
[terms](https://www.exchangerate-api.com/terms).

---

## What it does

- **Any currency the API knows** — the 160+ ISO 4217 codes, case-insensitive.
- **Input validation** — non-negative finite amounts, 3-letter codes, a usage message for anything else.
- **Timeouts** — 10 s per request (5 s to connect) instead of hanging.
- **Offline fallback** — the last good rates per base currency are cached; on timeout, connection error, HTTP 429 or
  5xx the cache is used and a warning goes to stderr. An unknown currency (HTTP 404) is reported, never masked.
- **Script-friendly exit codes** — `0` success, `1` conversion failed, `2` wrong arguments.

---

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Language | Rust 1.100.1, edition 2024 (pinned in `rust-toolchain.toml`, with clippy and rustfmt) |
| Async runtime | tokio `1.54.2` (single-threaded runtime) |
| HTTP client | reqwest `0.13.5` with rustls (no OpenSSL) |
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
│   ├── converter.rs             # Conversion on top of any rate provider (trait)
│   └── exchange_rate.rs         # HTTP client, response model, errors, cache
└── tests/
    ├── cli_test.rs              # Argument parsing and validation
    ├── converter_test.rs        # Conversion math with an in-memory rate provider
    ├── api_parsing_test.rs      # A real, trimmed API response and rate lookup
    ├── provider_test.rs         # HTTP client against a local one-shot server
    └── fixtures/                # The API response used by the tests
```

---

## Requirements

- [rustup](https://rustup.rs/) — it reads `rust-toolchain.toml` and installs Rust 1.100.1 with clippy and rustfmt on
  first use
- Network access to `api.exchangerate-api.com` for live rates (the tests need no network)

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

Usage: `exchange <amount> <from_currency> to <to_currency>`.

The cache lives in `$XDG_CACHE_HOME/currency-exchange/` (default `~/.cache/currency-exchange/`), one
`rates-<BASE>.json` per base currency; deleting it is always safe.

---

## Development Commands

| Command | Purpose |
|---------|---------|
| `cargo build` | Debug build |
| `cargo build --release --locked` | Optimized, stripped binary in `target/release/exchange` |
| `cargo run -- --help` | Show the usage text |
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
cargo test --locked          # 28 tests, all offline
```

| Test file | Tests | Covers |
|-----------|-------|--------|
| `tests/cli_test.rs` | 8 | Argument parsing and validation |
| `tests/converter_test.rs` | 5 | Conversion math with an in-memory rate provider |
| `tests/api_parsing_test.rs` | 7 | A real, trimmed API response in `tests/fixtures/` and rate lookup |
| `tests/provider_test.rs` | 8 | HTTP client against a local one-shot server: 404/500/503, timeouts, bad bodies, cache fallback |

---

## License

MIT — see [LICENSE](LICENSE).
