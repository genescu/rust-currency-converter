use std::process::ExitCode;

use exchange::cli::{self, Command, USAGE};
use exchange::converter::CurrencyConverter;
use exchange::exchange_rate::{
    ApiExchangeRateProvider, DEFAULT_API_URL, DEFAULT_TIMEOUT, default_cache_dir,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let request = match cli::parse_args(std::env::args().skip(1)) {
        Ok(Command::Convert(request)) => request,
        Ok(Command::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(err) => {
            eprintln!("error: {err}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let provider =
        match ApiExchangeRateProvider::new(DEFAULT_API_URL, DEFAULT_TIMEOUT, default_cache_dir()) {
            Ok(provider) => provider,
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::FAILURE;
            }
        };
    let converter = CurrencyConverter::new(provider);

    match converter
        .convert(request.amount, &request.from, &request.to)
        .await
    {
        Ok(result) => {
            println!(
                "{:.2} {} = {:.2} {}",
                request.amount, request.from, result, request.to
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
