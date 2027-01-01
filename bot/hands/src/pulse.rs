//! The bot's pulse to the safety program (`bot/guard`) and back: datagrams on a Unix socket of one machine.
//!
//! **How the two never sell the same coins.** The guard sells only after [`SILENCE_NS`] without a pulse. The bot sends nothing when its
//! own last pulse is older than [`FENCE_NS`] (it has stalled): it stays fenced until the guard answers that it has not fired. A guard
//! that has fired answers so to every later pulse, and the bot stays fenced for good. So a bot that was only late cannot send beside
//! the guard: whatever it sent last left at least `SILENCE_NS - FENCE_NS` before the guard's first request.

use std::io;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};

use alpha_bot::types::Ns;
use alpha_bot_wire::Symbol;

/// Between two pulses.
pub const BEAT_NS: Ns = 100_000_000;
/// The bot's own limit: a pulse older than this fences it.
pub const FENCE_NS: Ns = 700_000_000;
/// The guard's limit (spec 16A.13).
pub const SILENCE_NS: Ns = 1_000_000_000;
/// Coins named in one pulse: 64 lots and 64 entries, each on a coin of its own.
pub const COINS: usize = 128;
const NAME: usize = 24;
/// Time, run, count, and whether names were left out.
const HEAD: usize = 18;
/// Bytes of a pulse at most.
pub const BEAT_MAX: usize = HEAD + COINS * NAME;

/// What the guard answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Pulse heard, nothing done.
    Well,
    /// It has cancelled and sold, or is doing so.
    Fired,
}

/// How a pulse went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beat {
    Sent,
    /// Not taken now: the guard does not read.
    Full,
    /// No guard is there.
    Gone,
}

/// The bot's end. Neither call waits or allocates.
pub trait Pulse {
    /// `false` = no guard is asked for (a test): the bot is never fenced.
    fn guarded(&self) -> bool {
        true
    }
    fn beat(&mut self, beat: &[u8]) -> Beat;
    fn reply(&mut self) -> Option<Reply>;
}

/// No safety program.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoGuard;

impl Pulse for NoGuard {
    fn guarded(&self) -> bool {
        false
    }
    fn beat(&mut self, _: &[u8]) -> Beat {
        Beat::Sent
    }
    fn reply(&mut self) -> Option<Reply> {
        None
    }
}

/// A pulse: the time of its sending, the number of the bot's run and the names of the coins the bot has orders or coins in, each
/// once. Returns its bytes and whether it is **whole**: a pulse that had no room for a name says so, and the guard takes no coin
/// for a stranger's by it.
pub fn write(
    out: &mut [u8; BEAT_MAX],
    at: Ns,
    run: u64,
    coins: impl Iterator<Item = Symbol>,
) -> (usize, bool) {
    let (head, rest) = out.split_at_mut(HEAD);
    let (mut n, mut whole) = (0_u8, true);
    for symbol in coins {
        let mut one = [0; NAME];
        let name = symbol.as_bytes();
        let Some(to) = one.get_mut(..name.len()) else {
            whole = false;
            continue;
        };
        to.copy_from_slice(name);
        // each once: a coin held and ordered takes one place
        let at = usize::from(n) * NAME;
        if rest
            .get(..at)
            .is_some_and(|w| w.chunks_exact(NAME).any(|c| c == one))
        {
            continue;
        }
        let Some(to) = rest.get_mut(at..at + NAME) else {
            whole = false;
            continue;
        };
        to.copy_from_slice(&one);
        n += 1;
    }
    if let Some((time, rest)) = head.split_at_mut_checked(8) {
        time.copy_from_slice(&at.to_le_bytes());
        if let Some((to, last)) = rest.split_at_mut_checked(8) {
            to.copy_from_slice(&run.to_le_bytes());
            if let [count, cut] = last {
                (*count, *cut) = (n, u8::from(!whole));
            }
        }
    }
    (HEAD + usize::from(n) * NAME, whole)
}

/// What a pulse says.
pub struct Said<'a> {
    pub at: Ns,
    pub run: u64,
    /// Every coin of the bot's is named.
    pub whole: bool,
    names: &'a [u8],
}

impl<'a> Said<'a> {
    pub fn names(&self) -> impl Iterator<Item = &'a [u8]> {
        self.names
            .chunks_exact(NAME)
            .map(|c| c.split(|&b| b == 0).next().unwrap_or(&[]))
    }
}

/// `None` = not a pulse.
pub fn read(beat: &[u8]) -> Option<Said<'_>> {
    let (time, rest) = beat.split_first_chunk::<8>()?;
    let (run, rest) = rest.split_first_chunk::<8>()?;
    let (&[n, cut], names) = rest.split_first_chunk::<2>()?;
    (names.len() == usize::from(n) * NAME).then(|| Said {
        at: Ns::from_le_bytes(*time),
        run: u64::from_le_bytes(*run),
        whole: cut == 0,
        names,
    })
}

/// The bot's end over a Unix datagram socket, and the guard's path.
pub struct Socket(UnixDatagram, PathBuf);

impl Socket {
    /// `own` is made anew; `guard` is the guard's socket.
    pub fn open(own: &Path, guard: &Path) -> io::Result<Socket> {
        let _ = std::fs::remove_file(own);
        let s = UnixDatagram::bind(own)?;
        s.set_nonblocking(true)?;
        s.connect(guard)?;
        Ok(Socket(s, guard.to_path_buf()))
    }
}

impl Pulse for Socket {
    fn beat(&mut self, beat: &[u8]) -> Beat {
        match self.0.send(beat) {
            Ok(_) => Beat::Sent,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Beat::Full,
            Err(_) => {
                // the guard may have been started again: after a refused send the system forgets whom it spoke to, so the path
                // is kept here
                let _ = self.0.connect(&self.1);
                Beat::Gone
            }
        }
    }

    fn reply(&mut self) -> Option<Reply> {
        let mut one = [0_u8; 1];
        match self.0.recv(&mut one) {
            Ok(1) => Some(if one == [1] {
                Reply::Fired
            } else {
                Reply::Well
            }),
            _ => None,
        }
    }
}
