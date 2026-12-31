//! All together on loopback: a TLS server sends the frames, the bot reads, decides, answers. The arrival is the
//! kernel's receive stamp (`SO_TIMESTAMPNS`) of the bytes the read returned; the end is the return of `send`.

use crate::clock::{allow, now, pct, pin};
use crate::decide::State;
use crate::hour::{Hour, DAY0};
use crate::order::{ws_frame, Fields, Orders, Sign};
use crate::parse::{hand, Symbols};
use crate::tls::Tls;
use rustls::ClientConnection;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, RawFd};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

pub const STAGES: [&str; 9] = [
    "socket -> read returns (wake-up, copy)",
    "TLS decrypt of what was read",
    "wait behind earlier frames of the read",
    "frame -> trade",
    "trade -> decision",
    "order text + signature",
    "WebSocket mask",
    "TLS encrypt",
    "socket write",
];

/// The frames of the loopback run: the busiest second, repeated, each copy one second later.
pub struct Feed {
    bytes: Vec<u8>,
    at: Vec<usize>,
    /// ns after the start, at the true pace.
    due: Vec<u64>,
}

impl Feed {
    pub fn len(&self) -> usize {
        self.due.len()
    }

    pub fn new(h: &Hour, reps: usize) -> Feed {
        let (first, n) = h.sec;
        let mut f = Feed {
            bytes: Vec::new(),
            at: vec![0],
            due: Vec::new(),
        };
        let mut t0 = 0;
        let sym = Symbols::new(&h.coins);
        for rep in 0..reps {
            for i in first..first + n {
                let src = h.frame(i);
                let t = hand(src, &sym).unwrap().t;
                if t0 == 0 {
                    t0 = t - (t - DAY0) % 1000;
                }
                f.due
                    .push(((t - t0) as u64 + 1000 * rep as u64) * 1_000_000);
                let start = f.bytes.len();
                // A WebSocket text frame of the server: unmasked, a 16-bit length.
                f.bytes.extend_from_slice(&[0x81, 126]);
                f.bytes.extend_from_slice(&(src.len() as u16).to_be_bytes());
                f.bytes.extend_from_slice(src);
                for key in [&b"\"E\":"[..], &b"\"T\":"[..]] {
                    let s = &mut f.bytes[start..];
                    let at = s.windows(4).position(|w| w == key).unwrap() + 4;
                    let v: i64 = std::str::from_utf8(&s[at..at + 13])
                        .unwrap()
                        .parse()
                        .unwrap();
                    s[at..at + 13].copy_from_slice((v + 1000 * rep as i64).to_string().as_bytes());
                }
                f.at.push(f.bytes.len());
            }
        }
        f
    }
}

#[derive(Default)]
pub struct Samples {
    /// Arrival at the socket -> the write's return, ns.
    pub total: Vec<u32>,
    /// The server's send of the frame -> the write's return, ns: the queue in the kernel is in it.
    pub from_send: Vec<u32>,
    pub stage: [Vec<u32>; 9],
    pub decisions: u64,
}

/// `recvmsg` with the kernel's stamp; `None` = nothing to read yet.
fn recv(fd: RawFd, buf: &mut [u8]) -> std::io::Result<Option<(usize, u64)>> {
    let mut iov = libc::iovec {
        iov_base: buf.as_mut_ptr().cast(),
        iov_len: buf.len(),
    };
    let mut ctl = [0u64; 16];
    let mut m: libc::msghdr = unsafe { std::mem::zeroed() };
    m.msg_iov = &mut iov;
    m.msg_iovlen = 1;
    m.msg_control = ctl.as_mut_ptr().cast();
    m.msg_controllen = std::mem::size_of_val(&ctl);
    let n = unsafe { libc::recvmsg(fd, &mut m, libc::MSG_DONTWAIT) };
    if n < 0 {
        let e = std::io::Error::last_os_error();
        return if e.kind() == std::io::ErrorKind::WouldBlock {
            Ok(None)
        } else {
            Err(e)
        };
    }
    let mut stamp = 0;
    unsafe {
        let mut c = libc::CMSG_FIRSTHDR(&m);
        while !c.is_null() {
            if (*c).cmsg_level == libc::SOL_SOCKET && (*c).cmsg_type == libc::SCM_TIMESTAMPNS {
                let t: libc::timespec = std::ptr::read_unaligned(libc::CMSG_DATA(c).cast());
                stamp = t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64;
            }
            c = libc::CMSG_NXTHDR(&m, c);
        }
    }
    Ok(Some((n as usize, stamp)))
}

fn send(fd: RawFd, mut b: &[u8]) {
    while !b.is_empty() {
        let n = unsafe { libc::send(fd, b.as_ptr().cast(), b.len(), libc::MSG_DONTWAIT) };
        if n > 0 {
            b = &b[n as usize..];
        }
    }
}

struct Bot {
    tls: ClientConnection,
    sym: Symbols,
    state: State,
    orders: Orders,
    how: Sign,
    every: usize,
    seen: usize,
    total_frames: usize,
    plain: Vec<u8>,
    text: Vec<u8>,
    ws: Vec<u8>,
    out: Vec<u8>,
    sent_at: Arc<Vec<AtomicU64>>,
    s: Samples,
}

impl Bot {
    /// What one read brought. `rx` = the kernel's stamp, `got` = the read's return.
    fn take(&mut self, fd: RawFd, mut wire: &[u8], rx: u64, got: u64) {
        let mut used = self.plain.len();
        self.plain.resize(used + wire.len() + 32 * 1024, 0);
        while !wire.is_empty() {
            self.tls.read_tls(&mut wire).unwrap();
            let st = self.tls.process_new_packets().unwrap();
            let n = st.plaintext_bytes_to_read();
            if used + n > self.plain.len() {
                self.plain.resize(used + n, 0);
            }
            self.tls
                .reader()
                .read_exact(&mut self.plain[used..used + n])
                .unwrap();
            used += n;
        }
        self.plain.truncate(used);
        let decrypted = now();
        let mut p = 0;
        while p + 4 <= self.plain.len() {
            let len = u16::from_be_bytes([self.plain[p + 2], self.plain[p + 3]]) as usize;
            if p + 4 + len > self.plain.len() {
                break;
            }
            let idx = self.seen;
            self.seen += 1;
            let answer = idx % self.every == 0;
            let t0 = if answer { now() } else { 0 };
            let tr = hand(&self.plain[p + 4..p + 4 + len], &self.sym).expect("frame");
            p += 4 + len;
            let t1 = if answer { now() } else { 0 };
            let d = self.state.on(&tr);
            self.s.decisions += u64::from(d.is_some());
            std::hint::black_box(self.state.hist(tr.coin));
            if !answer {
                continue;
            }
            let t2 = now();
            let f = Fields {
                coin: tr.coin,
                side: d.map_or(0, |d| d.side),
                px: d.map_or(tr.px, |d| d.ext),
                qty: tr.qty,
                time: t2 / 1_000_000,
                id: idx as u64,
            };
            self.text.clear();
            self.orders.build(&mut self.text, &f, self.how);
            let t3 = now();
            ws_frame(&mut self.ws, &self.text, (t3 as u32) | 1);
            let t4 = now();
            self.tls.writer().write_all(&self.ws).unwrap();
            self.out.clear();
            while self.tls.wants_write() {
                self.tls.write_tls(&mut self.out).unwrap();
            }
            let t5 = now();
            send(fd, &self.out);
            let t6 = now();
            let d = |a: u64, b: u64| b.saturating_sub(a) as u32;
            if rx != 0 {
                self.s.total.push(d(rx, t6));
                self.s
                    .from_send
                    .push(d(self.sent_at[idx].load(Relaxed), t6));
                let v = [
                    d(rx, got),
                    d(got, decrypted),
                    d(decrypted, t0),
                    d(t0, t1),
                    d(t1, t2),
                    d(t2, t3),
                    d(t3, t4),
                    d(t4, t5),
                    d(t5, t6),
                ];
                for (s, v) in self.s.stage.iter_mut().zip(v) {
                    s.push(v);
                }
            }
        }
        self.plain.drain(..p);
    }

    fn done(&self) -> bool {
        self.seen == self.total_frames
    }
}

/// One run. `paced` = the true pace of the second, else as fast as the server can write; `busy` = one pinned thread
/// spinning on the socket, else a task of the usual multi-thread runtime sleeping in `epoll`.
pub fn run(
    tls: &Tls,
    h: &Hour,
    feed: &Arc<Feed>,
    how: Sign,
    every: usize,
    paced: bool,
    busy: bool,
) -> Samples {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let n = feed.len();
    let sent_at: Arc<Vec<AtomicU64>> = Arc::new((0..n).map(|_| AtomicU64::new(0)).collect());

    let mut server_tls = None;
    let (stamps, f) = (sent_at.clone(), feed.clone());
    let mut client = TcpStream::connect(addr).unwrap();
    let (mut sock, _) = l.accept().unwrap();
    let mut conn = tls.client();
    std::thread::scope(|sc| {
        let h = sc.spawn(|| tls.accept(&mut sock));
        while conn.is_handshaking() {
            conn.complete_io(&mut client).unwrap();
        }
        while conn.wants_write() {
            conn.write_tls(&mut client).unwrap();
        }
        server_tls = Some(h.join().unwrap());
    });
    client.set_nodelay(true).unwrap();
    sock.set_nodelay(true).unwrap();
    let on: libc::c_int = 1;
    let r = unsafe {
        libc::setsockopt(
            client.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_TIMESTAMPNS,
            (&on as *const libc::c_int).cast(),
            4,
        )
    };
    assert_eq!(r, 0);

    // The orders are read and thrown away, undecrypted.
    let mut drain = sock.try_clone().unwrap();
    let drainer = std::thread::spawn(move || {
        pin(6);
        let mut b = vec![0u8; 1 << 16];
        while matches!(drain.read(&mut b), Ok(n) if n > 0) {}
    });
    let mut server = server_tls.unwrap();
    let sender = std::thread::spawn(move || {
        pin(4);
        std::thread::sleep(std::time::Duration::from_millis(200));
        let mut rec = Vec::with_capacity(4096);
        let start = now();
        for i in 0..f.len() {
            if paced {
                while now() < start + f.due[i] {}
            }
            server
                .writer()
                .write_all(&f.bytes[f.at[i]..f.at[i + 1]])
                .unwrap();
            rec.clear();
            while server.wants_write() {
                server.write_tls(&mut rec).unwrap();
            }
            stamps[i].store(now(), Relaxed);
            sock.write_all(&rec).unwrap();
        }
        sock
    });

    let answers = n / every + 1;
    let mut bot = Bot {
        tls: conn,
        sym: Symbols::new(&h.coins),
        state: State::new(h.coins.len()),
        orders: Orders::new(&h.coins),
        how,
        every,
        seen: 0,
        total_frames: n,
        plain: Vec::with_capacity(1 << 20),
        text: Vec::with_capacity(1024),
        ws: Vec::with_capacity(1024),
        out: Vec::with_capacity(2048),
        sent_at,
        s: Samples::default(),
    };
    bot.s.total.reserve(answers);
    bot.s.from_send.reserve(answers);
    bot.s.stage.iter_mut().for_each(|s| s.reserve(answers));

    let bot = if busy {
        let t = std::thread::spawn(move || {
            pin(2);
            let fd = client.as_raw_fd();
            let mut buf = vec![0u8; 1 << 16];
            while !bot.done() {
                match recv(fd, &mut buf).unwrap() {
                    Some((0, _)) => break,
                    Some((n, rx)) => {
                        let got = now();
                        bot.take(fd, &buf[..n], rx, got);
                    }
                    None => std::hint::spin_loop(),
                }
            }
            (bot, client)
        });
        t.join().unwrap()
    } else {
        // Unpinned: every core but the sender's (4) and the drain's (6); a runtime counts its workers from the mask.
        allow(&[0, 1, 2, 3, 5, 7]);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        client.set_nonblocking(true).unwrap();
        rt.block_on(async move {
            tokio::spawn(async move {
                let sock = tokio::net::TcpStream::from_std(client).unwrap();
                let fd = sock.as_raw_fd();
                let mut buf = vec![0u8; 1 << 16];
                while !bot.done() {
                    sock.readable().await.unwrap();
                    let r = sock.try_io(tokio::io::Interest::READABLE, || {
                        recv(fd, &mut buf)?.ok_or_else(|| std::io::ErrorKind::WouldBlock.into())
                    });
                    match r {
                        Ok((0, _)) => break,
                        Ok((n, rx)) => {
                            let got = now();
                            bot.take(fd, &buf[..n], rx, got);
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(e) => panic!("{e}"),
                    }
                }
                (bot, sock.into_std().unwrap())
            })
            .await
            .unwrap()
        })
    };
    let (bot, client) = bot;
    let sock = sender.join().unwrap();
    client.shutdown(std::net::Shutdown::Both).unwrap();
    drop(sock);
    drainer.join().unwrap();
    assert!(bot.done(), "{} of {n} frames", bot.seen);
    bot.s
}

pub fn line(v: &mut [u32]) -> String {
    let [a, b, c] = pct(v);
    format!("{a} / {b} / {c}")
}
