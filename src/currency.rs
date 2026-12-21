//! The currencies the converter knows, and how amounts are printed.

/// Fiat codes served by the exchangerate-api.com open endpoint (ISO 4217
/// plus a few territorial codes such as GGP or IMP), in alphabetical order.
pub const FIAT_CODES: &[&str] = &[
    "AED", "AFN", "ALL", "AMD", "ANG", "AOA", "ARS", "AUD", "AWG", "AZN", "BAM", "BBD", "BDT",
    "BGN", "BHD", "BIF", "BMD", "BND", "BOB", "BRL", "BSD", "BTN", "BWP", "BYN", "BZD", "CAD",
    "CDF", "CHF", "CLF", "CLP", "CNH", "CNY", "COP", "CRC", "CUP", "CVE", "CZK", "DJF", "DKK",
    "DOP", "DZD", "EGP", "ERN", "ETB", "EUR", "FJD", "FKP", "FOK", "GBP", "GEL", "GGP", "GHS",
    "GIP", "GMD", "GNF", "GTQ", "GYD", "HKD", "HNL", "HRK", "HTG", "HUF", "IDR", "ILS", "IMP",
    "INR", "IQD", "IRR", "ISK", "JEP", "JMD", "JOD", "JPY", "KES", "KGS", "KHR", "KID", "KMF",
    "KRW", "KWD", "KYD", "KZT", "LAK", "LBP", "LKR", "LRD", "LSL", "LYD", "MAD", "MDL", "MGA",
    "MKD", "MMK", "MNT", "MOP", "MRU", "MUR", "MVR", "MWK", "MXN", "MYR", "MZN", "NAD", "NGN",
    "NIO", "NOK", "NPR", "NZD", "OMR", "PAB", "PEN", "PGK", "PHP", "PKR", "PLN", "PYG", "QAR",
    "RON", "RSD", "RUB", "RWF", "SAR", "SBD", "SCR", "SDG", "SEK", "SGD", "SHP", "SLE", "SLL",
    "SOS", "SRD", "SSP", "STN", "SYP", "SZL", "THB", "TJS", "TMT", "TND", "TOP", "TRY", "TTD",
    "TVD", "TWD", "TZS", "UAH", "UGX", "USD", "UYU", "UZS", "VES", "VND", "VUV", "WST", "XAF",
    "XCD", "XCG", "XDR", "XOF", "XPF", "YER", "ZAR", "ZMW", "ZWG", "ZWL",
];

/// A cryptocurrency priced through CoinGecko.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crypto {
    /// Ticker used on the command line, e.g. `BTC`.
    pub code: &'static str,
    /// CoinGecko coin id, e.g. `bitcoin`.
    pub coingecko_id: &'static str,
    pub name: &'static str,
}

/// The supported cryptocurrencies.
pub const CRYPTOS: &[Crypto] = &[
    Crypto {
        code: "BTC",
        coingecko_id: "bitcoin",
        name: "Bitcoin",
    },
    Crypto {
        code: "ETH",
        coingecko_id: "ethereum",
        name: "Ethereum",
    },
    Crypto {
        code: "XMR",
        coingecko_id: "monero",
        name: "Monero",
    },
];

/// Decimals shown for a cryptocurrency (one satoshi is 0.00000001 BTC).
pub const CRYPTO_DECIMALS: usize = 8;

/// Looks up a cryptocurrency by its upper-case code.
pub fn crypto(code: &str) -> Option<&'static Crypto> {
    CRYPTOS.iter().find(|c| c.code == code)
}

pub fn is_crypto(code: &str) -> bool {
    crypto(code).is_some()
}

pub fn is_fiat(code: &str) -> bool {
    FIAT_CODES.binary_search(&code).is_ok()
}

/// True when `code` (upper case) is a fiat currency or a supported crypto.
pub fn is_supported(code: &str) -> bool {
    is_fiat(code) || is_crypto(code)
}

/// Formats an amount for output: two decimals for fiat; up to eight for
/// crypto, without trailing zeros but never fewer than two.
pub fn format_amount(value: f64, code: &str) -> String {
    if !is_crypto(code) {
        return format!("{value:.2}");
    }
    let mut text = format!("{value:.CRYPTO_DECIMALS$}");
    let point = text.find('.').unwrap_or(text.len());
    let keep = (point + 3).max(text.trim_end_matches('0').len());
    text.truncate(keep);
    text
}

/// The text printed by `exchange --list`.
pub fn list_text() -> String {
    let mut out = String::from("Cryptocurrencies (prices from CoinGecko):\n");
    for c in CRYPTOS {
        out.push_str(&format!("  {}  {}\n", c.code, c.name));
    }
    out.push_str(&format!(
        "\nFiat currencies (rates from exchangerate-api.com), {} codes:\n",
        FIAT_CODES.len()
    ));
    for row in FIAT_CODES.chunks(12) {
        out.push_str("  ");
        out.push_str(&row.join(" "));
        out.push('\n');
    }
    out
}
