//! Conversion math on top of an [`ExchangeRateProvider`].

use crate::exchange_rate::{ExchangeRateError, ExchangeRateProvider};

pub struct CurrencyConverter<T: ExchangeRateProvider> {
    pub rate_provider: T,
}

impl<T: ExchangeRateProvider> CurrencyConverter<T> {
    pub fn new(provider: T) -> Self {
        CurrencyConverter {
            rate_provider: provider,
        }
    }

    /// Converts `amount` from one currency to another.
    ///
    /// Converting a currency into itself needs no rate and no network.
    pub async fn convert(
        &self,
        amount: f64,
        from: &str,
        to: &str,
    ) -> Result<f64, ExchangeRateError> {
        if from == to {
            return Ok(amount);
        }
        let rate = self.rate_provider.get_exchange_rate(from, to).await?;
        Ok(convert_amount(amount, rate))
    }
}

/// Pure conversion: amount in the base currency times the rate.
pub fn convert_amount(amount: f64, rate: f64) -> f64 {
    amount * rate
}
