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
/// Coins named in one pulse.
pub const COINS: usize = 32;
const NAME: usize = 24;
/// Time, run, count.
const HEAD: usize = 17;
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

/// A pulse: the time of its sending, the number of the bot's run and the names of the coins the bot has orders or coins in.
pub fn write(
    out: &mut [u8; BEAT_MAX],
    at: Ns,
    run: u64,
    coins: impl Iterator<Item = Symbol>,
) -> usize {
    let (head, rest) = out.split_at_mut(HEAD);
    let mut n = 0_u8;
    for symbol in coins {
        let mut one = [0; NAME];
        let name = symbol.as_bytes();
        let Some(to) = one.get_mut(..name.len()) else {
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
            break;
        };
        to.copy_from_slice(&one);
        n += 1;
    }
    if let Some((time, rest)) = head.split_at_mut_checked(8) {
        time.copy_from_slice(&at.to_le_bytes());
        if let Some((to, count)) = rest.split_at_mut_checked(8) {
            to.copy_from_slice(&run.to_le_bytes());
            count.fill(n);
        }
    }
    HEAD + usize::from(n) * NAME
}

/// `(time, run, names)` of a pulse; `None` = not one.
pub fn read(beat: &[u8]) -> Option<(Ns, u64, impl Iterator<Item = &[u8]>)> {
    let (time, rest) = beat.split_first_chunk::<8>()?;
    let (run, rest) = rest.split_first_chunk::<8>()?;
    let (&n, names) = rest.split_first()?;
    (names.len() == usize::from(n) * NAME).then(|| {
        let names = names
            .chunks_exact(NAME)
            .map(|c| c.split(|&b| b == 0).next().unwrap_or(&[]));
        (Ns::from_le_bytes(*time), u64::from_le_bytes(*run), names)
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
