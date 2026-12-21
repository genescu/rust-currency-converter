//! Crypto prices: `CoinGeckoProvider` against a local one-shot HTTP server,
//! and `MarketRateProvider` routing with in-memory sources. No internet needed.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use exchange::converter::CurrencyConverter;
use exchange::crypto::{
    CoinGeckoProvider, CryptoPriceProvider, MarketRateProvider, parse_simple_price,
};
use exchange::exchange_rate::{ApiExchangeRateProvider, ExchangeRateError, ExchangeRateProvider};

mod common;

use common::{Reply, serve_once};

const FIAT_FIXTURE: &str = include_str!("fixtures/latest_usd.json");
const PRICES: &str = include_str!("fixtures/simple_price_usd.json");

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= expected.abs() * 1e-12,
        "expected {expected}, got {actual}"
    );
}

fn coingecko(root: &str) -> CoinGeckoProvider {
    CoinGeckoProvider::new(&format!("{root}/api/v3"), Duration::from_millis(500)).unwrap()
}

// --- CoinGeckoProvider over HTTP ---

#[tokio::test]
async fn fetches_usd_prices_in_request_order() {
    let (root, request) = serve_once(Reply::Http {
        status: "200 OK",
        body: PRICES,
    })
    .await;

    let prices = coingecko(&root).usd_prices(&["XMR", "BTC"]).await.unwrap();

    assert_eq!(prices, vec![372.54, 44670.0]);
    assert_eq!(
        request.await.unwrap(),
        "GET /api/v3/simple/price?ids=monero,bitcoin&vs_currencies=usd HTTP/1.1"
    );
}

#[tokio::test]
async fn missing_coin_in_the_answer_is_rate_not_found() {
    let (root, _request) = serve_once(Reply::Http {
        status: "200 OK",
        body: "{}",
    })
    .await;

    let err = coingecko(&root).usd_prices(&["ETH"]).await.unwrap_err();

    assert!(
        matches!(err, ExchangeRateError::RateNotFound { .. }),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "no exchange rate from ETH to USD");
}

#[tokio::test]
async fn zero_price_is_invalid() {
    let (root, _request) = serve_once(Reply::Http {
        status: "200 OK",
        body: r#"{"bitcoin":{"usd":0}}"#,
    })
    .await;

    let err = coingecko(&root).usd_prices(&["BTC"]).await.unwrap_err();

    assert!(matches!(err, ExchangeRateError::InvalidRate(_)), "{err:?}");
}

#[tokio::test]
async fn rate_limit_is_reported_as_http_status() {
    let (root, _request) = serve_once(Reply::Http {
        status: "429 Too Many Requests",
        body: r#"{"status":{"error_code":429}}"#,
    })
    .await;

    let err = coingecko(&root).usd_prices(&["BTC"]).await.unwrap_err();

    assert!(matches!(err, ExchangeRateError::Status(429)), "{err:?}");
    assert_eq!(err.to_string(), "the rate service answered HTTP 429");
}

#[tokio::test]
async fn timeout_is_reported() {
    let (root, _request) = serve_once(Reply::Silence).await;

    let err = coingecko(&root).usd_prices(&["BTC"]).await.unwrap_err();

    assert_eq!(err.to_string(), "the rate service did not answer in time");
}

#[tokio::test]
async fn malformed_body_is_a_parse_error() {
    let (root, _request) = serve_once(Reply::Http {
        status: "200 OK",
        body: "<html>oops</html>",
    })
    .await;

    let err = coingecko(&root).usd_prices(&["BTC"]).await.unwrap_err();

    assert!(matches!(err, ExchangeRateError::Parse(_)), "{err:?}");
}

#[test]
fn parses_the_simple_price_fixture() {
    let prices = parse_simple_price(PRICES).unwrap();
    assert_eq!(prices["bitcoin"]["usd"], 44670.0);
    assert_eq!(prices["ethereum"]["usd"], 1469.69);
    assert_eq!(prices["monero"]["usd"], 372.54);
}

// --- MarketRateProvider routing with in-memory sources ---

/// Fiat rates from USD only; records every pair asked for.
struct UsdRates {
    rates: HashMap<&'static str, f64>,
    asked: RefCell<Vec<(String, String)>>,
}

impl UsdRates {
    fn new(rates: &[(&'static str, f64)]) -> Self {
        UsdRates {
            rates: rates.iter().copied().collect(),
            asked: RefCell::new(Vec::new()),
        }
    }
}

impl ExchangeRateProvider for UsdRates {
    async fn get_exchange_rate(&self, from: &str, to: &str) -> Result<f64, ExchangeRateError> {
        self.asked.borrow_mut().push((from.into(), to.into()));
        match (from, self.rates.get(to)) {
            ("USD", Some(&rate)) => Ok(rate),
            ("EUR", _) if to == "USD" => Ok(1.0 / self.rates["EUR"]),
            _ => Err(ExchangeRateError::RateNotFound {
                from: from.into(),
                to: to.into(),
            }),
        }
    }
}

struct FixedPrices(HashMap<&'static str, f64>);

impl CryptoPriceProvider for FixedPrices {
    async fn usd_prices(&self, codes: &[&str]) -> Result<Vec<f64>, ExchangeRateError> {
        Ok(codes.iter().map(|c| self.0[c]).collect())
    }
}

fn market() -> CurrencyConverter<MarketRateProvider<UsdRates, FixedPrices>> {
    CurrencyConverter::new(MarketRateProvider::new(
        UsdRates::new(&[("EUR", 0.936), ("DKK", 6.99)]),
        FixedPrices(
            [("BTC", 44670.0), ("ETH", 1469.69), ("XMR", 372.54)]
                .into_iter()
                .collect(),
        ),
    ))
}

#[tokio::test]
async fn fiat_pairs_go_to_the_fiat_provider() {
    let converter = market();
    assert_close(converter.convert(100.0, "USD", "EUR").await.unwrap(), 93.6);
}

#[tokio::test]
async fn crypto_to_fiat_goes_through_usd() {
    let converter = market();
    assert_close(
        converter.convert(1.0, "BTC", "EUR").await.unwrap(),
        44670.0 * 0.936,
    );
    assert_close(
        converter.convert(2.0, "XMR", "DKK").await.unwrap(),
        2.0 * 372.54 * 6.99,
    );
}

#[tokio::test]
async fn crypto_to_usd_needs_no_fiat_rate() {
    let converter = market();
    assert_close(converter.convert(1.0, "ETH", "USD").await.unwrap(), 1469.69);
    assert!(converter.rate_provider.fiat.asked.borrow().is_empty());
}

#[tokio::test]
async fn fiat_to_crypto_goes_through_usd() {
    let converter = market();
    assert_close(
        converter.convert(100.0, "EUR", "XMR").await.unwrap(),
        100.0 / 0.936 / 372.54,
    );
    assert_close(converter.convert(44670.0, "USD", "BTC").await.unwrap(), 1.0);
}

#[tokio::test]
async fn crypto_to_crypto_uses_the_price_ratio() {
    let converter = market();
    assert_close(
        converter.convert(1.0, "ETH", "BTC").await.unwrap(),
        1469.69 / 44670.0,
    );
    assert!(converter.rate_provider.fiat.asked.borrow().is_empty());
}

#[tokio::test]
async fn fiat_error_is_passed_on() {
    let converter = market();
    let err = converter.convert(1.0, "BTC", "RON").await.unwrap_err();
    assert_eq!(err.to_string(), "no exchange rate from USD to RON");
}

// --- Both real providers against local servers ---

#[tokio::test]
async fn btc_to_eur_end_to_end() {
    let (fiat_root, fiat_request) = serve_once(Reply::Http {
        status: "200 OK",
        body: FIAT_FIXTURE,
    })
    .await;
    let (crypto_root, crypto_request) = serve_once(Reply::Http {
        status: "200 OK",
        body: PRICES,
    })
    .await;
    let cache = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cache-crypto-e2e");
    let _ = std::fs::remove_dir_all(&cache);
    let fiat = ApiExchangeRateProvider::new(
        &format!("{fiat_root}/v4"),
        Duration::from_millis(500),
        Some(cache),
    )
    .unwrap();
    let converter = CurrencyConverter::new(MarketRateProvider::new(fiat, coingecko(&crypto_root)));

    let result = converter.convert(1.0, "BTC", "EUR").await.unwrap();

    assert_close(result, 44670.0 * 0.936);
    assert_eq!(
        crypto_request.await.unwrap(),
        "GET /api/v3/simple/price?ids=bitcoin&vs_currencies=usd HTTP/1.1"
    );
    assert_eq!(fiat_request.await.unwrap(), "GET /v4/latest/USD HTTP/1.1");
}
