//! A small website served from the test process.

// Each test file compiles its own copy and uses a part of it.
#![allow(dead_code)]

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub enum Reply {
    Body(&'static str, String),
    Redirect(u16, &'static str),
    /// Status and headers as they are written, and the body.
    Raw(String, String),
    /// The same, for a body that is not text.
    Bytes(String, Vec<u8>),
    /// The same, but the connection is closed before the end.
    Cut(String, String),
}

type Routes = HashMap<&'static str, Reply>;

pub struct Site {
    pub addr: SocketAddr,
    routes: Arc<Mutex<Arc<Routes>>>,
    /// Paths requested, in order.
    hits: Arc<Mutex<Vec<String>>>,
    /// The Authorization header of each request, in the same order.
    auth: Arc<Mutex<Vec<Option<String>>>>,
    /// Each request with all of its headers, in the same order.
    heads: Arc<Mutex<Vec<String>>>,
}

impl Site {
    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    /// From now on it is another version of the site, at the same address.
    pub fn becomes(&self, routes: Routes) {
        *self.routes.lock().unwrap() = Arc::new(routes);
    }

    pub fn hits(&self, path: &str) -> usize {
        self.hits
            .lock()
            .unwrap()
            .iter()
            .filter(|p| *p == path)
            .count()
    }

    /// What was sent as Authorization, request by request.
    pub fn authorizations(&self) -> Vec<Option<String>> {
        self.auth.lock().unwrap().clone()
    }

    /// Each request with all of its headers.
    pub fn requests(&self) -> Vec<String> {
        self.heads.lock().unwrap().clone()
    }
}

/// Serve `routes` (built from the listening address) on a free local port.
/// Unknown paths answer 404.
pub async fn serve(routes: impl FnOnce(SocketAddr) -> Routes) -> Site {
    serve_after(|| Duration::ZERO, routes).await
}

/// The same, but each answer takes a while, up to `most` milliseconds, that is
/// different every time: they arrive in any order.
pub async fn serve_unevenly(most: u64, routes: impl FnOnce(SocketAddr) -> Routes) -> Site {
    // Each one of these has its own random keys.
    let any = move || Duration::from_millis(RandomState::new().hash_one(0) % (most + 1));
    serve_after(any, routes).await
}

async fn serve_after(
    wait: impl Fn() -> Duration + Send + 'static,
    routes: impl FnOnce(SocketAddr) -> Routes,
) -> Site {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let routes = Arc::new(Mutex::new(Arc::new(routes(addr))));
    let hits = Arc::new(Mutex::new(Vec::new()));
    let auth = Arc::new(Mutex::new(Vec::new()));
    let heads = Arc::new(Mutex::new(Vec::new()));

    let served = routes.clone();
    let log = hits.clone();
    let auth_log = auth.clone();
    let heads_log = heads.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let routes = served.lock().unwrap().clone();
            let log = log.clone();
            let auth_log = auth_log.clone();
            let heads_log = heads_log.clone();
            let wait = wait();
            tokio::spawn(async move {
                let mut request = Vec::new();
                let mut chunk = [0u8; 2048];
                while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(n) if n > 0 => request.extend_from_slice(&chunk[..n]),
                        _ => return,
                    }
                }
                let request = String::from_utf8_lossy(&request);
                heads_log.lock().unwrap().push(request.to_string());
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                // As a proxy, it is asked for whole URLs.
                let path = match path.strip_prefix("http://") {
                    Some(rest) => &rest[rest.find('/').unwrap_or(rest.len())..],
                    None => path,
                }
                .to_string();
                log.lock().unwrap().push(path.clone());
                auth_log
                    .lock()
                    .unwrap()
                    .push(request.lines().find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("authorization")
                            .then(|| value.trim().to_string())
                    }));

                tokio::time::sleep(wait).await;
                let response = match routes.get(path.as_str()) {
                    Some(Reply::Body(content_type, body)) => format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    ),
                    Some(Reply::Redirect(status, location)) => format!(
                        "HTTP/1.1 {status} Moved\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    ),
                    Some(Reply::Raw(head, body)) => format!(
                        "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    ),
                    Some(Reply::Bytes(head, body)) => {
                        let head = format!(
                            "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = socket.write_all(&[head.as_bytes(), body].concat()).await;
                        let _ = socket.shutdown().await;
                        return;
                    }
                    Some(Reply::Cut(head, body)) => format!(
                        "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len() + 1000
                    ),
                    None => "HTTP/1.1 404 Not Found\r\nContent-Type: text/html\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot found".to_string(),
                };
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });

    Site {
        addr,
        routes,
        hits,
        auth,
        heads,
    }
}

/// A page with nothing to complain about, plus `extra_head` and `body`.
pub fn html(title: &str, extra_head: &str, body: &str) -> Reply {
    Reply::Body(
        "text/html; charset=utf-8",
        format!(
            r#"<!doctype html><html lang="en"><head>
<title>{title}</title>
<meta name="description" content="A description written for the page called {title}, long enough to pass the checks.">
<meta name="viewport" content="width=device-width, initial-scale=1">
{extra_head}
</head><body><h1>{title}</h1>{body}</body></html>"#
        ),
    )
}
