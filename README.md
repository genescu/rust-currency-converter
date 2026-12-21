# rust-currency-converter

[![CI](https://github.com/genescu/rust-currency-converter/actions/workflows/ci.yml/badge.svg)](https://github.com/genescu/rust-currency-converter/actions/workflows/ci.yml)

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
numbers above are from 21 December 2026.

## Features

- Any of the 160+ ISO 4217 currencies the API knows, case-insensitive.
- Input validation: non-negative finite amounts, 3-letter codes, a usage message for anything else.
- 10 s request timeout (5 s to connect) instead of hanging.
- Offline fallback: the last good rates per base currency are cached; on timeout, connection error, HTTP 429 or 5xx
  the cache is used and a warning goes to stderr. An unknown currency (HTTP 404) is reported, never masked.
- Exit codes: `0` success, `1` conversion failed, `2` wrong arguments.

## Stack

Rust 1.100.1, edition 2024 (pinned in `rust-toolchain.toml`) · tokio 1.54 (single-threaded runtime) ·
reqwest 0.13 with rustls (no OpenSSL) · serde / serde_json 1.0

## Quick start

Needs [rustup](https://rustup.rs/); it installs the pinned toolchain with clippy and rustfmt on first use.

```bash
git clone https://github.com/genescu/rust-currency-converter.git
cd rust-currency-converter
cargo run --release -- 100 usd to eur     # or: cargo install --path .  (puts `exchange` in ~/.cargo/bin)
```

```text
exchange <amount> <from_currency> to <to_currency>
exchange --help
```

The cache lives in `$XDG_CACHE_HOME/currency-exchange/` (default `~/.cache/currency-exchange/`), one
`rates-<BASE>.json` per base currency; deleting it is always safe.

## Tests and quality

```bash
cargo test                                   # 28 tests, all offline
cargo clippy --all-targets -- -D warnings    # no warnings
cargo fmt --check
```

| Test file | Covers |
|---|---|
| `tests/cli_test.rs` | argument parsing and validation (8) |
| `tests/converter_test.rs` | conversion math with an in-memory rate provider (5) |
| `tests/api_parsing_test.rs` | a real, trimmed API response in `tests/fixtures/` and rate lookup (7) |
| `tests/provider_test.rs` | the HTTP client against a local one-shot server: 404/500/503, timeouts, bad bodies, cache fallback (8) |

GitHub Actions runs fmt, clippy, the tests and a release build on every push and pull request.

## Project structure

```text
src/
├── main.rs            binary: parsing, provider and output wired together
├── lib.rs             library root
├── cli.rs             argument parsing and validation
├── converter.rs       conversion on top of any rate provider (trait)
└── exchange_rate.rs   HTTP client, response model, errors, cache
tests/                 integration tests and the API fixture
.github/workflows/     CI
```

## Next steps

- A `--json` output mode for scripts.
- Pluggable rate sources (e.g. the ECB daily reference rates) behind the existing provider trait.

Rates are for information, not for trading; see the provider's [terms](https://www.exchangerate-api.com/terms).

## License

MIT — see [LICENSE](LICENSE).
