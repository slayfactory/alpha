//! The real [`Rest`]: a thread and a connection to each lane.

use std::io;
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use alpha_bot_net::http::Client;
use rustls::ClientConfig;

use crate::{Answer, Lane, Rest, LANES};

/// No wait (to connect, to write, to read) is longer than this.
const WAIT: Duration = Duration::from_secs(2);
/// An answer is whole within this of the request, or the line is dropped: one that comes byte by byte holds no lane.
const WHOLE: Duration = Duration::from_secs(3);
/// A connection idle this long is made anew: a kept one may have been closed, and a close is not sent twice.
const IDLE: Duration = Duration::from_secs(5);

type Done = (Lane, io::Result<Answer>);

pub struct Https {
    lanes: Vec<SyncSender<(&'static str, String)>>,
    done: Receiver<Done>,
}

struct Lines {
    host: String,
    port: u16,
    tls: Arc<ClientConfig>,
    /// Whole header lines; the key's one is written to no log.
    header: String,
}

impl Https {
    pub fn start(host: &str, port: u16, tls: Arc<ClientConfig>, header: &str) -> io::Result<Https> {
        let (give, done) = channel::<Done>();
        // the name is asked now, not when there is something to sell
        let _ = alpha_bot_net::addr::of(host, port);
        let mut lanes = Vec::new();
        for i in 0..LANES {
            let (to, asked) = sync_channel::<(&'static str, String)>(1);
            let lines = Lines {
                host: host.to_string(),
                port,
                tls: tls.clone(),
                header: header.to_string(),
            };
            let give = give.clone();
            thread::Builder::new()
                .name(format!("guard-{i}"))
                .spawn(move || lines.run(Lane::at(i), &asked, &give))?;
            lanes.push(to);
        }
        Ok(Https { lanes, done })
    }
}

impl Lines {
    fn run(&self, lane: Lane, asked: &Receiver<(&'static str, String)>, give: &Sender<Done>) {
        let mut kept: Option<(Client, Instant)> = None;
        for (method, path) in asked {
            if kept.as_ref().is_some_and(|k| k.1.elapsed() > IDLE) {
                kept = None;
            }
            let answer = self.call(&mut kept, method, &path);
            if give.send((lane, answer)).is_err() {
                return;
            }
        }
    }

    fn call(
        &self,
        kept: &mut Option<(Client, Instant)>,
        method: &str,
        path: &str,
    ) -> io::Result<Answer> {
        // once more on a new connection, but never twice an order
        for again in [method != "POST", false] {
            let (mut client, new) = match kept.take() {
                Some((client, _)) => (client, false),
                None => {
                    let tls = self.tls.clone();
                    let mut client = Client::connect_within(&self.host, self.port, tls, WAIT)?;
                    client.whole = Some(WHOLE);
                    (client, true)
                }
            };
            match client.request(method, path, &self.header) {
                Ok((status, body)) => {
                    let answer = Answer {
                        status,
                        body,
                        used_weight: client.used_weight,
                        retry_after: client.retry_after,
                    };
                    *kept = Some((client, Instant::now()));
                    return Ok(answer);
                }
                Err(e) if new || !again => return Err(e),
                Err(_) => {}
            }
        }
        Err(io::Error::other("no connection"))
    }
}

impl Rest for Https {
    fn start(&mut self, lane: Lane, method: &'static str, path: String) {
        // the guard starts nothing on a lane that has not answered, so the one place of the channel is free
        if let Some(to) = self.lanes.get(lane.index()) {
            let _ = to.try_send((method, path));
        }
    }

    fn done(&mut self) -> Option<Done> {
        self.done.try_recv().ok()
    }
}
