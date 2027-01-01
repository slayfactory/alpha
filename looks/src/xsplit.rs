//! TK-1129 `kb/task/TK-1129/stop-limit.md` «Round 2»: the send-ahead's lots opened against the ordinary order's, from the
//! lot tables already written (the tape is read only for the blows and the prints before a send). `alpha-rows` deals the
//! parts.
//!
//! `xstop split OUT THREADS ROOTS ARM_DIR:ORD_DIR...` - OUT/<arm>.<part>/ = the parts of each arm. A stick = the lots of one
//! coin, side and grid whose sends are at most 2 s apart. `xstop scale DIR K OUT` - every order of DIR at K times its $.

use super::*;

const SAME_MS: i64 = 2_000;
/// The first and the last day a lot's send may be of (31.01 - 30.12.2026).
const DAYS: (i64, i64) = (20_484, 20_817);
/// The coin's prints of the last 10 ms: quiet up to, middle up to (`exchange-queue.md`).
const QUIET: usize = 83;
const MIDDLE: usize = 294;

/// (coin, side, send)
type Send = (String, i8, i64);

/// What the tape says at a send.
#[derive(Clone, Copy, Default)]
struct At {
    blow: bool,
    prints: usize,
}

pub(crate) fn tables(dir: &str) -> Result<Vec<Table>> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| dir.to_owned())?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?;
    paths.sort();
    paths.iter().map(|p| Table::read(p)).collect()
}

fn near(sorted: &[i64], t: i64) -> bool {
    let i = sorted.partition_point(|&x| x < t - SAME_MS);
    sorted.get(i).is_some_and(|&x| x <= t + SAME_MS)
}

fn read_tape(roots: &[PathBuf], coin: &str, sends: &[(i8, i64)]) -> Vec<((i8, i64), At)> {
    let mut quiet = [None; 2];
    let mut out = Vec::new();
    walk(roots, coin, DAYS, |d, tape, (from, to), _| {
        let five = blows(tape, from, to, 5, &mut quiet);
        for &(sd, send) in sends.iter().filter(|s| s.1.div_euclid(DAY_MS) == d) {
            let blow = five
                .iter()
                .any(|b| b.sd == sd && (tape.ms(b.i) - send).abs() <= SAME_MS);
            let prints = tape.at(send + 1) - tape.at(send - 9);
            out.push(((sd, send), At { blow, prints }));
        }
    });
    out
}

/// The parts of one arm's lot among its own sticks and the ordinary's.
fn parts(l: &Lot, ord: &[i64], first: bool, at: At) -> Vec<&'static str> {
    let mut out = Vec::new();
    if first {
        out.push("first");
    }
    out.push(if at.blow { "blow" } else { "noblow" });
    if near(ord, l.send) {
        out.push("both-ahead");
    } else {
        out.push("only");
        out.push(if first { "only-first" } else { "only-later" });
        out.push(match at.prints {
            n if n <= QUIET => "only-quiet",
            n if n <= MIDDLE => "only-middle",
            _ => "only-crowd",
        });
    }
    out
}

const PARTS: [&str; 12] = [
    "first",
    "blow",
    "noblow",
    "both-ahead",
    "both-ord",
    "only",
    "only-first",
    "only-later",
    "only-quiet",
    "only-middle",
    "only-crowd",
    "only-ord",
];

type Place = (u32, String, i8);

fn place(l: &Lot) -> Place {
    (l.grid, l.coin.clone(), l.sd)
}

fn sends(tables: &[Table]) -> HashMap<Place, Vec<i64>> {
    let mut by: HashMap<Place, Vec<i64>> = HashMap::new();
    for l in tables.iter().flat_map(|t| &t.lots) {
        by.entry(place(l)).or_default().push(l.send);
    }
    for v in by.values_mut() {
        v.sort_unstable();
    }
    by
}

/// The arm's lots that are the first filled of their stick.
fn firsts(arm: &[Table]) -> std::collections::HashSet<(u32, String, i8, i64, i64)> {
    let mut by: HashMap<Place, Vec<(i64, i64)>> = HashMap::new();
    for l in arm.iter().flat_map(|t| &t.lots) {
        by.entry(place(l)).or_default().push((l.send, l.fill));
    }
    let mut out = std::collections::HashSet::new();
    for ((grid, coin, sd), mut v) in by {
        v.sort_unstable();
        let mut stick: Vec<(i64, i64)> = Vec::new();
        let mut close = |stick: &mut Vec<(i64, i64)>| {
            if let Some(&(send, fill)) = stick.iter().min_by_key(|x| x.1) {
                out.insert((grid, coin.clone(), sd, send, fill));
            }
            stick.clear();
        };
        for x in v {
            if stick.last().is_some_and(|y| x.0 - y.0 > SAME_MS) {
                close(&mut stick);
            }
            stick.push(x);
        }
        close(&mut stick);
    }
    out
}

pub fn split(a: &[String]) -> Result<()> {
    let [out, threads, roots, pairs @ ..] = a else {
        bail!("usage: xstop split OUT THREADS ROOTS ARM_DIR:ORD_DIR...");
    };
    let threads: usize = threads.parse()?;
    let roots: Vec<PathBuf> = roots.split(',').map(PathBuf::from).collect();
    let mut loaded = Vec::new();
    for pair in pairs {
        let (arm, ord) = pair.split_once(':').context("ARM_DIR:ORD_DIR")?;
        let name = Path::new(arm)
            .file_name()
            .and_then(|n| n.to_str())
            .context("an arm's name")?;
        loaded.push((name.to_owned(), tables(arm)?, tables(ord)?));
    }
    let mut wanted: BTreeMap<String, Vec<(i8, i64)>> = BTreeMap::new();
    for (_, arm, _) in &loaded {
        for l in arm.iter().flat_map(|t| &t.lots) {
            wanted
                .entry(l.coin.clone())
                .or_default()
                .push((l.sd, l.send));
        }
    }
    for v in wanted.values_mut() {
        v.sort_unstable();
        v.dedup();
    }
    let coins: Vec<(&String, &Vec<(i8, i64)>)> = wanted.iter().collect();
    let (next, all) = (AtomicUsize::new(0), Mutex::new(HashMap::<Send, At>::new()));
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some((coin, sends)) = coins.get(n) else {
                    break;
                };
                let read = read_tape(&roots, coin, sends);
                if let Ok(mut m) = all.lock() {
                    m.extend(
                        read.into_iter()
                            .map(|((sd, t), at)| (((*coin).clone(), sd, t), at)),
                    );
                }
            });
        }
    });
    let at = all
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    for (name, arm, ord) in &loaded {
        let (mine, theirs, first) = (sends(arm), sends(ord), firsts(arm));
        for part in PARTS {
            let source = if part == "both-ord" || part == "only-ord" {
                ord
            } else {
                arm
            };
            for table in source {
                let mut t = table.clone();
                t.lots.retain(|l| {
                    let key = place(l);
                    if part == "both-ord" || part == "only-ord" {
                        let ahead = mine.get(&key).is_some_and(|v| near(v, l.send));
                        return ahead == (part == "both-ord");
                    }
                    let seen = at
                        .get(&(l.coin.clone(), l.sd, l.send))
                        .copied()
                        .unwrap_or_default();
                    let lead = first.contains(&(l.grid, l.coin.clone(), l.sd, l.send, l.fill));
                    let other = theirs.get(&key).map_or(&[][..], Vec::as_slice);
                    parts(l, other, lead, seen).contains(&part)
                });
                save(&t, &Path::new(out).join(format!("{name}.{part}")))?;
            }
        }
        println!("split\t{name}");
    }
    Ok(())
}

pub fn scale(a: &[String]) -> Result<()> {
    let [dir, k, out] = a else {
        bail!("usage: xstop scale DIR K OUT");
    };
    let k: f64 = k.parse()?;
    for mut t in tables(dir)? {
        for l in &mut t.lots {
            l.size = l.size.min(500.0) * k;
        }
        save(&t, Path::new(out))?;
    }
    Ok(())
}
