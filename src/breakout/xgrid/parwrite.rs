//! TK-1115 phase-2 tail: a file written as pieces. The table files of a window are tens of MB of fixed-size rows; encoding them on one thread into one buffer and writing the buffer was the serial end of the
//! window (0.25–0.7 s of one thread while seven idle). A file is cut into pieces (byte ranges of about 1 MiB); `threads` workers take the pieces one by one, each encodes its piece into a buffer of its own that it
//! keeps (no fresh memory per piece) and writes it at its offset (`pwrite`). The bytes of the file are those of the same rows encoded in order — the pieces tile the file and every piece is a function of its
//! own rows only; a gap between the pieces is a hole of the file (zeros, `set_len` first).

use std::fs::File;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

/// Bytes of one piece when the caller has no reason for another size.
pub(super) const PIECE: usize = 1 << 20;

/// Below this many bytes a file is written by the calling thread: a thread costs more than it saves, and the single-table hook already runs one table per variant thread.
pub(super) const PAR_MIN: usize = 8 << 20;

/// How a file is written: the workers, the size of a piece, the size below which one thread does it all.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cfg {
    pub threads: usize,
    pub piece: usize,
    pub par_min: usize,
}

impl Cfg {
    pub(super) fn of(threads: usize) -> Cfg {
        Cfg {
            threads,
            piece: PIECE,
            par_min: PAR_MIN,
        }
    }
}

/// A byte range of a file that one worker encodes and writes in one go.
#[derive(Clone, Copy, Debug)]
pub(super) struct Piece {
    pub off: u64,
    pub len: usize,
}

/// The pieces of a run of `n` elements of `size` bytes that starts at byte `off`: `(piece, first element, elements)` of about `piece` bytes each, and at least one element.
pub(super) fn cut(off: u64, n: usize, size: usize, piece: usize) -> Vec<(Piece, usize, usize)> {
    let per = (piece / size.max(1)).max(1);
    let mut v = Vec::with_capacity(n.div_ceil(per));
    let mut i = 0;
    while i < n {
        let k = per.min(n - i);
        v.push((
            Piece {
                off: off + (i * size) as u64,
                len: k * size,
            },
            i,
            k,
        ));
        i += k;
    }
    v
}

#[cfg(unix)]
fn write_at(f: &File, buf: &[u8], off: u64) -> io::Result<()> {
    std::os::unix::fs::FileExt::write_all_at(f, buf, off)
}

#[cfg(not(unix))]
fn write_at(f: &File, buf: &[u8], off: u64) -> io::Result<()> {
    use std::io::{Seek, SeekFrom, Write};
    let mut g = f;
    g.seek(SeekFrom::Start(off))?;
    g.write_all(buf)
}

/// Write the pieces into `f` with `cfg.threads` workers (1 or a file under `cfg.par_min` bytes: the calling thread only, pieces in order). `fill(i, buf)` encodes piece `i` into `buf`, which is `pieces[i].len`
/// bytes of zeros to start with. The first error is returned; the workers stop at their next piece.
pub(super) fn write_pieces(
    f: &File,
    pieces: &[Piece],
    cfg: &Cfg,
    fill: &(dyn Fn(usize, &mut [u8]) + Sync),
) -> io::Result<()> {
    let total: usize = pieces.iter().map(|p| p.len).sum();
    let nthr = if total < cfg.par_min {
        1
    } else {
        cfg.threads.clamp(1, pieces.len().max(1))
    };
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let first: Mutex<Option<io::Error>> = Mutex::new(None);
    let work = || {
        let mut buf: Vec<u8> = Vec::new();
        while !failed.load(Ordering::Relaxed) {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(p) = pieces.get(i) else { break };
            buf.clear();
            buf.resize(p.len, 0);
            fill(i, &mut buf);
            if let Err(e) = write_at(f, &buf, p.off) {
                failed.store(true, Ordering::Relaxed);
                if let Ok(mut g) = first.lock() {
                    g.get_or_insert(e);
                }
                break;
            }
        }
    };
    if nthr <= 1 {
        work();
    } else {
        std::thread::scope(|sc| {
            for _ in 1..nthr {
                sc.spawn(work);
            }
            work();
        });
    }
    match first.into_inner() {
        Ok(Some(e)) => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("parwrite-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn cut_tiles_the_run() {
        for (n, size, piece) in [
            (0, 8, 64),
            (1, 8, 64),
            (7, 8, 64),
            (8, 8, 64),
            (9, 8, 64),
            (100, 48, 1000),
            (5, 72, 8),
        ] {
            let v = cut(1000, n, size, piece);
            let mut at = 1000u64;
            let mut el = 0;
            for (p, first, k) in &v {
                assert_eq!(p.off, at);
                assert_eq!(*first, el);
                assert_eq!(p.len, k * size);
                assert!(*k >= 1);
                at += p.len as u64;
                el += k;
            }
            assert_eq!(el, n);
            assert_eq!(at, 1000 + (n * size) as u64);
        }
    }

    /// The same bytes for 1, 3 and 8 workers and for a file big enough to be written in parallel; a gap between the pieces stays zeros.
    #[test]
    fn same_bytes_for_any_thread_count() {
        let d = tmp("bytes");
        let n = (PAR_MIN + (1 << 20)) / 8;
        let mut pieces: Vec<Piece> = cut(64, n, 8, 4096).into_iter().map(|x| x.0).collect();
        pieces.push(Piece {
            off: 64 + (n * 8) as u64 + 100,
            len: 16,
        }); // a gap of 100 bytes before it
        let total = pieces.last().map_or(0, |p| p.off as usize + p.len);
        let fill = |i: usize, b: &mut [u8]| {
            for (j, x) in b.iter_mut().enumerate() {
                *x = (i.wrapping_mul(31).wrapping_add(j) % 251) as u8 + 1;
            }
        };
        let mut want: Option<Vec<u8>> = None;
        for threads in [1usize, 3, 8] {
            let path = d.join(format!("f{threads}"));
            let f = File::create(&path).unwrap();
            f.set_len(total as u64).unwrap();
            let cfg = Cfg {
                threads,
                piece: 4096,
                par_min: PAR_MIN,
            };
            write_pieces(&f, &pieces, &cfg, &fill).unwrap();
            drop(f);
            let mut got = Vec::new();
            File::open(&path).unwrap().read_to_end(&mut got).unwrap();
            assert_eq!(got.len(), total);
            assert!(
                got[..64].iter().all(|&x| x == 0),
                "the head before the first piece is a hole"
            );
            let gap0 = 64 + n * 8;
            assert!(
                got[gap0..gap0 + 100].iter().all(|&x| x == 0),
                "the gap is a hole"
            );
            match &want {
                None => want = Some(got),
                Some(w) => assert!(*w == got, "{threads} workers wrote other bytes"),
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_error_is_returned() {
        let d = tmp("err");
        let path = d.join("ro");
        std::fs::write(&path, b"x").unwrap();
        let f = File::open(&path).unwrap(); // opened read-only: every write fails
        let pieces = [Piece { off: 0, len: 4 }, Piece { off: 4, len: 4 }];
        let cfg = Cfg {
            threads: 2,
            piece: 4,
            par_min: 0,
        };
        let r = write_pieces(&f, &pieces, &cfg, &|_, b| b.fill(1));
        assert!(r.is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
