//! Currency conversion with fiat rates from exchangerate-api.com and
//! cryptocurrency prices from CoinGecko.
//!
//! The binary `exchange` is a thin wrapper around this library:
//! [`cli`] parses the command line, [`currency`] knows the supported codes,
//! [`exchange_rate`] fetches and parses fiat rates (with an on-disk cache as
//! fallback), [`crypto`] fetches crypto prices and routes each pair to the
//! right source, [`converter`] does the math.

pub mod cli;
pub mod converter;
pub mod crypto;
pub mod currency;
pub mod exchange_rate;
