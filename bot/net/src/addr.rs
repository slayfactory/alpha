//! Names resolved at the start and kept, so that a name server that does not answer holds nobody: a kept name is given at once and
//! asked again beside. Only a name never answered waits.

use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// A kept name is asked again after this.
const AGAIN: Duration = Duration::from_secs(30);

struct Kept {
    host: String,
    port: u16,
    addrs: Vec<SocketAddr>,
    at: Instant,
    /// A question is in the air: one at most, however long the server says nothing.
    asking: bool,
    /// Which of the addresses is given.
    next: usize,
}

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

fn kept() -> MutexGuard<'static, Vec<Kept>> {
    KEPT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn resolve(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    let addrs: Vec<SocketAddr> = (host, port).to_socket_addrs()?.collect();
    if addrs.is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no address"));
    }
    Ok(addrs)
}

fn is(k: &Kept, host: &str, port: u16) -> bool {
    k.port == port && k.host == host
}

/// The address to connect to.
pub fn of(host: &str, port: u16) -> io::Result<SocketAddr> {
    if let Some(k) = kept().iter_mut().find(|k| is(k, host, port)) {
        if !k.asking && k.at.elapsed() >= AGAIN {
            k.asking = true;
            let (host, port) = (k.host.clone(), k.port);
            let spawned = thread::Builder::new()
                .name("resolve".into())
                .spawn(move || again(&host, port));
            k.asking = spawned.is_ok();
        }
        if let Some(&a) = k.addrs.get(k.next % k.addrs.len().max(1)) {
            return Ok(a);
        }
    }
    let addrs = resolve(host, port)?;
    let first = addrs.first().copied();
    keep(host, port, addrs);
    first.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no address"))
}

/// The address given last did not take the connection: the name's next one is given.
pub fn failed(host: &str, port: u16) {
    if let Some(k) = kept().iter_mut().find(|k| is(k, host, port)) {
        k.next = k.next.wrapping_add(1);
    }
}

fn keep(host: &str, port: u16, addrs: Vec<SocketAddr>) {
    let mut all = kept();
    let new = Kept {
        host: host.to_string(),
        port,
        addrs,
        at: Instant::now(),
        asking: false,
        next: 0,
    };
    match all.iter_mut().find(|k| is(k, host, port)) {
        Some(k) => *k = new,
        None => all.push(new),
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
}
