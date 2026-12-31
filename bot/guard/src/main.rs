//! `alpha-bot-guard <socket>`: the safety program. The key file is named by `ALPHA_BINANCE_KEY_FILE`. It says what it does on
//! stderr.

use std::io;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use alpha_bot::types::Ns;
use alpha_bot_guard::{Guard, Rest};
use alpha_bot_hands::pulse::{Reply, BEAT_MAX};
use alpha_bot_hands::{keys, Tick};
use alpha_bot_net::clock::mono_ns;
use alpha_bot_net::http::{tls_config, Client, REST};
use alpha_bot_wire::recover::KEY_HEADER;

struct Https {
    header: String,
    client: Option<Client>,
}

impl Rest for Https {
    fn call(&mut self, method: &str, path: &str) -> io::Result<(u16, Vec<u8>)> {
        let mut last = io::Error::other("no connection");
        // a kept connection may have been closed: once more on a new one, but never twice an order
        for _ in 0..if method == "POST" { 1 } else { 2 } {
            if self.client.is_none() {
                let tls = tls_config().map_err(io::Error::other)?;
                self.client = Some(Client::connect(REST, tls)?);
            }
            let Some(client) = self.client.as_mut() else {
                break;
            };
            match client.request(method, path, &self.header) {
                Ok(answer) => return Ok(answer),
                Err(e) => {
                    self.client = None;
                    last = e;
                }
            }
        }
        Err(last)
    }
}

/// The wall clock for the exchange's `timestamp`, the monotonic one for everything else.
fn now() -> Tick {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    Tick {
        at: since.map_or(0, |d| Ns::try_from(d.as_nanos()).unwrap_or(0)),
        mono: mono_ns(),
    }
}

fn run(path: PathBuf) -> io::Result<()> {
    let account = keys::from_env()?;
    let header = format!(
        "{KEY_HEADER}: {}\r\n",
        String::from_utf8_lossy(account.api_key())
    );
    let mut guard = Guard::new(
        Https {
            header,
            client: None,
        },
        account,
    );
    let _ = std::fs::remove_file(&path);
    let socket = UnixDatagram::bind(&path)?;
    socket.set_read_timeout(Some(Duration::from_millis(20)))?;
    let mut beat = [0; BEAT_MAX];
    loop {
        // every pulse that waits is read before the silence is judged
        while let Ok((n, from)) = socket.recv_from(&mut beat) {
            if let Some(reply) = guard.beat(beat.get(..n).unwrap_or(&[]), mono_ns()) {
                let byte = [u8::from(reply == Reply::Fired)];
                if let Some(bot) = from.as_pathname() {
                    let _ = socket.send_to(&byte, bot);
                }
            }
            socket.set_nonblocking(true)?;
        }
        socket.set_nonblocking(false)?;
        guard.tick(now(), &mut |said| eprintln!("guard: {said:?}"));
    }
}

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: alpha-bot-guard <socket path>");
        return ExitCode::FAILURE;
    };
    match run(path.into()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("guard: {e}");
            ExitCode::FAILURE
        }
    }
}
