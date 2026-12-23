use std::io::{ErrorKind, Write};
use std::process::ExitCode;

use exchange::cli::{self, ArgsError, Command, USAGE};
use exchange::converter::CurrencyConverter;
use exchange::crypto::{CoinGeckoProvider, DEFAULT_CRYPTO_API_URL, MarketRateProvider};
use exchange::currency::{format_amount, list_text};
use exchange::exchange_rate::{
    ApiExchangeRateProvider, DEFAULT_API_URL, DEFAULT_TIMEOUT, default_cache_dir,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let request = match cli::parse_os_args(std::env::args_os().skip(1)) {
        Ok(Command::Convert(request)) => request,
        Ok(Command::Help) => return print_out(&format!("{USAGE}\n")),
        Ok(Command::List) => return print_out(&list_text()),
        Err(err @ ArgsError::UnknownCurrency(_)) => {
            eprintln!("error: {err}\nRun `exchange --list` to see the supported codes.");
            return ExitCode::from(2);
        }
        Err(err) => {
            eprintln!("error: {err}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let fiat =
        match ApiExchangeRateProvider::new(DEFAULT_API_URL, DEFAULT_TIMEOUT, default_cache_dir()) {
            Ok(provider) => provider,
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::FAILURE;
            }
        };
    let crypto = match CoinGeckoProvider::new(DEFAULT_CRYPTO_API_URL, DEFAULT_TIMEOUT) {
        Ok(provider) => provider,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let converter = CurrencyConverter::new(MarketRateProvider::new(fiat, crypto));

    match converter
        .convert(request.amount, &request.from, &request.to)
        .await
    {
        Ok(result) => print_out(&format!(
            "{} {} = {} {}\n",
            format_amount(request.amount, &request.from),
            request.from,
            format_amount(result, &request.to),
            request.to
        )),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the result to stdout. Unlike `println!`, a reader that has already gone away
/// (`exchange --list | head -1`) ends the program quietly instead of with a panic.
fn print_out(text: &str) -> ExitCode {
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: cannot write the result: {err}");
            ExitCode::FAILURE
        }
    }
}
