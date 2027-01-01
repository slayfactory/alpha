//! `alpha-bot-guard <socket> <mark file> <room, $> [--clear-the-fired-mark]`: the safety program. `room` is what the bot's step
//! lets it hold. The key file is named by `ALPHA_BINANCE_KEY_FILE`. It says what it does on stderr. It asks the real exchange;
//! `--rest HOST:PORT --root-cert FILE` are a made one's, refused without `--made-exchange`.

use std::io;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use alpha_bot::types::{Ns, Usd, E8};
use alpha_bot_guard::{serve, Guard, Https, Mark};
use alpha_bot_hands::{keys, Tick};
use alpha_bot_net::clock::mono_ns;
use alpha_bot_net::http::{tls_config, tls_trusting, REST};
use alpha_bot_wire::num::parse_dec_cut;
use alpha_bot_wire::recover::KEY_HEADER;
use alpha_bot_wire::say;
use rustls::ClientConfig;

/// A person has looked at the account and lets the bot trade again.
const CLEAR: &str = "--clear-the-fired-mark";

/// The wall clock for the exchange's `timestamp`, the monotonic one for everything else.
fn now() -> Tick {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    Tick {
        at: since.map_or(0, |d| Ns::try_from(d.as_nanos()).unwrap_or(0)),
        mono: mono_ns(),
    }
}

/// The word without which no address but the exchange's is taken.
const MADE: &str = "--made-exchange";

/// Where the guard asks, and what it trusts there.
struct To {
    host: String,
    port: u16,
    tls: Arc<ClientConfig>,
}

/// The flags after the three arguments: (clear the mark, where to ask).
fn flags(mut args: impl Iterator<Item = String>) -> Result<(bool, To), String> {
    let (mut clear, mut made, mut rest, mut cert) = (false, false, None, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            CLEAR => clear = true,
            MADE => made = true,
            "--rest" => rest = Some(args.next().ok_or("--rest needs HOST:PORT")?),
            "--root-cert" => cert = Some(args.next().ok_or("--root-cert needs a file")?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if (rest.is_some() || cert.is_some()) && !made {
        return Err(format!(
            "another address than the exchange's is refused without {MADE}"
        ));
    }
    let (host, port) = match &rest {
        None => (REST.to_string(), 443),
        Some(at) => {
            let (host, port) = at.rsplit_once(':').ok_or("--rest needs HOST:PORT")?;
            let port = port.parse().map_err(|_| "--rest: not a port")?;
            (host.to_string(), port)
        }
    };
    let tls = match &cert {
        None => tls_config(),
        Some(file) => tls_trusting(std::fs::read(file).map_err(|e| format!("{file}: {e}"))?),
    };
    let tls = tls.map_err(|e| e.to_string())?;
    Ok((clear, To { host, port, tls }))
}

/// Two guards on one socket would leave one deaf, and a deaf one sells a living bot's lot. A socket's file with nobody behind
/// it refuses the connection.
fn alone(path: &std::path::Path) -> io::Result<()> {
    if UnixDatagram::unbound()?.connect(path).is_ok() {
        let what = "another guard answers on this socket: this one is not started";
        return Err(io::Error::new(io::ErrorKind::AddrInUse, what));
    }
    Ok(())
}

fn run(path: PathBuf, mark: PathBuf, room: Usd, clear: bool, to: To) -> io::Result<()> {
    alone(&path)?;
    let account = keys::from_env()?;
    let header = format!(
        "{KEY_HEADER}: {}\r\n",
        String::from_utf8_lossy(account.api_key())
    );
    let mut guard = Guard::new(
        Https::start(&to.host, to.port, to.tls, &header)?,
        account,
        room,
    );
    say!("guard: fires over {} $ and 1 %", room / E8);
    if clear {
        match std::fs::remove_file(&mark) {
            Ok(()) => say!("guard: the mark is cleared"),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    if let Some(kept) = Mark::load(&mark)? {
        say!(
            "guard: started again, run {} of the bot, fired {}, since {} ms",
            kept.run,
            kept.fired,
            kept.since_ms
        );
        guard.restore(kept, mono_ns());
    }
    let _ = std::fs::remove_file(&path);
    let socket = UnixDatagram::bind(&path)?;
    serve(&mut guard, &socket, &mark, now)
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (path, mark, room) = (args.next(), args.next(), args.next());
    let room = room
        .and_then(|r| parse_dec_cut(r.as_encoded_bytes()))
        .filter(|&r| r > 0);
    let rest = args.map(|a| a.to_string_lossy().into_owned());
    let (Some(path), Some(mark), Some(room), Ok((clear, to))) = (path, mark, room, flags(rest))
    else {
        say!("usage: alpha-bot-guard <socket path> <mark file> <room, $> [{CLEAR}] [{MADE} --rest HOST:PORT --root-cert FILE]");
        return ExitCode::FAILURE;
    };
    match run(path.into(), mark.into(), room, clear, to) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            say!("guard: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_guard_is_not_started_while_the_first_answers() {
        let path = std::env::temp_dir().join(format!("guard-alone-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert!(alone(&path).is_ok(), "no file");
        let first = UnixDatagram::bind(&path).unwrap();
        assert_eq!(
            alone(&path).map_err(|e| e.kind()),
            Err(io::ErrorKind::AddrInUse)
        );
        drop(first);
        assert!(alone(&path).is_ok(), "the file of a dead one");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn another_address_needs_the_word_for_a_made_exchange() {
        let read = |a: &[&str]| {
            flags(a.iter().map(|s| (*s).to_string())).map(|(c, t)| (c, t.host, t.port))
        };
        assert_eq!(read(&[]), Ok((false, REST.to_string(), 443)));
        assert_eq!(read(&[CLEAR]), Ok((true, REST.to_string(), 443)));
        assert!(read(&["--rest", "127.0.0.1:9"]).is_err());
        assert!(read(&["--root-cert", "x"]).is_err());
        let made = read(&[MADE, "--rest", "127.0.0.1:9", CLEAR]);
        assert_eq!(made, Ok((true, "127.0.0.1".to_string(), 9)));
    }
}
