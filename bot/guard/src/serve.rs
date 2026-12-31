//! The guard's loop over its socket.

use std::io;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;

use alpha_bot_hands::pulse::{Reply, BEAT_MAX};
use alpha_bot_hands::Tick;
use alpha_bot_wire::say;

use crate::{Guard, Mark, Rest};

/// Between two turns: what a close waits for after the read that shows it, at most.
const TURN: Duration = Duration::from_millis(2);
/// Between two tries of a write that failed.
const DISK_AGAIN: Duration = Duration::from_millis(100);

/// Runs until the process ends. `socket` is bound; `mark` is the guard's own file.
pub fn serve<R: Rest>(
    guard: &mut Guard<R>,
    socket: &UnixDatagram,
    mark: &Path,
    mut clock: impl FnMut() -> Tick,
) -> io::Result<()> {
    socket.set_nonblocking(true)?;
    let mut beat = [0; BEAT_MAX];
    let marks = writer(mark.to_path_buf())?;
    loop {
        // the time of this turn is taken before the pulses are read: a pause after it is not taken for the bot's silence
        let at = clock();
        // every pulse that waits is read before the silence is judged; a signal does not end the reading
        loop {
            match socket.recv_from(&mut beat) {
                Ok((n, from)) => {
                    let beat = beat.get(..n).unwrap_or(&[]);
                    if let (Some(reply), Some(bot)) =
                        (guard.beat(beat, clock().mono), from.as_pathname())
                    {
                        let _ = socket.send_to(&[u8::from(reply == Reply::Fired)], bot);
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        guard.tick(at, &mut |said| say!("guard: {said:?}"));
        if let Some(new) = guard.unsaved() {
            // the writer is gone only if it panicked: the mark stays unsaved and the guard goes on
            if marks.send(new).is_ok() {
                guard.saved();
            }
        }
        std::thread::sleep(TURN);
    }
}

/// The mark's own thread: a disk that hangs or is slow holds no close. The newest mark is written, until it is on disk.
fn writer(path: PathBuf) -> io::Result<Sender<Mark>> {
    let (to, marks) = channel::<Mark>();
    std::thread::Builder::new()
        .name("guard-mark".into())
        .spawn(move || {
            let mut disk_well = true;
            while let Ok(mut mark) = marks.recv() {
                loop {
                    mark = marks.try_iter().last().unwrap_or(mark);
                    match mark.save(&path) {
                        Ok(()) => break,
                        // said once
                        Err(e) => {
                            if std::mem::replace(&mut disk_well, false) {
                                say!("guard: ALARM: the mark is not on disk: {e}");
                            }
                            std::thread::sleep(DISK_AGAIN);
                        }
                    }
                }
                disk_well = true;
            }
        })?;
    Ok(to)
}
