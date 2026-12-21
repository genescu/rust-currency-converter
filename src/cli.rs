//! Command-line argument parsing.

use std::fmt;

/// Usage text printed for `--help` and for malformed arguments.
pub const USAGE: &str = "\
Usage: exchange <amount> <from_currency> to <to_currency>

  <amount>          non-negative number, e.g. 100 or 12.50
  <from_currency>   ISO 4217 code, e.g. usd, EUR (case does not matter)
  <to_currency>     ISO 4217 code

Example: exchange 100 usd to dkk";

/// A parsed conversion request.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub amount: f64,
    pub from: String,
    pub to: String,
}

/// What the command line asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Convert(Request),
    Help,
}

/// Why the command line could not be parsed.
#[derive(Debug, Clone, PartialEq)]
pub enum ArgsError {
    /// Wrong number of arguments or missing `to` keyword.
    Usage,
    InvalidAmount(String),
    InvalidCurrency(String),
}

impl fmt::Display for ArgsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArgsError::Usage => write!(f, "wrong arguments"),
            ArgsError::InvalidAmount(a) => {
                write!(f, "invalid amount '{a}': expected a non-negative number")
            }
            ArgsError::InvalidCurrency(c) => {
                write!(
                    f,
                    "invalid currency '{c}': expected a 3-letter code such as USD"
                )
            }
        }
    }
}

impl std::error::Error for ArgsError {}

/// Parses the arguments after the program name.
pub fn parse_args<I, S>(args: I) -> Result<Command, ArgsError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<S> = args.into_iter().collect();
    let args: Vec<&str> = args.iter().map(AsRef::as_ref).collect();

    match args.as_slice() {
        [flag] if matches!(*flag, "-h" | "--help" | "help") => Ok(Command::Help),
        [amount, from, keyword, to] if keyword.eq_ignore_ascii_case("to") => {
            Ok(Command::Convert(Request {
                amount: parse_amount(amount)?,
                from: parse_currency(from)?,
                to: parse_currency(to)?,
            }))
        }
        _ => Err(ArgsError::Usage),
    }
}

/// Parses an amount; rejects negative, NaN and infinite values.
pub fn parse_amount(s: &str) -> Result<f64, ArgsError> {
    match s.trim().parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
        _ => Err(ArgsError::InvalidAmount(s.to_string())),
    }
}

/// Validates a 3-letter currency code and returns it in upper case.
pub fn parse_currency(s: &str) -> Result<String, ArgsError> {
    let code = s.trim();
    if code.len() == 3 && code.bytes().all(|b| b.is_ascii_alphabetic()) {
        Ok(code.to_ascii_uppercase())
    } else {
        Err(ArgsError::InvalidCurrency(s.to_string()))
    }
}
