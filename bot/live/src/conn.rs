//! One WebSocket over TLS. The unbuffered API of `rustls` decrypts into buffers made at the start, so a read on the first thread
//! allocates nothing; connecting and subscribing (which do) happen on the slow thread, and the ready connection is handed over.

use crate::clock::now_ns;
use crate::ws;
use rustls::client::UnbufferedClientConnection;
use rustls::pki_types::ServerName;
use rustls::unbuffered::{ConnectionState, UnbufferedStatus};
use rustls::ClientConfig;
use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::os::fd::{AsRawFd, RawFd};
use std::sync::Arc;
use std::time::{Duration, Instant};

const IN: usize = 1 << 18;
const PLAIN: usize = 1 << 20;
const OUT: usize = 1 << 15;

/// The stamps of one read: the kernel's receive stamp of its last bytes and the read's return, local clock.
#[derive(Clone, Copy, Debug)]
pub struct Stamp {
    pub rx_ns: i64,
    pub got_ns: i64,
}

pub struct Conn {
    sock: TcpStream,
    tls: UnbufferedClientConnection,
    inc: Box<[u8]>,
    inc_len: usize,
    plain: Box<[u8]>,
    plain_len: usize,
    /// TLS bytes on their way out.
    out: Box<[u8]>,
    out_len: usize,
    /// Plaintext waiting for the handshake to end, or for its turn.
    app: Box<[u8]>,
    app_len: usize,
    mask: u32,
    /// Set once the handshake is done and application data may pass.
    open: bool,
}

fn bad(e: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e.to_string())
}

/// `recvmsg` with the kernel's stamp; `None` = nothing to read now.
fn receive(fd: RawFd, buf: &mut [u8]) -> io::Result<Option<(usize, i64)>> {
    let mut iov = libc::iovec {
        iov_base: buf.as_mut_ptr().cast(),
        iov_len: buf.len(),
    };
    let mut ctl = [0u64; 16];
    // SAFETY: a zeroed msghdr is valid; its pointers are set to live buffers of the sizes given.
    let mut m: libc::msghdr = unsafe { std::mem::zeroed() };
    m.msg_iov = &mut iov;
    m.msg_iovlen = 1;
    m.msg_control = ctl.as_mut_ptr().cast();
    m.msg_controllen = std::mem::size_of_val(&ctl) as _;
    // SAFETY: see above.
    let n = unsafe { libc::recvmsg(fd, &mut m, libc::MSG_DONTWAIT) };
    if n < 0 {
        let e = io::Error::last_os_error();
        return match e.kind() {
            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted => Ok(None),
            _ => Err(e),
        };
    }
    let mut stamp = 0;
    // SAFETY: the control messages are read inside the length the kernel set.
    unsafe {
        let mut c = libc::CMSG_FIRSTHDR(&m);
        while !c.is_null() {
            if (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_TIMESTAMPNS {
                let t: libc::timespec = std::ptr::read_unaligned(libc::CMSG_DATA(c).cast());
                stamp = t.tv_sec as i64 * 1_000_000_000 + t.tv_nsec as i64;
            }
            c = libc::CMSG_NXTHDR(&m, c);
        }
    }
    Ok(Some((n as usize, stamp)))
}

fn send_all(fd: RawFd, mut b: &[u8]) -> io::Result<()> {
    let started = Instant::now();
    while !b.is_empty() {
        // SAFETY: `b` is a live buffer of its length.
        let n = unsafe {
            libc::send(
                fd,
                b.as_ptr().cast(),
                b.len(),
                libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL,
            )
        };
        if n > 0 {
            b = b.get(n as usize..).unwrap_or(&[]);
            continue;
        }
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::WouldBlock || started.elapsed() > Duration::from_secs(1) {
            return Err(e);
        }
    }
    Ok(())
}

impl Conn {
    /// TCP, TLS and the upgrade to `path`, blocking up to 10 s. Allocates.
    pub fn open(
        host: &str,
        port: u16,
        path: &str,
        config: Arc<ClientConfig>,
        stamps: bool,
    ) -> io::Result<Conn> {
        let addr = (host, port)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| bad("no address"))?;
        let sock = TcpStream::connect_timeout(&addr, Duration::from_secs(10))?;
        sock.set_nodelay(true)?;
        if stamps {
            let on: libc::c_int = 1;
            // SAFETY: the option takes an int.
            let r = unsafe {
                libc::setsockopt(
                    sock.as_raw_fd(),
                    libc::SOL_SOCKET,
                    libc::SO_TIMESTAMPNS,
                    (&on as *const libc::c_int).cast(),
                    4,
                )
            };
            if r != 0 {
                return Err(io::Error::last_os_error());
            }
        }
        let name = ServerName::try_from(host.to_string()).map_err(bad)?;
        let tls = UnbufferedClientConnection::new(config, name).map_err(bad)?;
        let mut c = Conn {
            sock,
            tls,
            inc: vec![0; IN].into_boxed_slice(),
            inc_len: 0,
            plain: vec![0; PLAIN].into_boxed_slice(),
            plain_len: 0,
            out: vec![0; OUT].into_boxed_slice(),
            out_len: 0,
            app: vec![0; OUT / 2].into_boxed_slice(),
            app_len: 0,
            mask: now_ns() as u32 | 1,
            open: false,
        };
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: alpha-bot\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        c.queue(request.as_bytes())?;
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            c.fill()?;
            c.drive()?;
            let got = c.plain.get(..c.plain_len).unwrap_or(&[]);
            if let Some(at) = got.windows(4).position(|w| w == b"\r\n\r\n") {
                if !got.starts_with(b"HTTP/1.1 101") {
                    return Err(bad(String::from_utf8_lossy(got.get(..at).unwrap_or(&[]))));
                }
                c.consume(at + 4);
                return Ok(c);
            }
            if Instant::now() > deadline {
                return Err(bad("no answer to the upgrade in 10 s"));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn fd(&self) -> RawFd {
        self.sock.as_raw_fd()
    }

    fn queue(&mut self, b: &[u8]) -> io::Result<()> {
        let end = self.app_len + b.len();
        self.app
            .get_mut(self.app_len..end)
            .ok_or_else(|| bad("too much to send at once"))?
            .copy_from_slice(b);
        self.app_len = end;
        Ok(())
    }

    fn queue_frame(&mut self, opcode: u8, payload: &[u8]) -> io::Result<()> {
        self.mask = self
            .mask
            .wrapping_mul(0x0019_660d)
            .wrapping_add(0x3c6e_f35f);
        let free = self.app.get_mut(self.app_len..).unwrap_or(&mut []);
        let n = ws::client(free, opcode, payload, self.mask)
            .ok_or_else(|| bad("too much to send at once"))?;
        self.app_len += n;
        Ok(())
    }

    /// A text message (a subscription).
    pub fn send_text(&mut self, text: &str) -> io::Result<()> {
        self.queue_frame(ws::TEXT, text.as_bytes())?;
        self.drive()
    }

    /// One non-blocking read into the buffer of TLS bytes; `None` = nothing came.
    fn fill(&mut self) -> io::Result<Option<Stamp>> {
        let free = self.inc.get_mut(self.inc_len..).unwrap_or(&mut []);
        if free.is_empty() {
            return Err(bad("a TLS record larger than the buffer"));
        }
        match receive(self.sock.as_raw_fd(), free)? {
            None => Ok(None),
            Some((0, _)) => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "closed by the other end",
            )),
            Some((n, rx)) => {
                self.inc_len += n;
                let got_ns = now_ns();
                Ok(Some(Stamp {
                    rx_ns: if rx == 0 { got_ns } else { rx },
                    got_ns,
                }))
            }
        }
    }

    /// Runs TLS over what is in the buffer: plaintext is appended to `plain`, queued bytes leave.
    fn drive(&mut self) -> io::Result<()> {
        let mut from = 0;
        loop {
            let fd = self.sock.as_raw_fd();
            let incoming = self.inc.get_mut(from..self.inc_len).unwrap_or(&mut []);
            let UnbufferedStatus { mut discard, state } = self.tls.process_tls_records(incoming);
            let mut more = true;
            match state.map_err(bad)? {
                ConnectionState::ReadTraffic(mut read) => {
                    while let Some(record) = read.next_record() {
                        let record = record.map_err(bad)?;
                        discard += record.discard;
                        let end = self.plain_len + record.payload.len();
                        self.plain
                            .get_mut(self.plain_len..end)
                            .ok_or_else(|| bad("a message larger than the buffer"))?
                            .copy_from_slice(record.payload);
                        self.plain_len = end;
                    }
                }
                ConnectionState::EncodeTlsData(mut encode) => {
                    let free = self.out.get_mut(self.out_len..).unwrap_or(&mut []);
                    self.out_len += encode.encode(free).map_err(|e| bad(format!("{e:?}")))?;
                }
                ConnectionState::TransmitTlsData(transmit) => {
                    send_all(fd, self.out.get(..self.out_len).unwrap_or(&[]))?;
                    self.out_len = 0;
                    transmit.done();
                }
                ConnectionState::WriteTraffic(mut write) => {
                    self.open = true;
                    if self.app_len > 0 {
                        let app = self.app.get(..self.app_len).unwrap_or(&[]);
                        let n = write
                            .encrypt(app, &mut self.out)
                            .map_err(|e| bad(format!("{e:?}")))?;
                        send_all(fd, self.out.get(..n).unwrap_or(&[]))?;
                        self.app_len = 0;
                    }
                    more = discard > 0;
                }
                ConnectionState::BlockedHandshake => more = false,
                ConnectionState::PeerClosed | ConnectionState::Closed => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "TLS closed by the other end",
                    ));
                }
                _ => more = false,
            }
            from += discard;
            if !more {
                break;
            }
        }
        if from > 0 {
            self.inc.copy_within(from..self.inc_len, 0);
            self.inc_len -= from;
        }
        Ok(())
    }

    fn consume(&mut self, n: usize) {
        self.plain.copy_within(n..self.plain_len, 0);
        self.plain_len -= n;
    }

    /// Reads what has come and gives each whole text message to `on`; pings are answered. `Ok(false)` = nothing had come.
    pub fn poll(&mut self, mut on: impl FnMut(&[u8], Stamp)) -> io::Result<bool> {
        let Some(stamp) = self.fill()? else {
            return Ok(false);
        };
        self.drive()?;
        let mut at = 0;
        loop {
            let rest = self.plain.get(at..self.plain_len).unwrap_or(&[]);
            let Some(f) = ws::next(rest) else { break };
            let payload = rest.get(f.start..f.end).unwrap_or(&[]);
            match f.opcode {
                ws::TEXT if f.fin => on(payload, stamp),
                ws::PING => {
                    let mut echo = [0u8; 125];
                    let n = payload.len().min(125);
                    if let (Some(to), Some(src)) = (echo.get_mut(..n), payload.get(..n)) {
                        to.copy_from_slice(src);
                    }
                    let n = echo.get(..n).map_or(0, <[u8]>::len);
                    self.queue_frame(ws::PONG, echo.get(..n).unwrap_or(&[]))?;
                    at += f.end;
                    continue;
                }
                ws::PONG => {}
                ws::CLOSE => {
                    return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "close frame"));
                }
                _ => return Err(bad("a frame the client does not read")),
            }
            at += f.end;
        }
        self.consume(at);
        if self.app_len > 0 && self.open {
            self.drive()?;
        }
        Ok(true)
    }
}
