use exchange::exchange_rate::{ExchangeRateError, ExchangeRates};

/// Real response of `GET https://api.exchangerate-api.com/v4/latest/USD`
/// (21.12.2026), trimmed to a few currencies.
const FIXTURE: &str = include_str!("fixtures/latest_usd.json");

#[test]
fn parses_the_api_response() {
    let rates = ExchangeRates::from_json(FIXTURE).unwrap();
    assert_eq!(rates.base, "USD");
    assert_eq!(rates.date.as_deref(), Some("2026-12-21"));
    assert_eq!(rates.rates.len(), 7);
    assert_eq!(rates.rates["EUR"], 0.936);
    assert_eq!(rates.rates["RON"], 5.0, "integer rates must parse as f64");
}

#[test]
fn looks_up_a_rate_for_the_base_currency() {
    let rates = ExchangeRates::from_json(FIXTURE).unwrap();
    assert_eq!(rates.rate("USD", "DKK").unwrap(), 6.99);
    assert_eq!(rates.rate("usd", "USD").unwrap(), 1.0);
}

#[test]
fn rejects_a_lookup_for_another_base() {
    let rates = ExchangeRates::from_json(FIXTURE).unwrap();
    let err = rates.rate("EUR", "DKK").unwrap_err();
    assert!(
        matches!(err, ExchangeRateError::BaseMismatch { .. }),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "rates are based on USD, not EUR");
}

#[test]
fn reports_a_missing_currency() {
    let rates = ExchangeRates::from_json(FIXTURE).unwrap();
    assert!(matches!(
        rates.rate("USD", "XYZ"),
        Err(ExchangeRateError::RateNotFound { .. })
    ));
}

#[test]
fn rejects_zero_or_negative_rates() {
    let rates = ExchangeRates::from_json(r#"{"base":"USD","rates":{"AAA":0,"BBB":-1}}"#).unwrap();
    assert!(matches!(
        rates.rate("USD", "AAA"),
        Err(ExchangeRateError::InvalidRate(_))
    ));
    assert!(matches!(
        rates.rate("USD", "BBB"),
        Err(ExchangeRateError::InvalidRate(_))
    ));
}

#[test]
fn date_is_optional() {
    let rates = ExchangeRates::from_json(r#"{"base":"EUR","rates":{"USD":1.07}}"#).unwrap();
    assert_eq!(rates.date, None);
}

#[test]
fn malformed_or_incomplete_json_is_a_parse_error() {
    for bad in [
        "",
        "<html>Service unavailable</html>",
        r#"{"result":"error","error-type":"unsupported-code"}"#,
        r#"{"base":"USD","rates":{"EUR":"0.9"}}"#,
    ] {
        assert!(
            matches!(
                ExchangeRates::from_json(bad),
                Err(ExchangeRateError::Parse(_))
            ),
            "input {bad:?}"
        );
    }
}
