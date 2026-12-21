//! Currency conversion with rates from exchangerate-api.com.
//!
//! The binary `exchange` is a thin wrapper around this library:
//! [`cli`] parses the command line, [`exchange_rate`] fetches and parses
//! rates (with an on-disk cache as fallback), [`converter`] does the math.

pub mod cli;
pub mod converter;
pub mod exchange_rate;
