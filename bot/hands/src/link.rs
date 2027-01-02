//! What carries the bytes and who makes it. The real ones are `bot/net`'s [`Conn`] and a thread of its own that connects and asks over
//! HTTPS ([`crate::real::Maker`]); the tests have theirs.

use std::io;
use std::time::Instant;

use alpha_bot::types::Ns;
use alpha_bot_net::conn::Conn;
use alpha_bot_wire::recover::List;
use alpha_bot_wire::Account;

/// One WebSocket, ready.
pub trait Link {
    /// One text message. Must not hold the thread: an error = the link is of no more use.
    fn send(&mut self, text: &[u8]) -> io::Result<()>;
    fn ping(&mut self) -> io::Result<()>;
    /// Every whole message that has come; `Ok(true)` = bytes came.
    fn poll(&mut self, on: impl FnMut(&[u8])) -> io::Result<bool>;
}

impl Link for Conn {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        self.send_bytes(text)
    }

    fn ping(&mut self) -> io::Result<()> {
        Conn::ping(self)
    }

    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        Conn::poll(self, |payload, _| on(payload))
    }
}

/// Text of a fixed length: a request is passed to another thread without an allocation.
#[derive(Clone, Copy)]
pub struct Text {
    bytes: [u8; 512],
    len: usize,
}

impl Text {
    pub fn new(text: &[u8]) -> Option<Text> {
        let mut bytes = [0; 512];
        bytes.get_mut(..text.len())?.copy_from_slice(text);
        Some(Text {
            bytes,
            len: text.len(),
        })
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or(&[])
    }
}

impl std::fmt::Debug for Text {
    /// Without the signature: a path never goes to a log with it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = String::from_utf8_lossy(self.as_bytes());
        f.write_str(text.split("&signature=").next().unwrap_or(""))
    }
}

/// What the deciding thread asks of the other one.
#[derive(Clone, Copy)]
pub enum Want {
    /// The order connection of this seat (0 or 1).
    Api(usize),
    /// The account's stream; the text is the path with the listen key.
    Stream(Text),
    /// A signed `GET` of the round written at this monotonic time; the text is the path with its query.
    Get(List, Text, Ns),
    /// A `POST` (else `DELETE`) of what rests, on a lane of its own; `key` comes back with the answer. The path is **not signed**:
    /// the lane stamps it when it sends it (`recover::stamp`) with `at_ms`, the exchange's time when it was queued, and what has
    /// passed since `queued`. A path that is [`alpha_bot_net::skew::PATH`] is a `GET`, not signed at all; its answer's `code` is
    /// the exchange's time.
    Rest {
        post: bool,
        path: Text,
        key: u32,
        at_ms: i64,
        queued: Instant,
    },
}

impl std::fmt::Debug for Want {
    /// The stream's path is its listen key: never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Want::Api(i) => write!(f, "Api({i})"),
            Want::Stream(_) => f.write_str("Stream"),
            Want::Get(list, path, round) => write!(f, "Get({list:?}, {path:?}, {round})"),
            Want::Rest {
                post, path, key, ..
            } => write!(f, "Rest({post}, {path:?}, {key})"),
        }
    }
}

/// The code of a [`Got::Rest`] with status 0 for a close that surely did not go: no connection was made, or it waited too long.
pub const NOT_SENT: i64 = i64::MIN;

/// What comes back.
#[allow(clippy::large_enum_variant)] // moved once a connection; boxing would allocate
pub enum Got<L> {
    Api(usize, L),
    Stream(L),
    /// The body of a `GET` of the round written at this time.
    List(List, Ns, Vec<u8>),
    /// The exchange's answer to a [`Want::Rest`]: the HTTP status and, of a refusal, the exchange's code.
    Rest {
        key: u32,
        post: bool,
        status: u16,
        code: i64,
    },
    /// The same of a close or a cancel of the road's (`road.rs`) that the exchange surely did not carry out (429, 418, its
    /// overload), with the ms it said to stay away: the pause holds all of REST, and the core hears the refusal at once.
    Away {
        key: u32,
        status: u16,
        code: i64,
        ms: i64,
    },
    /// Not made; the exchange may have said how many ms to stay away (`Retry-After`).
    Failed(Want, i64),
}

/// Makes the links and asks over HTTPS, off the deciding thread. Neither call waits.
pub trait Maker {
    type Link: Link;
    /// The account that signs what [`Want::Rest`] carries, told once, before any want.
    fn signer(&mut self, account: &'static Account);
    /// `false` = not taken now; asked again later.
    fn want(&mut self, what: Want) -> bool;
    fn got(&mut self) -> Option<Got<Self::Link>>;
}
