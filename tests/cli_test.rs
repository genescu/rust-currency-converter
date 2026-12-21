use exchange::cli::{ArgsError, Command, Request, USAGE, parse_args};

fn convert(amount: f64, from: &str, to: &str) -> Command {
    Command::Convert(Request {
        amount,
        from: from.to_string(),
        to: to.to_string(),
    })
}

#[test]
fn parses_a_valid_request_and_upper_cases_codes() {
    assert_eq!(
        parse_args(["100", "usd", "to", "dkk"]),
        Ok(convert(100.0, "USD", "DKK"))
    );
}

#[test]
fn accepts_decimal_amounts_and_upper_case_keyword() {
    assert_eq!(
        parse_args(["12.5", "EUR", "TO", "Ron"]),
        Ok(convert(12.5, "EUR", "RON"))
    );
}

#[test]
fn accepts_zero() {
    assert_eq!(
        parse_args(["0", "usd", "to", "eur"]),
        Ok(convert(0.0, "USD", "EUR"))
    );
}

#[test]
fn help_flags() {
    for flag in ["-h", "--help", "help"] {
        assert_eq!(parse_args([flag]), Ok(Command::Help));
    }
}

#[test]
fn list_flags() {
    for flag in ["-l", "--list", "list"] {
        assert_eq!(parse_args([flag]), Ok(Command::List));
    }
}

#[test]
fn accepts_crypto_codes() {
    assert_eq!(
        parse_args(["1", "btc", "to", "eur"]),
        Ok(convert(1.0, "BTC", "EUR"))
    );
    assert_eq!(
        parse_args(["100", "EUR", "to", "Xmr"]),
        Ok(convert(100.0, "EUR", "XMR"))
    );
    assert_eq!(
        parse_args(["1", "eth", "to", "btc"]),
        Ok(convert(1.0, "ETH", "BTC"))
    );
}

#[test]
fn unknown_currency_is_rejected_before_any_request() {
    assert_eq!(
        parse_args(["1", "abc", "to", "eur"]),
        Err(ArgsError::UnknownCurrency("ABC".to_string()))
    );
    assert_eq!(
        parse_args(["1", "eur", "to", "xyz"]),
        Err(ArgsError::UnknownCurrency("XYZ".to_string()))
    );
    assert_eq!(
        ArgsError::UnknownCurrency("XYZ".to_string()).to_string(),
        "Unknown currency: XYZ"
    );
}

#[test]
fn usage_mentions_crypto_and_list() {
    for text in ["BTC, ETH, XMR", "--list", "exchange 1 btc to eur"] {
        assert!(USAGE.contains(text), "{text}");
    }
}

#[test]
fn wrong_argument_count_is_a_usage_error() {
    assert_eq!(parse_args(Vec::<String>::new()), Err(ArgsError::Usage));
    assert_eq!(parse_args(["100", "usd", "dkk"]), Err(ArgsError::Usage));
    assert_eq!(
        parse_args(["100", "usd", "to", "dkk", "extra"]),
        Err(ArgsError::Usage)
    );
}

#[test]
fn missing_to_keyword_is_a_usage_error() {
    assert_eq!(
        parse_args(["100", "usd", "in", "dkk"]),
        Err(ArgsError::Usage)
    );
}

#[test]
fn rejects_bad_amounts() {
    for bad in ["abc", "-5", "NaN", "inf", ""] {
        assert_eq!(
            parse_args([bad, "usd", "to", "eur"]),
            Err(ArgsError::InvalidAmount(bad.to_string())),
            "amount {bad:?}"
        );
    }
}

#[test]
fn rejects_bad_currency_codes() {
    for bad in ["us", "usdx", "u5d", "€€€"] {
        assert_eq!(
            parse_args(["1", bad, "to", "eur"]),
            Err(ArgsError::InvalidCurrency(bad.to_string())),
            "from {bad:?}"
        );
        assert_eq!(
            parse_args(["1", "eur", "to", bad]),
            Err(ArgsError::InvalidCurrency(bad.to_string())),
            "to {bad:?}"
        );
    }
}
