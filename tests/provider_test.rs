//! `ApiExchangeRateProvider` against a local one-shot HTTP server:
//! success, HTTP errors, timeouts and the cache fallback. No internet needed.

use std::path::{Path, PathBuf};
use std::time::Duration;

use exchange::exchange_rate::{
    ApiExchangeRateProvider, ExchangeRateError, ExchangeRateProvider, ExchangeRates, read_cache,
    write_cache,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const FIXTURE: &str = include_str!("fixtures/latest_usd.json");

enum Reply {
    Http {
        status: &'static str,
        body: &'static str,
    },
    /// Accept the connection but never answer.
    Silence,
}

/// Serves one request and returns the base URL of the server.
async fn serve_once(reply: Reply) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        let mut buf = [0u8; 1024];
        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = socket.read(&mut buf).await.unwrap();
            if n == 0 {
                return;
            }
            request.extend_from_slice(&buf[..n]);
        }
        match reply {
            Reply::Http { status, body } => {
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(response.as_bytes()).await.unwrap();
            }
            Reply::Silence => tokio::time::sleep(Duration::from_secs(30)).await,
        }
    });
    format!("http://{addr}/v4")
}

/// A fresh, empty cache directory per test.
fn cache_dir(test: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("cache-{test}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn provider(url: &str, cache: &Path) -> ApiExchangeRateProvider {
    ApiExchangeRateProvider::new(url, Duration::from_millis(500), Some(cache.to_path_buf()))
        .unwrap()
}

fn cached_usd(date: &str, eur: f64) -> ExchangeRates {
    ExchangeRates {
        base: "USD".into(),
        date: Some(date.into()),
        rates: [("EUR".to_string(), eur)].into(),
    }
}

#[tokio::test]
async fn fetches_a_rate_and_updates_the_cache() {
    let cache = cache_dir("success");
    let url = serve_once(Reply::Http {
        status: "200 OK",
        body: FIXTURE,
    })
    .await;

    let rate = provider(&url, &cache)
        .get_exchange_rate("USD", "EUR")
        .await
        .unwrap();

    assert_eq!(rate, 0.936);
    let saved = read_cache(&cache.join("rates-USD.json")).unwrap();
    assert_eq!(saved.base, "USD");
    assert_eq!(saved.rates["DKK"], 6.99);
}

#[tokio::test]
async fn unknown_currency_is_an_error_without_cache_fallback() {
    let cache = cache_dir("not-found");
    write_cache(
        &cache.join("rates-USD.json"),
        &cached_usd("2026-01-01", 0.5),
    )
    .unwrap();
    let url = serve_once(Reply::Http {
        status: "404 Not Found",
        body: r#"{"result":"error"}"#,
    })
    .await;

    let err = provider(&url, &cache)
        .get_exchange_rate("USD", "EUR")
        .await
        .unwrap_err();

    assert!(matches!(err, ExchangeRateError::Status(404)), "{err:?}");
    assert!(!err.is_transient());
}

#[tokio::test]
async fn server_error_falls_back_to_the_cache() {
    let cache = cache_dir("server-error");
    write_cache(
        &cache.join("rates-USD.json"),
        &cached_usd("2026-01-01", 0.5),
    )
    .unwrap();
    let url = serve_once(Reply::Http {
        status: "503 Service Unavailable",
        body: "",
    })
    .await;

    let rate = provider(&url, &cache)
        .get_exchange_rate("USD", "EUR")
        .await
        .unwrap();

    assert_eq!(rate, 0.5);
}

#[tokio::test]
async fn server_error_without_cache_is_reported() {
    let cache = cache_dir("server-error-no-cache");
    let url = serve_once(Reply::Http {
        status: "500 Internal Server Error",
        body: "",
    })
    .await;

    let err = provider(&url, &cache)
        .get_exchange_rate("USD", "EUR")
        .await
        .unwrap_err();

    assert!(matches!(err, ExchangeRateError::Status(500)), "{err:?}");
    assert_eq!(err.to_string(), "the rate service answered HTTP 500");
}

#[tokio::test]
async fn timeout_falls_back_to_the_cache() {
    let cache = cache_dir("timeout");
    write_cache(
        &cache.join("rates-USD.json"),
        &cached_usd("2026-01-01", 0.5),
    )
    .unwrap();
    let url = serve_once(Reply::Silence).await;

    let rate = provider(&url, &cache)
        .get_exchange_rate("USD", "EUR")
        .await
        .unwrap();

    assert_eq!(rate, 0.5);
}

#[tokio::test]
async fn timeout_without_cache_is_reported() {
    let cache = cache_dir("timeout-no-cache");
    let url = serve_once(Reply::Silence).await;

    let err = provider(&url, &cache)
        .get_exchange_rate("USD", "EUR")
        .await
        .unwrap_err();

    assert!(err.is_transient());
    assert_eq!(err.to_string(), "the rate service did not answer in time");
}

#[tokio::test]
async fn cache_is_kept_per_base_currency() {
    let cache = cache_dir("per-base");
    write_cache(
        &cache.join("rates-USD.json"),
        &cached_usd("2026-01-01", 0.5),
    )
    .unwrap();
    let url = serve_once(Reply::Silence).await;

    // EUR has no cache of its own; the USD file must not be used for it.
    let err = provider(&url, &cache)
        .get_exchange_rate("EUR", "USD")
        .await
        .unwrap_err();

    assert!(matches!(err, ExchangeRateError::Network(_)), "{err:?}");
}

#[tokio::test]
async fn malformed_body_is_a_parse_error() {
    let cache = cache_dir("malformed");
    let url = serve_once(Reply::Http {
        status: "200 OK",
        body: "<html>oops</html>",
    })
    .await;

    let err = provider(&url, &cache)
        .get_exchange_rate("USD", "EUR")
        .await
        .unwrap_err();

    assert!(matches!(err, ExchangeRateError::Parse(_)), "{err:?}");
}
