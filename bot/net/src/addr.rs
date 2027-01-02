//! Names resolved at the start and kept, so that a name server that does not answer holds nobody: a kept name is given at once and
//! asked again beside. Only a name never answered waits.
//!
//! Each connection to a name gets an address none of the last few got: a queue at one of the exchange's doors then holds one of our
//! lines, not all of them, and an address that did not take a connection is not tried again at once.

use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// A kept name is asked again after this.
const AGAIN: Duration = Duration::from_secs(30);
/// So many addresses given last are passed over: as many lines as we may hold to one name (eight of prices and the account's).
const APART: usize = 12;

struct Kept {
    host: String,
    port: u16,
    addrs: Vec<SocketAddr>,
    at: Instant,
    /// A question is in the air: one at most, however long the server says nothing.
    asking: bool,
    /// The addresses given last, the oldest first.
    given: Vec<SocketAddr>,
}

impl Kept {
    /// An address not given lately; when all were, the one given longest ago. Those of `not` are passed over while there is
    /// another.
    fn take(&mut self, not: &[SocketAddr]) -> Option<SocketAddr> {
        let given = &self.given;
        let last = |a: &SocketAddr| given.iter().rposition(|g| g == a);
        let a = *self
            .addrs
            .iter()
            .min_by_key(|a| (not.contains(a), last(a).map_or(0, |at| at + 1)))?;
        self.given.retain(|g| *g != a);
        if self.given.len() == APART {
            self.given.remove(0);
        }
        self.given.push(a);
        Some(a)
    }
}

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

fn kept() -> MutexGuard<'static, Vec<Kept>> {
    KEPT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Every address the name has now, one kind.
pub fn resolve(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    let mut addrs: Vec<SocketAddr> = (host, port).to_socket_addrs()?.collect();
    let Some(v4) = addrs.first().map(SocketAddr::is_ipv4) else {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no address"));
    };
    // each address is used in its turn: only those of the first one's kind (v4, v6), the machine may have no road to the other
    addrs.retain(|a| a.is_ipv4() == v4);
    Ok(addrs)
}

fn is(k: &Kept, host: &str, port: u16) -> bool {
    k.port == port && k.host == host
}

/// The address to connect to.
pub fn of(host: &str, port: u16) -> io::Result<SocketAddr> {
    of_apart(host, port, None)
}

/// [`of`], not `not` while the name has another address: a line's twin stands elsewhere.
pub fn of_apart(host: &str, port: u16, not: Option<SocketAddr>) -> io::Result<SocketAddr> {
    of_avoiding(host, port, not.as_slice())
}

/// [`of`], none of `not` while the name has another address.
pub fn of_avoiding(host: &str, port: u16, not: &[SocketAddr]) -> io::Result<SocketAddr> {
    if let Some(k) = kept().iter_mut().find(|k| is(k, host, port)) {
        if !k.asking && k.at.elapsed() >= AGAIN {
            k.asking = true;
            let (host, port) = (k.host.clone(), k.port);
            let spawned = thread::Builder::new()
                .name("resolve".into())
                .spawn(move || again(&host, port));
            k.asking = spawned.is_ok();
        }
        if let Some(a) = k.take(not) {
            return Ok(a);
        }
    }
    keep(host, port, resolve(host, port)?);
    let mut all = kept();
    let k = all.iter_mut().find(|k| is(k, host, port));
    k.and_then(|k| k.take(not))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no address"))
}

fn keep(host: &str, port: u16, addrs: Vec<SocketAddr>) {
    let mut all = kept();
    match all.iter_mut().find(|k| is(k, host, port)) {
        Some(k) => (k.addrs, k.at, k.asking) = (addrs, Instant::now(), false),
        None => all.push(Kept {
            host: host.to_string(),
            port,
            addrs,
            at: Instant::now(),
            asking: false,
            given: Vec::new(),
        }),
    }
}

/// A failed question leaves the kept addresses.
fn again(host: &str, port: u16) {
    match resolve(host, port) {
        Ok(addrs) => keep(host, port, addrs),
        Err(_) => {
            if let Some(k) = kept().iter_mut().find(|k| is(k, host, port)) {
                (k.asking, k.at) = (false, Instant::now());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_answered_once_is_given_without_asking() {
        let real = of("localhost", 1).unwrap();
        assert!(real.ip().is_loopback());
        // a name no server knows, but kept: given at once
        keep("no-such-name.invalid", 2, vec![real]);
        assert_eq!(of("no-such-name.invalid", 2).unwrap(), real);
    }

    #[test]
    fn two_lines_to_one_name_stand_on_two_addresses() {
        let (host, port) = ("no-such-name-either.invalid", 3);
        let of_port = |p: u16| SocketAddr::from(([127, 0, 0, 1], p));
        keep(host, port, [1, 2, 3].map(of_port).to_vec());
        let got = [(); 3].map(|()| of(host, port).unwrap());
        assert_eq!(got, [1, 2, 3].map(of_port), "a line on a taken address");
        // the first line is made again, and meanwhile the server has answered anew: not on the other lines' addresses
        keep(host, port, [3, 2, 4].map(of_port).to_vec());
        assert_eq!(of(host, port).unwrap(), of_port(4));
        // all were given lately: the one given longest ago
        assert_eq!(of(host, port).unwrap(), of_port(2));
    }

    #[test]
    fn a_twin_is_not_given_its_lines_address() {
        let (host, port) = ("no-such-name-twin.invalid", 4);
        let of_port = |p: u16| SocketAddr::from(([127, 0, 0, 1], p));
        keep(host, port, [1, 2].map(of_port).to_vec());
        let mine = of(host, port).unwrap();
        for _ in 0..4 {
            assert_ne!(of_apart(host, port, Some(mine)).unwrap(), mine);
        }
        // one address alone is given all the same
        keep(host, port, vec![mine]);
        assert_eq!(of_apart(host, port, Some(mine)).unwrap(), mine);
    }
}
