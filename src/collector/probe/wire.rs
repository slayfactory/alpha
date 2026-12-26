//! TK-1125, В-378: a TLS line whose reads carry the kernel's receive stamp, and the little HTTP/1.1 the REST line needs.

use std::io::{self, Read, Write};
use std::net::{IpAddr, TcpStream};
use std::time::Duration;

use tungstenite::{HandshakeError, WebSocket};

use super::super::exchange::{Entrance, Family};
use super::super::net;

pub type Tls = rustls::StreamOwned<rustls::ClientConnection, Stamped>;

/// The socket under TLS. `first_rx_ns` is the kernel stamp of the first bytes received after `sent_ns`.
pub struct Stamped {
    tcp: TcpStream,
    timeout_ms: i32,
    sent_ns: i64,
    first_rx_ns: i64,
    last_rx_ns: i64,
}

impl Stamped {
    /// A request leaves now: forget the earlier stamp.
    pub fn mark(&mut self, sent_ns: i64) {
        self.sent_ns = sent_ns;
        self.first_rx_ns = 0;
    }

    /// 0 = nothing received since `mark`, or no kernel stamps on this system.
    pub fn first_rx_ns(&self) -> i64 {
        self.first_rx_ns
    }

    /// The stamp of the latest read: on a stream, of the newest packet that delivered the message just taken.
    pub fn last_rx_ns(&self) -> i64 {
        self.last_rx_ns
    }
}

#[cfg(target_os = "linux")]
fn read_stamped(tcp: &TcpStream, buf: &mut [u8], timeout_ms: i32) -> io::Result<(usize, i64)> {
    use std::os::fd::AsRawFd;
    let mut fd = libc::pollfd {
        fd: tcp.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one live `pollfd` and its count 1; `fd` is borrowed from `tcp`.
    let rc = unsafe { libc::poll(&mut fd, 1, timeout_ms) };
    match rc {
        0 => Err(io::ErrorKind::TimedOut.into()),
        r if r < 0 => Err(io::Error::last_os_error()),
        _ => net::recv_stamped(tcp, buf, false),
    }
}

#[cfg(not(target_os = "linux"))]
fn read_stamped(tcp: &TcpStream, buf: &mut [u8], timeout_ms: i32) -> io::Result<(usize, i64)> {
    let t = u64::try_from(timeout_ms).unwrap_or(1);
    tcp.set_read_timeout(Some(Duration::from_millis(t)))?;
    let mut s = tcp;
    Ok((s.read(buf)?, 0))
}

impl Read for Stamped {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let (n, stamp) = read_stamped(&self.tcp, buf, self.timeout_ms)?;
        if self.first_rx_ns == 0 && stamp >= self.sent_ns {
            self.first_rx_ns = stamp;
        }
        self.last_rx_ns = stamp;
        Ok(n)
    }
}

impl Write for Stamped {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.tcp.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.tcp.flush()
    }
}

/// TCP (IPv4, no Nagle) + TLS with kernel stamps. Returns the address the line stands on and the handshake's round trip.
pub fn open(host: &str, timeout: Duration) -> Result<(Tls, IpAddr, f64), String> {
    let (tcp, rtt_ms, ip) =
        net::dial(&Entrance::new(host, Family::V4), 443).map_err(|e| format!("{host}: {e}"))?;
    tcp.set_write_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    net::enable_rx_timestamps(&tcp);
    let name = rustls::pki_types::ServerName::try_from(host.to_string())
        .map_err(|e| format!("{host}: {e}"))?;
    let cc = rustls::ClientConnection::new(net::tls_config()?, name).map_err(|e| e.to_string())?;
    let sock = Stamped {
        tcp,
        timeout_ms: i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX),
        sent_ns: 0,
        first_rx_ns: 0,
        last_rx_ns: 0,
    };
    Ok((rustls::StreamOwned::new(cc, sock), ip, rtt_ms))
}

/// Why a line could not be opened.
pub enum OpenError {
    /// The exchange said no with this HTTP status.
    Refused(u16),
    Other(String),
}

/// The statuses after which nothing more is sent: rate ban, weight limit, WAF, restricted place.
pub fn refusal(status: u16) -> bool {
    matches!(status, 403 | 418 | 429 | 451)
}

/// A WebSocket over `open`.
pub fn open_ws(
    host: &str,
    path: &str,
    timeout: Duration,
) -> Result<(WebSocket<Tls>, IpAddr, f64), OpenError> {
    let (tls, ip, rtt) = open(host, timeout).map_err(OpenError::Other)?;
    match tungstenite::client::client(format!("wss://{host}{path}"), tls) {
        Ok((ws, _)) => Ok((ws, ip, rtt)),
        Err(HandshakeError::Failure(tungstenite::Error::Http(r)))
            if refusal(r.status().as_u16()) =>
        {
            Err(OpenError::Refused(r.status().as_u16()))
        }
        Err(HandshakeError::Failure(e)) => Err(OpenError::Other(format!("{host}: {e}"))),
        Err(HandshakeError::Interrupted(_)) => {
            Err(OpenError::Other(format!("{host}: handshake timeout")))
        }
    }
}

/// One HTTP/1.1 response.
#[derive(Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    /// Header names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Chunked body: `Ok(None)` until the last chunk is in.
fn dechunk(mut b: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let mut out = Vec::new();
    loop {
        let Some(i) = find(b, b"\r\n") else {
            return Ok(None);
        };
        let line =
            std::str::from_utf8(b.get(..i).unwrap_or_default()).map_err(|e| e.to_string())?;
        let size = usize::from_str_radix(line.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|e| format!("chunk size {line:?}: {e}"))?;
        let rest = b.get(i + 2..).unwrap_or_default();
        if size == 0 {
            return Ok(find(rest, b"\r\n").map(|_| out));
        }
        let end = size.checked_add(2).ok_or("chunk size overflow")?;
        if rest.len() < end {
            return Ok(None);
        }
        out.extend_from_slice(rest.get(..size).unwrap_or_default());
        b = rest.get(end..).unwrap_or_default();
    }
}

/// The response in `buf`; `Ok(None)` = not all of it has arrived.
pub fn parse_response(buf: &[u8]) -> Result<Option<Response>, String> {
    let Some(end) = find(buf, b"\r\n\r\n") else {
        return Ok(None);
    };
    let head =
        std::str::from_utf8(buf.get(..end).unwrap_or_default()).map_err(|e| e.to_string())?;
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or("no status line")?;
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let mut r = Response {
        status,
        headers,
        body: Vec::new(),
    };
    let body = buf.get(end + 4..).unwrap_or_default();
    if r.header("transfer-encoding")
        .is_some_and(|v| v.contains("chunked"))
    {
        let Some(b) = dechunk(body)? else {
            return Ok(None);
        };
        r.body = b;
        return Ok(Some(r));
    }
    let n = r
        .header("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let Some(b) = body.get(..n) else {
        return Ok(None);
    };
    r.body = b.to_vec();
    Ok(Some(r))
}
