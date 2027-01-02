//! What each line of the feed brought, second by second (`lines-DATE.tsv`). The first thread only counts, into memory made at the
//! start, and pushes one record a line a second: a second with nothing on a line is not written. The disk thread adds what the
//! kernel says of the line's socket (`TCP_INFO`), on a second handle of it that the slow thread hands over.
//!
//! A print counts for every line that brought it, a print of a contract that is not ours too; `first` counts only the prints whose
//! copy was the first and that went on to the core.

use std::net::{SocketAddr, TcpStream};

/// Bits of a value kept by its bucket: 16 buckets to each doubling, 6 % wide.
const SUB: u32 = 4;
const BUCKETS: usize = 29 << SUB;
/// Sockets of a slot kept while the first thread has not yet taken them.
const WAITING: usize = 4;

/// A stretch of time as microseconds: below nothing is nothing.
pub fn us(ns: i64) -> u32 {
    u32::try_from(ns.max(0) / 1_000).unwrap_or(u32::MAX)
}

fn bucket(v: u32) -> usize {
    let b = if v < 1 << SUB {
        v
    } else {
        let shift = v.ilog2() - SUB;
        (shift << SUB) + (v >> shift)
    };
    usize::try_from(b).unwrap_or(0)
}

/// The middle of a bucket.
fn middle(b: usize) -> u32 {
    let b = u32::try_from(b).unwrap_or(0);
    if b < 2 << SUB {
        return b;
    }
    let shift = (b >> SUB) - 1;
    ((b - (shift << SUB)) << shift) + (1 << shift) / 2
}

struct Histogram {
    n: Box<[u32]>,
    /// The buckets touched since the last clearing: `lo..hi`.
    lo: usize,
    hi: usize,
    count: u32,
    max: u32,
}

impl Histogram {
    fn new() -> Histogram {
        Histogram {
            n: vec![0; BUCKETS].into_boxed_slice(),
            lo: BUCKETS,
            hi: 0,
            count: 0,
            max: 0,
        }
    }

    fn add(&mut self, v: u32) {
        let b = bucket(v);
        if let Some(n) = self.n.get_mut(b) {
            *n += 1;
            self.lo = self.lo.min(b);
            self.hi = self.hi.max(b + 1);
            self.count += 1;
            self.max = self.max.max(v);
        }
    }

    /// The value at `percent` of what was added, by the nearest rank.
    fn at(&self, percent: u32) -> u32 {
        let rank = (u64::from(self.count) * u64::from(percent))
            .div_ceil(100)
            .max(1);
        let mut below = 0;
        for b in self.lo..self.hi {
            below += u64::from(self.n.get(b).copied().unwrap_or(0));
            if below >= rank {
                return middle(b).min(self.max);
            }
        }
        self.max
    }

    fn clear(&mut self) {
        if let Some(n) = self.n.get_mut(self.lo..self.hi) {
            n.fill(0);
        }
        (self.lo, self.hi, self.count, self.max) = (BUCKETS, 0, 0, 0);
    }
}

/// One line's second as the first thread counts it.
pub struct Tally {
    late: Histogram,
    wait: Histogram,
    prints: u32,
    first: u32,
    bytes: u64,
    changes: u16,
}

/// What a line asks for: ours, every contract (`lines full+ours`), or a group of ours (`lines split N`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listen {
    Ours,
    Full,
    Group(u8),
}

/// One line's second, as the record carries it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineSec {
    /// Second of the exchange's clock in which it was heard.
    pub sec: i64,
    pub slot: u8,
    pub listen: Listen,
    /// Our end of the line's socket; 0 = no line stands.
    pub port: u16,
    /// Times the line was replaced, lost or silent.
    pub changes: u16,
    pub prints: u32,
    pub first: u32,
    /// `first` of all lines in this second; of a group's line, of the group's two.
    pub first_all: u32,
    pub bytes: u32,
    /// From the exchange's `T` to the kernel's receive stamp: 50, 90, 99 %, the most.
    pub late_us: [u32; 4],
    /// From the kernel's receive stamp to our read: 50, 99 %, the most.
    pub wait_us: [u32; 3],
}

impl Default for Tally {
    fn default() -> Tally {
        Tally {
            late: Histogram::new(),
            wait: Histogram::new(),
            prints: 0,
            first: 0,
            bytes: 0,
            changes: 0,
        }
    }
}

impl Tally {
    pub fn print(&mut self, late_us: u32, wait_us: u32) {
        self.prints += 1;
        self.late.add(late_us);
        self.wait.add(wait_us);
    }

    pub fn first(&mut self) {
        self.first += 1;
    }

    pub fn firsts(&self) -> u32 {
        self.first
    }

    pub fn bytes(&mut self, n: u64) {
        self.bytes += n;
    }

    pub fn change(&mut self) {
        self.changes = self.changes.saturating_add(1);
    }

    /// The second's record, and the count starts anew; `None` = there was nothing.
    pub fn take(
        &mut self,
        sec: i64,
        slot: u8,
        listen: Listen,
        port: u16,
        first_all: u32,
    ) -> Option<LineSec> {
        if self.prints == 0 && self.bytes == 0 && self.changes == 0 {
            return None;
        }
        let (late, wait) = (&self.late, &self.wait);
        let line = LineSec {
            sec,
            slot,
            listen,
            port,
            changes: self.changes,
            prints: self.prints,
            first: self.first,
            first_all,
            bytes: u32::try_from(self.bytes).unwrap_or(u32::MAX),
            late_us: [late.at(50), late.at(90), late.at(99), late.max],
            wait_us: [wait.at(50), wait.at(99), wait.max],
        };
        self.late.clear();
        self.wait.clear();
        (self.prints, self.first, self.bytes, self.changes) = (0, 0, 0, 0);
        Some(line)
    }
}

pub const HEAD: &str = "time_utc\tline\tlisten\taddress\tprints\tfirst\tfirst_share\tbytes\tlate_p50_ms\tlate_p90_ms\tlate_p99_ms\tlate_max_ms\tsock_p50_us\tsock_p99_us\tsock_max_us\treconnects\tooo\trcv_space";

/// What the kernel says of a line: the segments that came out of order since the last reading, and the receive window.
#[derive(Clone, Copy, Debug)]
pub struct Kernel {
    pub address: SocketAddr,
    pub ooo: u32,
    pub rcv_space: u32,
}

/// A line of the file.
pub fn row(l: &LineSec, kernel: Option<Kernel>) -> String {
    let of_day = l.sec.rem_euclid(86_400);
    let ms = |us: u32| f64::from(us) / 1000.0;
    let share = if l.first_all > 0 {
        f64::from(l.first) / f64::from(l.first_all)
    } else {
        0.0
    };
    let [p50, p90, p99, most] = l.late_us;
    let [s50, s99, smost] = l.wait_us;
    let address = kernel.map_or_else(|| "-".to_string(), |k| k.address.to_string());
    let tcp = kernel.map_or_else(
        || "-\t-".to_string(),
        |k| format!("{}\t{}", k.ooo, k.rcv_space),
    );
    format!(
        "{:02}:{:02}:{:02}\t{}\t{}\t{address}\t{}\t{}\t{share:.3}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{s50}\t{s99}\t{smost}\t{}\t{tcp}",
        of_day / 3600,
        of_day / 60 % 60,
        of_day % 60,
        l.slot,
        match l.listen {
            Listen::Ours => "ours".into(),
            Listen::Full => "full".into(),
            Listen::Group(g) => format!("g{g}"),
        },
        l.prints,
        l.first,
        l.bytes,
        ms(p50),
        ms(p90),
        ms(p99),
        ms(most),
        l.changes,
    )
}

/// A second handle of a line's socket, for the disk thread to ask the kernel of.
pub struct Socket {
    pub slot: u8,
    /// Our end's port: the name the first thread's record gives the line.
    pub port: u16,
    pub address: SocketAddr,
    pub sock: TcpStream,
}

struct Held {
    socket: Socket,
    ooo: u32,
}

#[derive(Default)]
struct Slot {
    now: Option<Held>,
    waiting: Vec<Socket>,
}

/// The sockets of every slot, as the disk thread holds them.
#[derive(Default)]
pub struct Sockets(Vec<Slot>);

impl Sockets {
    pub fn add(&mut self, socket: Socket) {
        let i = usize::from(socket.slot);
        if self.0.len() <= i {
            self.0.resize_with(i + 1, Slot::default);
        }
        if let Some(s) = self.0.get_mut(i) {
            if s.waiting.len() >= WAITING {
                s.waiting.remove(0);
            }
            s.waiting.push(socket);
        }
    }

    /// Is the line of this name here?
    pub fn knows(&self, slot: u8, port: u16) -> bool {
        self.0.get(usize::from(slot)).is_some_and(|s| {
            s.now.as_ref().is_some_and(|h| h.socket.port == port)
                || s.waiting.iter().any(|w| w.port == port)
        })
    }

    /// What the kernel says of the slot's line; the sockets before it are let go.
    pub fn ask(&mut self, slot: u8, port: u16) -> Option<Kernel> {
        let s = self.0.get_mut(usize::from(slot))?;
        if let Some(at) = s.waiting.iter().position(|w| w.port == port) {
            let socket = s.waiting.remove(at);
            s.waiting.drain(..at);
            s.now = Some(Held { socket, ooo: 0 });
        }
        let held = s.now.as_mut().filter(|h| h.socket.port == port)?;
        let (ooo, rcv_space) = crate::conn::tcp_info(&held.socket.sock).unwrap_or((held.ooo, 0));
        let since = ooo.saturating_sub(held.ooo);
        held.ooo = ooo;
        Some(Kernel {
            address: held.socket.address,
            ooo: since,
            rcv_space,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bucket_is_within_its_sixteenth() {
        for v in (0..5_000).chain([1 << 20, 3_000_000, u32::MAX]) {
            let m = middle(bucket(v));
            assert!(m.abs_diff(v) <= v / 16, "{v} {m}");
        }
        assert!(bucket(u32::MAX) < BUCKETS);
    }

    #[test]
    fn a_second_sums_and_starts_anew() {
        let mut t = Tally::default();
        assert_eq!(t.take(7, 0, Listen::Ours, 1, 0), None);
        for v in 1..=100 {
            t.print(v * 10, v);
        }
        t.first();
        t.first();
        t.bytes(700);
        let l = t.take(7, 1, Listen::Full, 5, 8).unwrap();
        assert_eq!((l.prints, l.first, l.first_all, l.bytes), (100, 2, 8, 700));
        let near = |got: u32, want: u32| got.abs_diff(want) <= want / 16;
        assert!(near(l.late_us[0], 500) && near(l.late_us[1], 900) && near(l.late_us[2], 990));
        assert_eq!((l.late_us[3], l.wait_us[2]), (1_000, 100));
        let written = row(&l, None);
        assert_eq!(written.split('\t').count(), HEAD.split('\t').count());
        assert!(
            written.starts_with("00:00:07\t1\tfull\t-\t100\t2\t0.250\t700\t"),
            "{written}"
        );
        assert_eq!(t.take(8, 1, Listen::Full, 5, 0), None);
        t.print(3, 3);
        let l = t.take(9, 1, Listen::Group(3), 5, 0).unwrap();
        assert_eq!(l.late_us, [3, 3, 3, 3]);
        assert_eq!(row(&l, None).split('\t').nth(2), Some("g3"));
    }
}
