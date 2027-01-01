//! TK-1129 `kb/task/TK-1129/stop-limit.md` «Round 2»: S2 as a robot can follow it. Every fall, not only those that became a
//! blow; each order's levels hang on the rolling reference of the ms it is sent at. Owner: «То есть реально посланное заранее
//! работает?».

use super::*;

const ALIVE_MS: [i64; 3] = [7, 11, 15];
const TOUCH_MS: [i64; 6] = [0, 1, 2, 3, 5, 8];
/// The cancel of a level the fall had not reached at its trigger, or that a deeper one replaces.
const DROP_MS: i64 = 7;
/// A sent order whose level the fall has not reached is cancelled after this; one reached, at the latest after `REACHED_MS`.
const UNREACHED_MS: i64 = 1_000;
const REACHED_MS: i64 = 60_000;
const BLOCK_MS: i64 = 60_000;

/// What the robot does after a fill: nothing (every order whole, every filled level counts), or it cancels the rest this
/// many ms after the fill is heard.
const RULES: [(&str, Option<i64>); 3] = [("a", None), ("b3", Some(3)), ("b10", Some(10))];

#[derive(Clone, Copy)]
struct Sent {
    accept: i64,
    sent: i64,
    /// the level's price, on the reference of the send
    at: f64,
    reached: bool,
}

#[derive(Clone, Copy)]
enum State {
    Idle(i64),
    Flying(Sent),
    Live(Sent),
}

#[derive(Clone, Copy, PartialEq)]
enum Drop {
    /// stays its one second
    Keep,
    /// cancelled `DROP_MS` after it is in the book
    Own,
    /// a deeper level fired at this ms
    Over(i64),
}

#[derive(Clone, Copy)]
struct Fire {
    /// x 10 %; 0 = the ordinary send where no level served the bounce
    d: i64,
    t: i64,
    at: f64,
    reached: bool,
    drop: Drop,
    /// the ms the wave-end life starts from
    life: Option<i64>,
}

/// One fall, from its first print within `g` of 5 % until nothing of ours stands.
struct Window {
    fires: Vec<Fire>,
    end: usize,
    blow: bool,
}

/// What is kept of a coin's day.
#[derive(Default)]
struct Cache {
    ends: HashMap<(i8, i64, i64), i64>,
    exits: HashMap<(i8, i64, i64), i64>,
}

impl Cache {
    fn end(&mut self, tape: &Tape, sd: i8, ext_ms: i64, off: i64) -> i64 {
        *self
            .ends
            .entry((sd, ext_ms, off))
            .or_insert_with(|| colour(tape, ext_ms, f64::from(sd), off, LIFE_MACD) + NEWS_MS)
    }
}

/// A coin and side's blows of the day with version 4's bounce.
struct Known {
    b: Blow,
    t5: i64,
    v: Option<Bounce>,
}

fn blocked(known: &[Known], t: i64) -> bool {
    known
        .iter()
        .any(|k| k.v.is_some_and(|v| t > v.t && t < k.t5 + BLOCK_MS))
}

struct Side<'a> {
    tape: &'a Tape,
    sd: i8,
    known: &'a [Known],
    /// S2's points before the level, x 10
    g: i64,
    place: i64,
}

impl Side<'_> {
    fn trigger_passed(&self, price: f64, at: f64) -> bool {
        let sd = f64::from(self.sd);
        sd * (price - at * (1.0 + sd * 0.02)) >= -at * 1e-12
    }

    /// The fall of print `k` against the last print at or before one second earlier, x 10 %, and that reference.
    fn fall(&self, k: usize, j: &mut usize) -> Option<(f64, f64, usize)> {
        let t = self.tape.ms(k);
        while *j < self.tape.t.len() && self.tape.ms(*j) <= t - 1_000 {
            *j += 1;
        }
        let r = j.checked_sub(1)?;
        let rp = self.tape.px(r);
        Some((
            f64::from(self.sd) * (rp - self.tape.px(k)) / rp * 1_000.0,
            rp,
            r,
        ))
    }

    /// The robot from print `start` on; every order sent goes to `sends`.
    fn window(
        &self,
        start: usize,
        mut j: usize,
        cache: &mut Cache,
        sends: &mut Vec<i64>,
    ) -> Window {
        let (tape, sd) = (self.tape, self.sd);
        let sign = f64::from(sd);
        let off0 = GRIDS.first().map_or(0, |g| g.1);
        let t0 = tape.ms(start);
        let blow = self
            .known
            .iter()
            .find(|k| k.b.i >= start && k.t5 <= t0 + 2_000);
        let bounce = blow.and_then(|k| k.v.map(|v| (k.t5, v)));
        let mut levels = [State::Idle(i64::MIN); 31];
        let mut fires: Vec<Fire> = Vec::new();
        let mut kept: Option<usize> = None;
        let (mut ext, mut ext_ms) = extreme_at(tape, start, start, sd);
        let mut last = t0;
        let mut k = start;
        while k < tape.t.len() {
            let (t, p) = (tape.ms(k), tape.e8(k));
            let price = f64_from_i64(p);
            let mut standing = false;
            for (n, state) in (0..LEVELS).zip(levels.iter_mut()) {
                if let State::Flying(o) = *state {
                    if o.accept < t {
                        let at = tape.at(o.accept + 1).saturating_sub(1);
                        *state = if self.trigger_passed(tape.px(at), o.at) {
                            State::Idle(o.accept)
                        } else {
                            State::Live(o)
                        };
                    }
                }
                if let State::Live(o) = *state {
                    let expired = if o.reached {
                        t > o.sent + REACHED_MS
                    } else {
                        t > o.sent + UNREACHED_MS
                    };
                    if expired {
                        *state = State::Idle(t);
                    } else if self.trigger_passed(price, o.at) {
                        *state = State::Idle(t + SPACING_MS);
                        let life = bounce.map(|(t5, _)| ext_ms.max(t5));
                        if o.reached
                            && life.is_some_and(|l| t >= l && t > cache.end(tape, sd, l, off0))
                        {
                            continue;
                        }
                        let d = LEVEL_FIRST + n * LEVEL_STEP;
                        let mut drop = Drop::Own;
                        let deeper = kept.and_then(|i| fires.get(i)).is_none_or(|f| d > f.d);
                        if o.reached && deeper {
                            if let Some(f) = kept.and_then(|i| fires.get_mut(i)) {
                                f.drop = Drop::Over(t);
                            }
                            drop = Drop::Keep;
                            kept = Some(fires.len());
                        }
                        fires.push(Fire {
                            d,
                            t,
                            at: o.at,
                            reached: o.reached,
                            drop,
                            life,
                        });
                    }
                }
                if let State::Flying(o) | State::Live(o) = state {
                    o.reached |= sign * (price - o.at) <= o.at * 1e-12;
                    standing = true;
                }
            }
            if beyond(p, ext, sd) {
                (ext, ext_ms) = (p, t);
            }
            let fall = self.fall(k, &mut j);
            if let Some((fall, rp, _)) = fall.filter(|f| f.0 >= f64_from_i64(50 - self.g) - 1e-9) {
                last = t;
                if !blocked(self.known, t) {
                    for (n, state) in (0..LEVELS).zip(levels.iter_mut()) {
                        let d = LEVEL_FIRST + n * LEVEL_STEP;
                        if fall < f64_from_i64(d - self.g) - 1e-9 {
                            break;
                        }
                        let at = level_price(rp, d, sd);
                        if matches!(*state, State::Idle(ready) if t >= ready)
                            && !self.trigger_passed(price, at)
                        {
                            *state = State::Flying(Sent {
                                accept: t + self.place,
                                sent: t,
                                at,
                                reached: sign * (price - at) <= at * 1e-12,
                            });
                            sends.push(t);
                            standing = true;
                        }
                    }
                }
            }
            // version 4's bounce with no reached level standing or fired: the ordinary send
            if let Some((t5, v)) = bounce.filter(|(_, v)| v.k == k) {
                let served = fires.iter().any(|f| f.reached)
                    || levels
                        .iter()
                        .any(|s| matches!(s, State::Live(o) if o.reached));
                let life = v.ext_ms.max(t5);
                if !served && v.t <= cache.end(tape, sd, life, off0) {
                    fires.push(Fire {
                        d: 0,
                        t: v.t,
                        at: f64_from_i64(v.ext),
                        reached: true,
                        drop: Drop::Keep,
                        life: Some(life),
                    });
                }
            }
            if !standing && t > last + 1_000 && bounce.is_none_or(|(_, v)| t > v.t) {
                break;
            }
            k += 1;
        }
        Window {
            fires,
            end: k,
            blow: blow.is_some(),
        }
    }
}

/// A limit of a window in the book: its fill on the tape and until when the cancel rules let it fill.
struct Rest {
    f: Fire,
    level: f64,
    arrive: i64,
    fill: i64,
    x: usize,
}

/// What an arm has blocked: `a` = a level for a minute after its fill; `b` = everything for a minute after the first fill.
#[derive(Default)]
pub struct Blocks {
    levels: HashMap<i64, i64>,
    /// (the cancel's ms, the block's end)
    rest: Option<(i64, i64)>,
}

impl Blocks {
    fn takes(&mut self, r: &Rest, cancel: Option<i64>) -> bool {
        match cancel {
            None => {
                if self.levels.get(&r.f.d).is_some_and(|&until| r.f.t < until) {
                    return false;
                }
                self.levels.insert(r.f.d, r.fill + BLOCK_MS);
                true
            }
            Some(c) => match self.rest {
                Some((cancelled, until)) if r.f.t < until => {
                    r.f.t <= cancelled && r.fill <= cancelled
                }
                _ => {
                    self.rest = Some((r.fill + NEWS_MS + c, r.fill + BLOCK_MS));
                    true
                }
            },
        }
    }
}

struct Ctx<'a> {
    coin: &'a str,
    tape: &'a Tape,
    sd: i8,
    step: i64,
    still: bool,
}

impl Ctx<'_> {
    fn entry(&self, r: &Rest) -> Option<Entry> {
        let sd = f64::from(self.sd);
        // 5 $ at the stop of the level's own size, each order whole
        let s = if r.f.d > 0 {
            (0.25 * f64_from_i64(r.f.d) / 1_000.0).clamp(0.003, 0.05)
        } else {
            let rp = self.tape.px(self.tape.at(r.f.t - 1_000).saturating_sub(1));
            (0.25 * (r.f.at / rp - 1.0).abs()).clamp(0.003, 0.05)
        };
        let size = (5.0 / (s + MAKER + TAKER)).min(500.0).min(matching(
            self.tape,
            r.fill,
            self.sd > 0,
            r.level,
            sd,
        ));
        (size >= 5.0).then_some(Entry {
            sd: self.sd,
            send: r.f.t,
            arrive: r.arrive,
            fill: r.fill,
            from: r.x,
            p_in: r.level,
            size,
            s,
            still: self.still,
            fee_in: MAKER,
        })
    }

    /// The window's limits in the book with `touch` ms from the trigger to it (`flight` for the ordinary send), in fill
    /// order.
    fn rests(&self, w: &Window, touch: i64, flight: i64) -> Vec<Rest> {
        let mut out = Vec::new();
        for &f in &w.fires {
            let level = edge(f.at, self.step, self.sd);
            let arrive = f.t + if f.d > 0 { touch } else { flight };
            let cancel = match f.drop {
                Drop::Keep => i64::MAX,
                Drop::Own => arrive + DROP_MS,
                Drop::Over(at) => arrive.max(at) + DROP_MS,
            };
            if let Fill::At(fill, x) =
                find_fill(self.tape, level, arrive, arrive + ORDER_MS, self.sd)
            {
                if fill <= cancel && !broken(self.coin, fill) {
                    out.push(Rest {
                        f,
                        level,
                        arrive,
                        fill,
                        x,
                    });
                }
            }
        }
        out.sort_by_key(|r| r.fill);
        out
    }
}

pub type Arms = HashMap<(String, i8, u32), Blocks>;

/// Every arm's lots of one window.
fn deal(
    cx: &Ctx,
    w: &Window,
    from: usize,
    (g, place): (i64, i64),
    cache: &mut Cache,
    arms: &mut Arms,
    out: &mut Out,
) {
    if w.fires.is_empty() {
        return;
    }
    let kind = if w.blow { "blow" } else { "noblow" };
    for touch in TOUCH_MS {
        for flight in FLIGHTS {
            let rests = cx.rests(w, touch, flight);
            for (rule, cancel) in RULES {
                let arm = format!("r-{g}-{place}-{touch}-{flight}-{rule}");
                let mut stick = [0.0_f64; 4];
                for ((grid, off), total) in GRIDS.into_iter().zip(stick.iter_mut()) {
                    let blocks = arms.entry((arm.clone(), cx.sd, grid)).or_default();
                    let mut lots = 0_u32;
                    for r in &rests {
                        if r.f
                            .life
                            .is_some_and(|l| r.fill > cache.end(cx.tape, cx.sd, l, off))
                        {
                            continue;
                        }
                        let Some(e) = cx.entry(r) else { continue };
                        if !blocks.takes(r, cancel) {
                            continue;
                        }
                        let decide =
                            *cache.exits.entry((cx.sd, e.fill, off)).or_insert_with(|| {
                                colour(cx.tape, e.fill, f64::from(cx.sd), off, EXIT_MACD)
                            });
                        let ground = Ground {
                            step: cx.step,
                            x: 8,
                        };
                        let lot = exits(cx.tape, &e, ground, cx.coin, grid, decide);
                        let usd = dollars(&lot);
                        *total += usd;
                        lots += 1;
                        let src = match (r.f.d, r.f.reached) {
                            (0, _) => "send",
                            (_, true) => "reached",
                            (_, false) => "unreached",
                        };
                        let fly = flying(cx.tape, from, r.x, r.level, cx.sd);
                        let said = out
                            .said
                            .entry(format!(
                                "fill\t{arm}\t{}\t{src}-{kind}\t{}",
                                side(cx.sd),
                                u8::from(fly)
                            ))
                            .or_default();
                        said.0 += 1;
                        said.2 += usd / 4.0;
                        out.lots.entry((arm.clone(), 8)).or_default().push(lot);
                    }
                    if lots > 1 {
                        out.say(format!("two\t{arm}"));
                    }
                }
                let mean = stick.iter().sum::<f64>() / 4.0;
                let worst = out.worst.entry(arm).or_default();
                *worst = worst.min(mean);
            }
        }
    }
}

/// A coin's day: both sides, each (g, alive time) the robot's own walk over the falls.
#[allow(clippy::too_many_arguments)]
pub fn day(
    coin: &str,
    tape: &Tape,
    (from, to): (usize, usize),
    step: i64,
    five: &[Blow],
    mine: impl Fn(i64) -> bool,
    blocks: &mut HashMap<(i64, i64), Arms>,
    out: &mut Out,
) {
    let mut cache = Cache::default();
    for sd in [1_i8, -1] {
        let known: Vec<Known> = five
            .iter()
            .filter(|b| b.sd == sd)
            .map(|&b| Known {
                b,
                t5: tape.ms(b.i),
                v: bounce(tape, b),
            })
            .collect();
        for g in AHEAD {
            for place in ALIVE_MS {
                let bot = Side {
                    tape,
                    sd,
                    known: &known,
                    g,
                    place,
                };
                let arms = blocks.entry((g, place)).or_default();
                let (mut k, mut j) = (from, 0);
                while k < to {
                    let t = tape.ms(k);
                    let Some((_, rp, r)) = bot
                        .fall(k, &mut j)
                        .filter(|f| f.0 >= f64_from_i64(50 - g) - 1e-9)
                    else {
                        k += 1;
                        continue;
                    };
                    if !mine(t) || blocked(&known, t) {
                        k += 1;
                        continue;
                    }
                    let level = rp * (1.0 - f64::from(sd) * 0.05);
                    let (listed, still) = class(tape, t, level, step, sd);
                    if !listed && !still {
                        k = tape.at(t + 1_000).max(k + 1);
                        continue;
                    }
                    let mut sends = Vec::new();
                    let w = bot.window(k, j, &mut cache, &mut sends);
                    out.say(format!(
                        "fall\t{g}-{place}\t{}\t{}",
                        side(sd),
                        if w.blow { "blow" } else { "noblow" }
                    ));
                    out.sent.entry((g, place)).or_default().append(&mut sends);
                    let cx = Ctx {
                        coin,
                        tape,
                        sd,
                        step: step.max(1),
                        still: !listed,
                    };
                    deal(&cx, &w, r, (g, place), &mut cache, arms, out);
                    k = w.end.max(k) + 1;
                }
            }
        }
    }
}

/// The orders of a piece: a line a (g, alive): days with one, orders, the most in a day, the most in 10 s.
pub fn orders(sent: &mut BTreeMap<(i64, i64), Vec<i64>>) -> String {
    let mut text = String::new();
    for ((g, place), times) in sent {
        times.sort_unstable();
        let mut days: BTreeMap<i64, usize> = BTreeMap::new();
        let (mut first, mut peak) = (0, 0);
        for (i, &t) in times.iter().enumerate() {
            *days
                .entry((t + 4 * 3_600_000).div_euclid(DAY_MS))
                .or_default() += 1;
            while times.get(first).is_some_and(|&a| a <= t - 10_000) {
                first += 1;
            }
            peak = peak.max(i + 1 - first);
        }
        let _ = writeln!(
            text,
            "{g}-{place}\t{}\t{}\t{}\t{peak}",
            days.len(),
            times.len(),
            days.values().max().copied().unwrap_or(0)
        );
    }
    text
}
