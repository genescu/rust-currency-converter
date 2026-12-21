//! A local one-shot HTTP server for the provider tests. No internet needed.

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub enum Reply {
    Http {
        status: &'static str,
        body: &'static str,
    },
    /// Accept the connection but never answer.
    Silence,
}

/// Serves one request. Returns the server's root URL (`http://127.0.0.1:port`)
/// and a handle that yields the request line, e.g. `GET /v4/latest/USD HTTP/1.1`,
/// once the reply is sent.
pub async fn serve_once(reply: Reply) -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        let mut buf = [0u8; 1024];
        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = socket.read(&mut buf).await.unwrap();
            if n == 0 {
                return String::new();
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
        let request = String::from_utf8_lossy(&request);
        request.lines().next().unwrap_or_default().to_string()
    });
    (format!("http://{addr}"), handle)
}
