//! Public GET requests over HTTPS, one connection kept: `exchangeInfo`, the server's time, the daily archive.

use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const REST: &str = "fapi.binance.com";
pub const STREAM: &str = "fstream.binance.com";
pub const ARCHIVE: &str = "data.binance.vision";

/// TLS with the public roots and `ring`.
pub fn tls_config() -> Result<Arc<ClientConfig>, rustls::Error> {
    tls_with(RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    })
}

/// TLS that trusts one certificate (DER) and no other: a made exchange.
pub fn tls_trusting(der: Vec<u8>) -> Result<Arc<ClientConfig>, rustls::Error> {
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from(der))?;
    tls_with(roots)
}

fn tls_with(roots: RootCertStore) -> Result<Arc<ClientConfig>, rustls::Error> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

pub struct Client {
    /// The last answer's `Retry-After`, seconds.
    pub retry_after: Option<u64>,
    /// The last answer's `X-MBX-USED-WEIGHT-1M`: what this address has used of the exchange's minute.
    pub used_weight: Option<u32>,
    /// An answer not whole this long after its request left is given up; `None` = only each wait is bounded.
    pub whole: Option<Duration>,
    host: String,
    stream: BufReader<StreamOwned<ClientConnection, Line>>,
}

/// The socket, with an end to the reading of one answer.
struct Line {
    sock: TcpStream,
    wait: Duration,
    until: Option<Instant>,
}

impl Read for Line {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if let Some(until) = self.until {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            self.sock.set_read_timeout(Some(left.min(self.wait)))?;
        }
        self.sock.read(buf)
    }
}

impl Write for Line {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.sock.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.sock.flush()
    }
}

fn bad(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

impl Client {
    pub fn connect(host: &str, config: Arc<ClientConfig>) -> io::Result<Client> {
        Client::connect_to(host, 443, config)
    }

    pub fn connect_to(host: &str, port: u16, config: Arc<ClientConfig>) -> io::Result<Client> {
        Client::connect_within(host, port, config, Duration::from_secs(20))
    }

    /// The same, with no wait (to connect, to read, to write) longer than `wait`.
    pub fn connect_within(
        host: &str,
        port: u16,
        config: Arc<ClientConfig>,
        wait: Duration,
    ) -> io::Result<Client> {
        let addr = crate::addr::of(host, port)?;
        let sock = TcpStream::connect_timeout(&addr, wait)
            .inspect_err(|_| crate::addr::failed(host, port))?;
        sock.set_read_timeout(Some(wait))?;
        sock.set_write_timeout(Some(wait))?;
        let name = ServerName::try_from(host.to_string()).map_err(bad)?;
        let tls = ClientConnection::new(config, name).map_err(bad)?;
        Ok(Client {
            retry_after: None,
            used_weight: None,
            whole: None,
            host: host.to_string(),
            stream: BufReader::new(StreamOwned::new(
                tls,
                Line {
                    sock,
                    wait,
                    until: None,
                },
            )),
        })
    }

    fn line(&mut self) -> io::Result<String> {
        let mut l = String::new();
        if self.stream.read_line(&mut l)? == 0 {
            return Err(bad("the answer was cut"));
        }
        Ok(l.trim_end().to_string())
    }

    fn exact(&mut self, n: usize) -> io::Result<Vec<u8>> {
        let mut b = vec![0; n];
        self.stream.read_exact(&mut b)?;
        Ok(b)
    }

    /// Status and body.
    pub fn get(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        self.request("GET", path, "")
    }

    /// The same for any method, without a body; `headers` = whole lines each ending in CR LF.
    pub fn request(
        &mut self,
        method: &str,
        path: &str,
        headers: &str,
    ) -> io::Result<(u16, Vec<u8>)> {
        let length = if method == "GET" {
            ""
        } else {
            "Content-Length: 0\r\n"
        };
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nUser-Agent: alpha-bot\r\nAccept: */*\r\n{length}{headers}\r\n",
            self.host
        );
        self.stream.get_mut().sock.until = self.whole.map(|w| Instant::now() + w);
        self.stream.get_mut().write_all(request.as_bytes())?;
        let status: u16 = self
            .line()?
            .split(' ')
            .nth(1)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| bad("no status"))?;
        let (mut length, mut chunked) = (None, false);
        (self.retry_after, self.used_weight) = (None, None);
        loop {
            let l = self.line()?.to_ascii_lowercase();
            if l.is_empty() {
                break;
            }
            if let Some(v) = l.strip_prefix("content-length:") {
                length = v.trim().parse::<usize>().ok();
            }
            chunked |= l.starts_with("transfer-encoding:") && l.contains("chunked");
            if let Some(v) = l.strip_prefix("retry-after:") {
                self.retry_after = v.trim().parse().ok();
            }
            if let Some(v) = l.strip_prefix("x-mbx-used-weight-1m:") {
                self.used_weight = v.trim().parse().ok();
            }
        }
        let body = if chunked {
            let mut body = Vec::new();
            loop {
                let n = usize::from_str_radix(self.line()?.split(';').next().unwrap_or(""), 16)
                    .map_err(bad)?;
                if n == 0 {
                    self.line()?;
                    break body;
                }
                body.extend(self.exact(n)?);
                self.line()?;
            }
        } else {
            self.exact(length.ok_or_else(|| bad("an answer of unknown length"))?)?
        };
        Ok((status, body))
    }

    /// The body of an answer with status 200.
    pub fn ok(&mut self, path: &str) -> io::Result<Vec<u8>> {
        let (status, body) = self.get(path)?;
        if status != 200 {
            return Err(bad(format!(
                "{path}: {status} {}",
                String::from_utf8_lossy(body.get(..200).unwrap_or(&body))
            )));
        }
        Ok(body)
    }
}
