//! Exchange-rate sources: the HTTP API with an on-disk cache as fallback.

use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Public endpoint of the open (key-less) exchangerate-api.com rates.
pub const DEFAULT_API_URL: &str = "https://api.exchangerate-api.com/v4";

/// Upper bound for one complete request (connect, send, read body).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// Rates for one base currency, as returned by `GET {api}/latest/{BASE}`.
///
/// Unknown fields in the response (provider, terms, ...) are ignored.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ExchangeRates {
    pub base: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    pub rates: HashMap<String, f64>,
}

impl ExchangeRates {
    /// Parses an API response or cache file.
    pub fn from_json(json: &str) -> Result<Self, ExchangeRateError> {
        serde_json::from_str(json).map_err(ExchangeRateError::Parse)
    }

    /// Returns the rate for `from -> to`; `from` must be the base currency.
    pub fn rate(&self, from: &str, to: &str) -> Result<f64, ExchangeRateError> {
        if !self.base.eq_ignore_ascii_case(from) {
            return Err(ExchangeRateError::BaseMismatch {
                expected: from.to_string(),
                found: self.base.clone(),
            });
        }
        match self.rates.get(to) {
            Some(&rate) if rate.is_finite() && rate > 0.0 => Ok(rate),
            Some(_) => Err(ExchangeRateError::InvalidRate(to.to_string())),
            None => Err(ExchangeRateError::RateNotFound {
                from: from.to_string(),
                to: to.to_string(),
            }),
        }
    }
}

/// Everything that can go wrong while getting a rate.
#[derive(Debug)]
pub enum ExchangeRateError {
    /// Connection failure, timeout or a broken response body.
    Network(reqwest::Error),
    /// The API answered with a non-success HTTP status.
    Status(u16),
    Parse(serde_json::Error),
    Io(io::Error),
    BaseMismatch {
        expected: String,
        found: String,
    },
    RateNotFound {
        from: String,
        to: String,
    },
    InvalidRate(String),
}

impl ExchangeRateError {
    /// Errors after which a cached copy of the rates is a sensible answer:
    /// the service is unreachable, slow or failing on its side.
    pub fn is_transient(&self) -> bool {
        match self {
            ExchangeRateError::Network(_) => true,
            ExchangeRateError::Status(code) => *code == 429 || *code >= 500,
            _ => false,
        }
    }
}

impl fmt::Display for ExchangeRateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExchangeRateError::Network(err) if err.is_timeout() => {
                write!(f, "the rate service did not answer in time")
            }
            ExchangeRateError::Network(err) => write!(f, "network error: {err}"),
            ExchangeRateError::Status(404) => {
                write!(f, "the rate service does not know this currency (HTTP 404)")
            }
            ExchangeRateError::Status(code) => write!(f, "the rate service answered HTTP {code}"),
            ExchangeRateError::Parse(err) => write!(f, "unexpected rate data: {err}"),
            ExchangeRateError::Io(err) => write!(f, "cache error: {err}"),
            ExchangeRateError::BaseMismatch { expected, found } => {
                write!(f, "rates are based on {found}, not {expected}")
            }
            ExchangeRateError::RateNotFound { from, to } => {
                write!(f, "no exchange rate from {from} to {to}")
            }
            ExchangeRateError::InvalidRate(to) => write!(f, "invalid exchange rate for {to}"),
        }
    }
}

impl std::error::Error for ExchangeRateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ExchangeRateError::Network(err) => Some(err),
            ExchangeRateError::Parse(err) => Some(err),
            ExchangeRateError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for ExchangeRateError {
    fn from(err: reqwest::Error) -> Self {
        ExchangeRateError::Network(err)
    }
}

impl From<io::Error> for ExchangeRateError {
    fn from(err: io::Error) -> Self {
        ExchangeRateError::Io(err)
    }
}

/// A source of exchange rates.
// Used only with static dispatch inside this crate, so the missing `Send`
// bound on the returned future is not a concern.
#[allow(async_fn_in_trait)]
pub trait ExchangeRateProvider {
    async fn get_exchange_rate(&self, from: &str, to: &str) -> Result<f64, ExchangeRateError>;
}

/// Fetches rates over HTTP and keeps the last good answer per base currency
/// in a cache directory, used when the service is unreachable.
pub struct ApiExchangeRateProvider {
    base_url: String,
    client: reqwest::Client,
    cache_dir: Option<PathBuf>,
}

impl ApiExchangeRateProvider {
    /// Creates a provider for `base_url` with a total request `timeout`.
    pub fn new(
        base_url: &str,
        timeout: Duration,
        cache_dir: Option<PathBuf>,
    ) -> Result<Self, ExchangeRateError> {
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .connect_timeout(timeout.min(Duration::from_secs(5)))
            .user_agent(concat!("exchange/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(ApiExchangeRateProvider {
            base_url: base_url.trim_end_matches('/').to_string(),
            client,
            cache_dir,
        })
    }

    /// Fetches the current rates for base currency `from`.
    pub async fn fetch_rates(&self, from: &str) -> Result<ExchangeRates, ExchangeRateError> {
        let url = format!("{}/latest/{}", self.base_url, from);
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        if !status.is_success() {
            return Err(ExchangeRateError::Status(status.as_u16()));
        }
        let body = response.text().await?;
        ExchangeRates::from_json(&body)
    }

    fn cache_file(&self, base: &str) -> Option<PathBuf> {
        self.cache_dir
            .as_ref()
            .map(|dir| dir.join(format!("rates-{base}.json")))
    }
}

impl ExchangeRateProvider for ApiExchangeRateProvider {
    async fn get_exchange_rate(&self, from: &str, to: &str) -> Result<f64, ExchangeRateError> {
        match self.fetch_rates(from).await {
            Ok(rates) => {
                if let Some(path) = self.cache_file(from)
                    && let Err(err) = write_cache(&path, &rates)
                {
                    eprintln!("warning: could not update cache {}: {err}", path.display());
                }
                rates.rate(from, to)
            }
            Err(err) if err.is_transient() => {
                let cached = self
                    .cache_file(from)
                    .and_then(|path| read_cache(&path).ok());
                match cached {
                    Some(rates) => {
                        eprintln!(
                            "warning: {err}; using cached rates from {}",
                            rates.date.as_deref().unwrap_or("an earlier run")
                        );
                        rates.rate(from, to)
                    }
                    None => Err(err),
                }
            }
            Err(err) => Err(err),
        }
    }
}

/// Default cache directory: `$XDG_CACHE_HOME/currency-exchange`, else
/// `$HOME/.cache/currency-exchange`; `None` when neither is set.
pub fn default_cache_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|home| PathBuf::from(home).join(".cache"))
        })?;
    Some(base.join("currency-exchange"))
}

/// Writes the rates atomically (temporary file, then rename).
pub fn write_cache(path: &Path, rates: &ExchangeRates) -> Result<(), ExchangeRateError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(rates).map_err(ExchangeRateError::Parse)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

pub fn read_cache(path: &Path) -> Result<ExchangeRates, ExchangeRateError> {
    ExchangeRates::from_json(&fs::read_to_string(path)?)
}
