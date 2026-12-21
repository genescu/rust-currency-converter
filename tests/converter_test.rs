use std::cell::Cell;
use std::collections::HashMap;

use exchange::converter::{CurrencyConverter, convert_amount};
use exchange::exchange_rate::{ExchangeRateError, ExchangeRateProvider};

/// In-memory provider with fixed rates; counts how often it is asked.
struct FixedRates {
    rates: HashMap<(&'static str, &'static str), f64>,
    calls: Cell<u32>,
}

impl FixedRates {
    fn new(rates: &[(&'static str, &'static str, f64)]) -> Self {
        FixedRates {
            rates: rates.iter().map(|&(f, t, r)| ((f, t), r)).collect(),
            calls: Cell::new(0),
        }
    }
}

impl ExchangeRateProvider for FixedRates {
    async fn get_exchange_rate(&self, from: &str, to: &str) -> Result<f64, ExchangeRateError> {
        self.calls.set(self.calls.get() + 1);
        self.rates
            .iter()
            .find(|((f, t), _)| *f == from && *t == to)
            .map(|(_, &rate)| rate)
            .ok_or_else(|| ExchangeRateError::RateNotFound {
                from: from.to_string(),
                to: to.to_string(),
            })
    }
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn convert_amount_multiplies_by_rate() {
    assert_close(convert_amount(100.0, 6.99), 699.0);
    assert_close(convert_amount(0.0, 6.99), 0.0);
    assert_close(convert_amount(2.5, 0.936), 2.34);
}

#[tokio::test]
async fn converts_with_the_provider_rate() {
    let converter = CurrencyConverter::new(FixedRates::new(&[("USD", "EUR", 0.936)]));
    assert_close(converter.convert(100.0, "USD", "EUR").await.unwrap(), 93.6);
}

#[tokio::test]
async fn zero_amount_converts_to_zero() {
    let converter = CurrencyConverter::new(FixedRates::new(&[("USD", "EUR", 0.936)]));
    assert_close(converter.convert(0.0, "USD", "EUR").await.unwrap(), 0.0);
}

#[tokio::test]
async fn same_currency_needs_no_rate() {
    let converter = CurrencyConverter::new(FixedRates::new(&[]));
    assert_close(converter.convert(42.0, "EUR", "EUR").await.unwrap(), 42.0);
    assert_eq!(converter.rate_provider.calls.get(), 0);
}

#[tokio::test]
async fn unknown_pair_is_an_error() {
    let converter = CurrencyConverter::new(FixedRates::new(&[("USD", "EUR", 0.936)]));
    let err = converter.convert(1.0, "USD", "XYZ").await.unwrap_err();
    assert!(
        matches!(err, ExchangeRateError::RateNotFound { .. }),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "no exchange rate from USD to XYZ");
}
