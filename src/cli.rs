//! Command-line argument parsing.

use std::ffi::OsString;
use std::fmt;

use crate::currency;

/// Usage text printed for `--help` and for malformed arguments.
pub const USAGE: &str = "\
Usage: exchange <amount> <from_currency> to <to_currency>
       exchange --list
       exchange --help

  <amount>          non-negative number, e.g. 100 or 12.50
  <from_currency>   fiat code such as USD or EUR, or BTC, ETH, XMR
                    (case does not matter)
  <to_currency>     the same kinds of code

Options:
  -l, --list        show all supported currency codes
  -h, --help        show this text

Examples:
  exchange 100 usd to dkk
  exchange 1 btc to eur
  exchange 0.5 eth to xmr";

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
    List,
}

/// Why the command line could not be parsed.
#[derive(Debug, Clone, PartialEq)]
pub enum ArgsError {
    /// Wrong number of arguments or missing `to` keyword.
    Usage,
    InvalidAmount(String),
    InvalidCurrency(String),
    /// A well-formed code that is neither a known fiat nor a supported crypto.
    UnknownCurrency(String),
    /// An argument that is not valid UTF-8 text (shown with replacement characters).
    NotText(String),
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
            ArgsError::UnknownCurrency(c) => write!(f, "Unknown currency: {c}"),
            ArgsError::NotText(a) => write!(f, "argument '{a}' is not valid text (UTF-8)"),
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
        [flag] if matches!(*flag, "-l" | "--list" | "list") => Ok(Command::List),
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

/// Parses the raw process arguments (`std::env::args_os()` without the program
/// name). Unlike `std::env::args()`, an argument that is not valid UTF-8 gives
/// an error instead of a panic.
pub fn parse_os_args<I>(args: I) -> Result<Command, ArgsError>
where
    I: IntoIterator<Item = OsString>,
{
    let args = args
        .into_iter()
        .map(|arg| {
            arg.into_string()
                .map_err(|raw| ArgsError::NotText(raw.to_string_lossy().into_owned()))
        })
        .collect::<Result<Vec<String>, ArgsError>>()?;

    parse_args(args)
}

/// Parses an amount; rejects negative, NaN and infinite values.
pub fn parse_amount(s: &str) -> Result<f64, ArgsError> {
    match s.trim().parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
        _ => Err(ArgsError::InvalidAmount(s.to_string())),
    }
}

/// Validates a 3-letter currency code and returns it in upper case.
///
/// A well-formed code that the converter does not support is rejected
/// here, before any request is made.
pub fn parse_currency(s: &str) -> Result<String, ArgsError> {
    let code = s.trim();
    if code.len() != 3 || !code.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err(ArgsError::InvalidCurrency(s.to_string()));
    }
    let code = code.to_ascii_uppercase();
    if currency::is_supported(&code) {
        Ok(code)
    } else {
        Err(ArgsError::UnknownCurrency(code))
    }
}
