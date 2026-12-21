use exchange::cli::{ArgsError, Command, Request, parse_args};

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
