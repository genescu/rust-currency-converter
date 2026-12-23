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
        Ok(Command::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Ok(Command::List) => {
            print!("{}", list_text());
            return ExitCode::SUCCESS;
        }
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
        Ok(result) => {
            println!(
                "{} {} = {} {}",
                format_amount(request.amount, &request.from),
                request.from,
                format_amount(result, &request.to),
                request.to
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
