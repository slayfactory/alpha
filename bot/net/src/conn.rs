//! One WebSocket over TLS. `rustls` makes the handshake and then hands its keys to [`crate::record`], which opens records in
//! place in buffers made at the start: a read on the first thread allocates nothing. Connecting and subscribing (which do) happen
//! on the slow thread, and the ready connection is handed over.

use crate::clock::{mono_ns, now_ns};
use crate::probe;
use crate::record::{self, Half};
use crate::ws;
use rustls::client::UnbufferedClientConnection;
use rustls::pki_types::ServerName;
use rustls::unbuffered::{ConnectionState, UnbufferedStatus};
use rustls::{ClientConfig, ProtocolVersion};
use std::io;
use std::net::{SocketAddr, TcpStream};
use std::os::fd::{AsRawFd, RawFd};
use std::sync::Arc;
use std::time::{Duration, Instant};

const IN: usize = 1 << 18;
const PLAIN: usize = 1 << 20;
const OUT: usize = 1 << 15;
/// One read of the socket takes this at most: the first message of a long wait is not kept by the copy of all the rest.
const READ: usize = 1 << 14;
/// How long a write waits for room in the socket, unless [`Conn::set_send_wait`] says otherwise.
const SEND_WAIT: Duration = Duration::from_secs(1);
/// The send path is gone through this often between two sends ([`Conn::poll`]): often enough for it to stay in the caches,
/// and about 1 us of work each time.
const WARM_EVERY_NS: i64 = 50_000;
/// The longest request kept for that: an order, a cancel, the logon. The longest message kept for [`Conn::dry`] too.
const KEPT: usize = 512;
/// A message shorter than this is no print (a subscription's answer); it is also the shortest with a two-byte length.
const PRINT: usize = 126;
/// The record of that message: head, frame head, type byte, tag.
const DRY: usize = KEPT + 32;

/// The stamps of one read: the kernel's receive stamp of its last bytes and the read's return, local clock.
#[derive(Clone, Copy, Debug)]
pub struct Stamp {
    pub rx_ns: i64,
    pub got_ns: i64,
}

pub struct Conn {
    sock: TcpStream,
    /// The other end, and our end's port: a socket's name in the record.
    peer: SocketAddr,
    port: u16,
    /// Bytes read since [`Conn::take_read`].
    read: u64,
    /// Encrypted bytes not yet opened.
    inc: Box<[u8]>,
    inc_len: usize,
    plain: Box<[u8]>,
    plain_len: usize,
    /// A client frame before and after sealing.
    frame: Box<[u8]>,
    out: Box<[u8]>,
    rx: Half,
    tx: Half,
    /// The last request sent and its length (0 = none), for [`Conn::warm`]: sealed by `spare`, a key of zeros.
    kept: [u8; KEPT],
    kept_len: usize,
    warmed_ns: i64,
    spare: Half,
    /// For [`Conn::dry`]: the record of the first print heard, sealed by `heard`, a key of zeros (0 = none yet).
    dry: [u8; DRY],
    dry_len: usize,
    dried_ns: i64,
    heard: Half,
    mask: u32,
    send_wait: Duration,
    /// Bytes that came with the upgrade's answer have not been given yet.
    held: bool,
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

fn send_all(fd: RawFd, mut b: &[u8], wait: Duration) -> io::Result<()> {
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
        if e.kind() != io::ErrorKind::WouldBlock || started.elapsed() > wait {
            return Err(e);
        }
    }
    Ok(())
}

/// The kernel's word of a socket: segments that came out of order since it was opened, and the receive window it counts on.
pub fn tcp_info(sock: &TcpStream) -> Option<(u32, u32)> {
    // `struct tcp_info` of linux/tcp.h: `tcpi_rcv_space` at 96, `tcpi_rcv_ooopack` at 224.
    let mut raw = [0u8; 232];
    let mut len: libc::socklen_t = 232;
    // SAFETY: the buffer is live and as long as said.
    let r = unsafe {
        libc::getsockopt(
            sock.as_raw_fd(),
            libc::IPPROTO_TCP,
            libc::TCP_INFO,
            raw.as_mut_ptr().cast(),
            &mut len,
        )
    };
    let word = |at: usize| {
        raw.get(at..at + 4)
            .and_then(|b| <[u8; 4]>::try_from(b).ok())
            .map(u32::from_ne_bytes)
    };
    if r != 0 || len < 228 {
        return None;
    }
    Some((word(224)?, word(96)?))
}

/// The first print of a connection for [`Conn::dry`], as a record of it would carry it; the record's length, 0 = not this one.
fn keep(heard: &mut Half, dry: &mut [u8], payload: &[u8]) -> usize {
    let n = payload.len();
    let (Ok(long), true) = (u16::try_from(n), (PRINT..=KEPT).contains(&n)) else {
        return 0;
    };
    let mut frame = [0u8; KEPT + 4];
    let [hi, lo] = long.to_be_bytes();
    let Some(to) = frame.get_mut(..n + 4) else {
        return 0;
    };
    let (head, body) = to.split_at_mut(4);
    head.copy_from_slice(&[0x80 | ws::TEXT, 126, hi, lo]);
    body.copy_from_slice(payload);
    heard.again();
    heard.seal(to, dry).unwrap_or(0)
}

/// The TLS handshake over the socket: what was read past it stays in `inc`; the keys of both directions.
fn handshake(
    sock: &TcpStream,
    config: Arc<ClientConfig>,
    host: &str,
    inc: &mut [u8],
    inc_len: &mut usize,
    deadline: Instant,
) -> io::Result<(Half, Half)> {
    let name = ServerName::try_from(host.to_string()).map_err(bad)?;
    let mut config = (*config).clone();
    config.enable_secret_extraction = true;
    let mut tls = UnbufferedClientConnection::new(Arc::new(config), name).map_err(bad)?;
    let mut out = vec![0u8; OUT];
    let mut out_len = 0;
    loop {
        let incoming = inc.get_mut(..*inc_len).unwrap_or(&mut []);
        let UnbufferedStatus { discard, state } = tls.process_tls_records(incoming);
        let (mut need, mut done) = (false, false);
        match state.map_err(bad)? {
            ConnectionState::EncodeTlsData(mut encode) => {
                let free = out.get_mut(out_len..).unwrap_or(&mut []);
                out_len += encode.encode(free).map_err(|e| bad(format!("{e:?}")))?;
            }
            ConnectionState::TransmitTlsData(transmit) => {
                send_all(
                    sock.as_raw_fd(),
                    out.get(..out_len).unwrap_or(&[]),
                    SEND_WAIT,
                )?;
                out_len = 0;
                transmit.done();
            }
            ConnectionState::BlockedHandshake => need = true,
            ConnectionState::WriteTraffic(_) => done = true,
            _ => return Err(bad("the handshake did not end as it should")),
        }
        if discard > 0 {
            inc.copy_within(discard..*inc_len, 0);
            *inc_len -= discard;
        }
        if done {
            break;
        }
        if need {
            if Instant::now() > deadline {
                return Err(bad("no handshake in 10 s"));
            }
            let free = inc.get_mut(*inc_len..).unwrap_or(&mut []);
            match receive(sock.as_raw_fd(), free)? {
                None => std::thread::sleep(Duration::from_millis(1)),
                Some((0, _)) => return Err(bad("closed in the handshake")),
                Some((n, _)) => *inc_len += n,
            }
        }
    }
    if tls.protocol_version() != Some(ProtocolVersion::TLSv1_3) {
        return Err(bad("not TLS 1.3"));
    }
    // The rest of the kernel-offload hand-over is not needed: tickets are passed over and new keys end the connection.
    let (secrets, _) = tls.dangerous_into_kernel_connection().map_err(bad)?;
    let (tx_seq, tx) = secrets.tx;
    let (rx_seq, rx) = secrets.rx;
    Ok((Half::new(rx_seq, &rx)?, Half::new(tx_seq, &tx)?))
}

impl Conn {
    /// TCP, TLS 1.3 and the upgrade to `path`, blocking up to 10 s each. Allocates.
    pub fn open(
        host: &str,
        port: u16,
        path: &str,
        config: Arc<ClientConfig>,
        stamps: bool,
    ) -> io::Result<Conn> {
        let addr = crate::addr::of(host, port)?;
        Conn::open_at(addr, host, path, config, stamps)
    }

    /// [`Conn::open`] to another address than `not`, while the name has one.
    pub fn open_apart(
        host: &str,
        port: u16,
        path: &str,
        config: Arc<ClientConfig>,
        stamps: bool,
        not: Option<SocketAddr>,
    ) -> io::Result<Conn> {
        let addr = crate::addr::of_apart(host, port, not)?;
        Conn::open_at(addr, host, path, config, stamps)
    }

    /// [`Conn::open`] to none of the addresses `not`, while the name has another.
    pub fn open_avoiding(
        host: &str,
        port: u16,
        path: &str,
        config: Arc<ClientConfig>,
        stamps: bool,
        not: &[SocketAddr],
    ) -> io::Result<Conn> {
        let addr = crate::addr::of_avoiding(host, port, not)?;
        Conn::open_at(addr, host, path, config, stamps)
    }

    /// [`Conn::open`] to an address the caller has chosen.
    pub fn open_at(
        addr: SocketAddr,
        host: &str,
        path: &str,
        config: Arc<ClientConfig>,
        stamps: bool,
    ) -> io::Result<Conn> {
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
        let mut inc = vec![0; IN].into_boxed_slice();
        let mut inc_len = 0;
        let deadline = Instant::now() + Duration::from_secs(10);
        let (rx, tx) = handshake(&sock, config, host, &mut inc, &mut inc_len, deadline)?;
        let port = sock.local_addr()?.port();
        let mut c = Conn {
            sock,
            peer: addr,
            port,
            read: 0,
            inc,
            inc_len,
            plain: vec![0; PLAIN].into_boxed_slice(),
            plain_len: 0,
            frame: vec![0; OUT].into_boxed_slice(),
            out: vec![0; OUT].into_boxed_slice(),
            rx,
            kept: [0; KEPT],
            kept_len: 0,
            warmed_ns: 0,
            spare: tx.spare()?,
            dry: [0; DRY],
            dry_len: 0,
            dried_ns: 0,
            heard: tx.spare()?,
            tx,
            mask: now_ns() as u32 | 1,
            send_wait: SEND_WAIT,
            held: false,
        };
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: alpha-bot\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        let n = c.tx.seal(request.as_bytes(), &mut c.out)?;
        send_all(
            c.sock.as_raw_fd(),
            c.out.get(..n).unwrap_or(&[]),
            c.send_wait,
        )?;
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            c.open_records()?;
            let got = c.plain.get(..c.plain_len).unwrap_or(&[]);
            if let Some(at) = got.windows(4).position(|w| w == b"\r\n\r\n") {
                if !got.starts_with(b"HTTP/1.1 101") {
                    // the status alone: a server's header may repeat the path, and the path may hold a key
                    let status = got.get(9..12).filter(|s| s.iter().all(u8::is_ascii_digit));
                    let status = String::from_utf8_lossy(status.unwrap_or(b"?"));
                    return Err(bad(format!("the upgrade was refused: HTTP {status}")));
                }
                c.consume(at + 4);
                c.held = c.plain_len > 0 || c.inc_len > 0;
                return Ok(c);
            }
            if Instant::now() > deadline {
                return Err(bad("no answer to the upgrade in 10 s"));
            }
            if c.fill()?.is_none() {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    pub fn fd(&self) -> RawFd {
        self.sock.as_raw_fd()
    }

    pub fn peer(&self) -> SocketAddr {
        self.peer
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// A second handle of the socket, for another thread to ask the kernel of ([`tcp_info`]). Allocates nothing of ours.
    pub fn second(&self) -> io::Result<TcpStream> {
        self.sock.try_clone()
    }

    /// The bytes read from the socket since the last call.
    pub fn take_read(&mut self) -> u64 {
        std::mem::take(&mut self.read)
    }

    /// One frame of ours, sealed and sent.
    fn send_frame(&mut self, opcode: u8, payload: &[u8]) -> io::Result<()> {
        probe::mark(probe::TEXT);
        self.mask = self
            .mask
            .wrapping_mul(0x0019_660d)
            .wrapping_add(0x3c6e_f35f);
        let n = ws::client(&mut self.frame, opcode, payload, self.mask)
            .ok_or_else(|| bad("too much to send at once"))?;
        let n = self
            .tx
            .seal(self.frame.get(..n).unwrap_or(&[]), &mut self.out)?;
        probe::mark(probe::SEALED);
        let sent = send_all(
            self.sock.as_raw_fd(),
            self.out.get(..n).unwrap_or(&[]),
            self.send_wait,
        );
        probe::mark(probe::SENT);
        sent
    }

    /// A write that finds no room for this long fails, and the connection is of no more use: the orders' connection does not let a
    /// stuck socket hold the deciding thread.
    pub fn set_send_wait(&mut self, wait: Duration) {
        self.send_wait = wait;
    }

    /// A text message already in bytes (a request).
    pub fn send_bytes(&mut self, text: &[u8]) -> io::Result<()> {
        let sent = self.send_frame(ws::TEXT, text);
        // kept after the write: nothing of this is on the road of the request itself
        self.kept_len = self.kept.get_mut(..text.len()).map_or(0, |to| {
            to.copy_from_slice(text);
            text.len()
        });
        sent
    }

    /// The way of [`Conn::send_bytes`] up to the write, with the last request, a key of its own and nothing written: the code
    /// and the data of the send path stay in the caches and the branch predictors between two sends.
    fn warm(&mut self) {
        let now = mono_ns();
        if self.kept_len == 0 || now - self.warmed_ns < WARM_EVERY_NS {
            return;
        }
        self.warmed_ns = now;
        let text = self.kept.get(..self.kept_len).unwrap_or(&[]);
        let Some(n) = ws::client(&mut self.frame, ws::TEXT, text, self.mask) else {
            return;
        };
        let frame = self.frame.get(..n).unwrap_or(&[]);
        if let Ok(n) = self.spare.seal(frame, &mut self.out) {
            std::hint::black_box(self.out.get(..n));
        }
    }

    /// The way of [`Conn::poll`] from the record to the message, over the first print heard, sealed by a key of zeros: the code
    /// and the data of the receive path stay in the caches and the branch predictors through a silence. For a connection that
    /// has nothing to read; now and then. Nothing of the connection but this copy is read or written.
    pub fn dry(&mut self, on: impl FnOnce(&[u8])) {
        let now = mono_ns();
        if self.dry_len == 0 || now - self.dried_ns < WARM_EVERY_NS {
            return;
        }
        self.dried_ns = now;
        let mut record = self.dry;
        let Some(record) = record.get_mut(..self.dry_len) else {
            return;
        };
        self.heard.again();
        let Ok(Some(o)) = self.heard.open(record) else {
            return;
        };
        let content = record.get(o.start..o.end).unwrap_or(&[]);
        if let Some(f) = ws::next(content) {
            on(content.get(f.start..f.end).unwrap_or(&[]));
        }
    }

    /// A ping of ours; the answer is any bytes that [`Conn::poll`] reads.
    pub fn ping(&mut self) -> io::Result<()> {
        self.send_frame(ws::PING, b"")
    }

    /// A text message (a subscription).
    pub fn send_text(&mut self, text: &str) -> io::Result<()> {
        self.send_frame(ws::TEXT, text.as_bytes())
    }

    /// One non-blocking read into the buffer of encrypted bytes; `None` = nothing came.
    fn fill(&mut self) -> io::Result<Option<Stamp>> {
        let end = self.inc.len().min(self.inc_len + READ);
        let free = self.inc.get_mut(self.inc_len..end).unwrap_or(&mut []);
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
                self.read += u64::try_from(n).unwrap_or(0);
                let got_ns = now_ns();
                Ok(Some(Stamp {
                    rx_ns: if rx == 0 { got_ns } else { rx },
                    got_ns,
                }))
            }
        }
    }

    /// Opens the record at `from` of the buffer: application data is appended to `plain`. The bytes it took; `None` = no
    /// whole record is there.
    fn open_record(&mut self, from: usize) -> io::Result<Option<usize>> {
        let rest = self.inc.get_mut(from..self.inc_len).unwrap_or(&mut []);
        let Some(o) = self.rx.open(rest)? else {
            return Ok(None);
        };
        let content = rest.get(o.start..o.end).unwrap_or(&[]);
        match o.kind {
            record::APPLICATION => {
                let end = self.plain_len + content.len();
                self.plain
                    .get_mut(self.plain_len..end)
                    .ok_or_else(|| bad("a message larger than the buffer"))?
                    .copy_from_slice(content);
                self.plain_len = end;
            }
            // Session tickets are passed over; new keys end the connection.
            record::HANDSHAKE if content.first() == Some(&record::KEY_UPDATE) => {
                return Err(bad("the server changes its keys"));
            }
            record::ALERT => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "TLS closed by the other end",
                ));
            }
            _ => {}
        }
        Ok(Some(o.used))
    }

    /// The first `used` bytes of the buffer have been opened.
    fn discard(&mut self, used: usize) {
        if used > 0 {
            self.inc.copy_within(used..self.inc_len, 0);
            self.inc_len -= used;
        }
    }

    /// Opens every whole record in the buffer.
    fn open_records(&mut self) -> io::Result<()> {
        let mut from = 0;
        while let Some(used) = self.open_record(from)? {
            from += used;
        }
        self.discard(from);
        Ok(())
    }

    fn consume(&mut self, n: usize) {
        self.plain.copy_within(n..self.plain_len, 0);
        self.plain_len -= n;
    }

    /// Reads what has come and gives each whole text message to `on`; pings are answered. `Ok(false)` = nothing had come.
    /// A record is opened when the messages before it are done with: the first of many waits for none behind it. With nothing
    /// to read, a connection that has sent a request goes through its send path now and then ([`Conn::warm`]).
    pub fn poll(&mut self, mut on: impl FnMut(&[u8], Stamp)) -> io::Result<bool> {
        // what came with the upgrade's answer waits for no further bytes, and is heard now
        let stamp = if std::mem::take(&mut self.held) {
            let now = now_ns();
            Stamp {
                rx_ns: now,
                got_ns: now,
            }
        } else if let Some(stamp) = self.fill()? {
            stamp
        } else {
            self.warm();
            return Ok(false);
        };
        probe::set(probe::STAMP, stamp.rx_ns);
        probe::set(probe::READ, stamp.got_ns);
        let mut from = 0;
        loop {
            self.messages(stamp, &mut on)?;
            let Some(used) = self.open_record(from)? else {
                break;
            };
            probe::mark(probe::OPENED);
            from += used;
        }
        self.discard(from);
        Ok(true)
    }

    /// Every whole frame opened so far.
    fn messages(&mut self, stamp: Stamp, on: &mut impl FnMut(&[u8], Stamp)) -> io::Result<()> {
        let mut at = 0;
        loop {
            let rest = self.plain.get(at..self.plain_len).unwrap_or(&[]);
            let Some(f) = ws::next(rest) else { break };
            let payload = rest.get(f.start..f.end).unwrap_or(&[]);
            match f.opcode {
                ws::TEXT if f.fin => {
                    on(payload, stamp);
                    if self.dry_len == 0 {
                        self.dry_len = keep(&mut self.heard, &mut self.dry, payload);
                    }
                }
                ws::PING => {
                    let mut echo = [0u8; 125];
                    let n = payload.len().min(125);
                    if let (Some(to), Some(src)) = (echo.get_mut(..n), payload.get(..n)) {
                        to.copy_from_slice(src);
                    }
                    self.send_frame(ws::PONG, echo.get(..n).unwrap_or(&[]))?;
                }
                ws::PONG => {}
                ws::CLOSE => {
                    // The status code and the words of the other end.
                    let code = payload
                        .first_chunk::<2>()
                        .map_or(0, |c| u16::from_be_bytes(*c));
                    let words = String::from_utf8_lossy(payload.get(2..).unwrap_or(&[]));
                    let text = format!("close frame {code} {words}");
                    return Err(io::Error::new(io::ErrorKind::UnexpectedEof, text));
                }
                _ => return Err(bad("a frame the client does not read")),
            }
            at += f.end;
        }
        if at > 0 {
            self.consume(at);
        }
        Ok(())
    }
}
