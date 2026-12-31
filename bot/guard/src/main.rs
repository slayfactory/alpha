//! `alpha-bot-guard <socket> <mark file> <room, $> [--clear-the-fired-mark]`: the safety program. `room` is what the bot's step
//! lets it hold. The key file is named by `ALPHA_BINANCE_KEY_FILE`. It says what it does on stderr.

use std::io;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use alpha_bot::types::{Ns, Usd, E8};
use alpha_bot_guard::{serve, Guard, Https, Mark};
use alpha_bot_hands::{keys, Tick};
use alpha_bot_net::clock::mono_ns;
use alpha_bot_net::http::{tls_config, REST};
use alpha_bot_wire::num::parse_dec_cut;
use alpha_bot_wire::recover::KEY_HEADER;
use alpha_bot_wire::say;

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

fn run(path: PathBuf, mark: PathBuf, room: Usd, clear: bool) -> io::Result<()> {
    let account = keys::from_env()?;
    let header = format!(
        "{KEY_HEADER}: {}\r\n",
        String::from_utf8_lossy(account.api_key())
    );
    let tls = tls_config().map_err(io::Error::other)?;
    let mut guard = Guard::new(Https::start(REST, 443, tls, &header)?, account, room);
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
    let (path, mark, room, flag) = (args.next(), args.next(), args.next(), args.next());
    let clear = flag.as_ref().is_some_and(|f| f == CLEAR);
    let room = room
        .and_then(|r| parse_dec_cut(r.as_encoded_bytes()))
        .filter(|&r| r > 0);
    let good = clear || flag.is_none();
    let (Some(path), Some(mark), Some(room), true, None) = (path, mark, room, good, args.next())
    else {
        say!("usage: alpha-bot-guard <socket path> <mark file> <room, $> [{CLEAR}]");
        return ExitCode::FAILURE;
    };
    match run(path.into(), mark.into(), room, clear) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            say!("guard: {e}");
            ExitCode::FAILURE
        }
    }
}
