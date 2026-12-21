use exchange::currency::{
    CRYPTOS, FIAT_CODES, crypto, format_amount, is_crypto, is_fiat, is_supported, list_text,
};

#[test]
fn fiat_codes_are_sorted_unique_and_well_formed() {
    assert!(FIAT_CODES.windows(2).all(|w| w[0] < w[1]));
    for code in FIAT_CODES {
        assert!(
            code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase()),
            "{code}"
        );
    }
}

#[test]
fn knows_fiat_and_crypto_codes() {
    for code in ["USD", "EUR", "DKK", "RON", "JPY"] {
        assert!(
            is_fiat(code) && !is_crypto(code) && is_supported(code),
            "{code}"
        );
    }
    for code in ["BTC", "ETH", "XMR"] {
        assert!(
            is_crypto(code) && !is_fiat(code) && is_supported(code),
            "{code}"
        );
    }
    for code in ["ABC", "XYZ", "DOG", "usd"] {
        assert!(!is_supported(code), "{code}");
    }
}

#[test]
fn crypto_codes_map_to_coingecko_ids() {
    assert_eq!(crypto("BTC").unwrap().coingecko_id, "bitcoin");
    assert_eq!(crypto("ETH").unwrap().coingecko_id, "ethereum");
    assert_eq!(crypto("XMR").unwrap().coingecko_id, "monero");
    assert_eq!(CRYPTOS.len(), 3);
}

#[test]
fn fiat_amounts_have_two_decimals() {
    assert_eq!(format_amount(100.0, "USD"), "100.00");
    assert_eq!(format_amount(93.6, "EUR"), "93.60");
    assert_eq!(format_amount(0.005_1, "EUR"), "0.01");
}

#[test]
fn crypto_amounts_keep_up_to_eight_decimals() {
    assert_eq!(format_amount(1.0, "BTC"), "1.00");
    assert_eq!(format_amount(0.5, "ETH"), "0.50");
    assert_eq!(format_amount(0.287_123_45, "XMR"), "0.28712345");
    assert_eq!(format_amount(0.000_023_949_1, "BTC"), "0.00002395");
    assert_eq!(format_amount(30.398_1, "ETH"), "30.3981");
    assert_eq!(format_amount(0.0, "BTC"), "0.00");
}

#[test]
fn list_names_every_supported_currency() {
    let text = list_text();
    for c in CRYPTOS {
        assert!(text.contains(c.code) && text.contains(c.name), "{}", c.code);
    }
    for code in FIAT_CODES {
        assert!(text.contains(code), "{code}");
    }
}
