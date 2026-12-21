//! Cryptocurrency prices from CoinGecko, and a provider that routes each
//! pair to the right source.

use std::collections::HashMap;
use std::time::Duration;

use crate::currency;
use crate::exchange_rate::{ExchangeRateError, ExchangeRateProvider};

/// Public endpoint of the CoinGecko API (simple price, no key needed).
pub const DEFAULT_CRYPTO_API_URL: &str = "https://api.coingecko.com/api/v3";

/// The currency all crypto prices are quoted in; other fiat currencies are
/// reached through the fiat rates.
pub const PIVOT: &str = "USD";

/// A source of US-dollar prices for cryptocurrencies.
// Used only with static dispatch inside this crate, so the missing `Send`
// bound on the returned future is not a concern.
#[allow(async_fn_in_trait)]
pub trait CryptoPriceProvider {
    /// Returns the USD price of each code, in the same order.
    async fn usd_prices(&self, codes: &[&str]) -> Result<Vec<f64>, ExchangeRateError>;
}

/// Fetches prices from `GET {api}/simple/price?ids=...&vs_currencies=usd`.
pub struct CoinGeckoProvider {
    base_url: String,
    client: reqwest::Client,
}

impl CoinGeckoProvider {
    /// Creates a provider for `base_url` with a total request `timeout`.
    pub fn new(base_url: &str, timeout: Duration) -> Result<Self, ExchangeRateError> {
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .connect_timeout(timeout.min(Duration::from_secs(5)))
            .user_agent(concat!("exchange/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(CoinGeckoProvider {
            base_url: base_url.trim_end_matches('/').to_string(),
            client,
        })
    }
}

impl CryptoPriceProvider for CoinGeckoProvider {
    async fn usd_prices(&self, codes: &[&str]) -> Result<Vec<f64>, ExchangeRateError> {
        let coins = codes
            .iter()
            .map(|&code| {
                currency::crypto(code).ok_or_else(|| ExchangeRateError::RateNotFound {
                    from: code.to_string(),
                    to: PIVOT.to_string(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let ids: Vec<&str> = coins.iter().map(|c| c.coingecko_id).collect();
        let url = format!(
            "{}/simple/price?ids={}&vs_currencies=usd",
            self.base_url,
            ids.join(",")
        );
        let response = self.client.get(&url).send().await?;
        let status = response.status();
        if !status.is_success() {
            return Err(ExchangeRateError::Status(status.as_u16()));
        }
        let body = response.text().await?;
        let prices = parse_simple_price(&body)?;
        coins
            .iter()
            .map(
                |coin| match prices.get(coin.coingecko_id).and_then(|p| p.get("usd")) {
                    Some(&price) if price.is_finite() && price > 0.0 => Ok(price),
                    Some(_) => Err(ExchangeRateError::InvalidRate(coin.code.to_string())),
                    None => Err(ExchangeRateError::RateNotFound {
                        from: coin.code.to_string(),
                        to: PIVOT.to_string(),
                    }),
                },
            )
            .collect()
    }
}

/// Parses a simple-price answer: `{"bitcoin":{"usd":44670.0}, ...}`.
pub fn parse_simple_price(
    json: &str,
) -> Result<HashMap<String, HashMap<String, f64>>, ExchangeRateError> {
    serde_json::from_str(json).map_err(ExchangeRateError::Parse)
}

/// Routes fiat pairs to the fiat provider and anything with a crypto side
/// through USD crypto prices.
pub struct MarketRateProvider<F, C> {
    pub fiat: F,
    pub crypto: C,
}

impl<F: ExchangeRateProvider, C: CryptoPriceProvider> MarketRateProvider<F, C> {
    pub fn new(fiat: F, crypto: C) -> Self {
        MarketRateProvider { fiat, crypto }
    }

    /// Rate from USD to a fiat currency (1 for USD itself, no request).
    async fn usd_to(&self, fiat: &str) -> Result<f64, ExchangeRateError> {
        if fiat == PIVOT {
            Ok(1.0)
        } else {
            self.fiat.get_exchange_rate(PIVOT, fiat).await
        }
    }
}

impl<F: ExchangeRateProvider, C: CryptoPriceProvider> ExchangeRateProvider
    for MarketRateProvider<F, C>
{
    async fn get_exchange_rate(&self, from: &str, to: &str) -> Result<f64, ExchangeRateError> {
        match (currency::is_crypto(from), currency::is_crypto(to)) {
            (false, false) => self.fiat.get_exchange_rate(from, to).await,
            (true, true) => {
                let prices = self.crypto.usd_prices(&[from, to]).await?;
                Ok(prices[0] / prices[1])
            }
            (true, false) => {
                let price = self.crypto.usd_prices(&[from]).await?[0];
                Ok(price * self.usd_to(to).await?)
            }
            (false, true) => {
                let price = self.crypto.usd_prices(&[to]).await?[0];
                Ok(1.0 / (self.usd_to(from).await? * price))
            }
        }
    }
}
