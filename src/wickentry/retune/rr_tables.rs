//! TK-1125: the tables of the exits tied to the risk (`riskexit`), from the lots of `--dump-fills`: `rr-lots.tsv`, `rr-positions.tsv`, `rr-cells.tsv`. A trade is a position (all lots of a coin job until flat). Owner: «запрещено
//! пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже»: the adverse and favourable excursions are printed in `R`; a position still open at the end of its tape is counted apart.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result};

use super::book::LOT_USD;
use super::driver::{CpData, DumpLot};
use super::margin::gmt4;
use crate::wickentry::engine::Fill;
use crate::wickentry::macd::HOW_MACD;
use crate::wickentry::riskexit::{
    RrCfg, HOW_RR_AFTER, HOW_RR_END, HOW_RR_MIN, HOW_RR_MOVED, HOW_RR_TGT, HOW_RR_THRU,
    HOW_RR_WEAK, TOUCHES,
};
use crate::wickentry::walk::HOW_STOP;
use crate::wickwalk::num::f64_from_usize;

/// The ends of a trade, in the order of the columns of `rr-cells.tsv`.
const ENDS: [&str; 8] = [
    "target",
    "stop",
    "stop_moved",
    "macd_minus",
    "weak_minus",
    "macd_after",
    "end",
    "other",
];
const END_STOP: usize = 1;
const END_TAPE: usize = 6;

fn end_of(how: u8) -> usize {
    match how {
        HOW_RR_TGT | HOW_RR_THRU => 0,
        HOW_STOP => END_STOP,
        HOW_RR_MOVED => 2,
        HOW_RR_MIN => 3,
        HOW_RR_WEAK => 4,
        HOW_RR_AFTER | HOW_MACD => 5,
        HOW_RR_END => END_TAPE,
        _ => 7,
    }
}

/// One position.
#[derive(Clone, Copy, Debug)]
pub(super) struct Trade {
    pub coin: u16,
    pub job: usize,
    pub pos: u32,
    pub long: bool,
    pub t_open: i64,
    pub t_close: i64,
    pub lots: usize,
    /// `R`, a fraction of the price (the first lot's)
    pub r: f64,
    pub end: usize,
    pub usd_in: f64,
    /// size-weighted net, % of the entry
    pub net_pct: f64,
    pub net_usd: f64,
    /// the widest favourable / adverse excursion of its lots, %
    pub mfe_pct: f64,
    pub mae_pct: f64,
    /// first touches of `TOUCH_R`, ms (0 = never), the earliest over its lots
    pub touch: [i64; TOUCHES],
    /// the share of its planned size the account of `D` $ granted (1 without `rq`)
    pub granted: f64,
}

fn lot_size(f: &Fill) -> f64 {
    LOT_USD * f.w
}

fn lot_net_usd(f: &Fill) -> f64 {
    if f.net.is_finite() {
        f.net * lot_size(f) * 1e-4
    } else {
        0.0
    }
}

/// The positions of one (cell, phase), by opening time (then coin): the account of the cell's `D` $ grants each its planned size or what is left of `D`, first come, first served.
pub(super) fn trades(lots: &[DumpLot], cfg: &RrCfg) -> Vec<Trade> {
    let mut by: Vec<&DumpLot> = lots.iter().collect();
    by.sort_by_key(|d| (d.job, d.coin, d.pos, d.f.ie, d.f.t_in));
    let mut out: Vec<Trade> = Vec::new();
    for d in by {
        let f = &d.f;
        let (size, usd) = (lot_size(f), lot_net_usd(f));
        match out
            .last_mut()
            .filter(|x| (x.job, x.coin, x.pos) == (d.job, d.coin, d.pos))
        {
            Some(x) => {
                x.lots += 1;
                x.t_open = x.t_open.min(f.t_in);
                if f.t_out >= x.t_close {
                    (x.t_close, x.end) = (f.t_out, end_of(f.how));
                }
                x.usd_in += size;
                x.net_usd += usd;
                x.mfe_pct = x.mfe_pct.max(f.mfe / 100.0);
                x.mae_pct = x.mae_pct.min(f.mae / 100.0);
                for (a, &b) in x.touch.iter_mut().zip(&f.shape.touch) {
                    if b != 0 && (*a == 0 || b < *a) {
                        *a = b;
                    }
                }
            }
            None => out.push(Trade {
                coin: d.coin,
                job: d.job,
                pos: d.pos,
                long: f.sd > 0.0,
                t_open: f.t_in,
                t_close: f.t_out,
                lots: 1,
                r: f.r,
                end: end_of(f.how),
                usd_in: size,
                net_pct: 0.0,
                net_usd: usd,
                mfe_pct: f.mfe / 100.0,
                mae_pct: f.mae / 100.0,
                touch: f.shape.touch,
                granted: 1.0,
            }),
        }
    }
    for x in &mut out {
        x.net_pct = if x.usd_in > 0.0 {
            x.net_usd / x.usd_in * 100.0
        } else {
            0.0
        };
    }
    out.sort_by_key(|x| (x.t_open, x.coin, x.job, x.pos));
    if cfg.rq > 0.0 {
        // (close time, $ held)
        let mut held: Vec<(i64, f64)> = Vec::new();
        for x in &mut out {
            held.retain(|h| h.0 > x.t_open);
            let used: f64 = held.iter().map(|h| h.1).sum();
            let plan = cfg.lot_usd(x.r, 1.0).unwrap_or(x.usd_in).max(x.usd_in);
            let got = plan.min((cfg.rd - used).max(0.0));
            x.granted = if plan > 0.0 { got / plan } else { 0.0 };
            if got > 1e-9 {
                held.push((x.t_close, got));
            } else {
                x.granted = 0.0;
            }
        }
    }
    out
}

/// The most positions and the most $ open at one instant, the positions at `size(t)` $ (0 = not taken).
fn most_open(ts: &[Trade], size: impl Fn(&Trade) -> f64) -> (usize, f64) {
    let mut ev: Vec<(i64, i8, f64)> = Vec::with_capacity(2 * ts.len());
    for x in ts {
        let s = size(x);
        if s > 0.0 {
            ev.push((x.t_open, 1, s));
            ev.push((x.t_close, -1, s));
        }
    }
    // a close before an open of the same instant
    ev.sort_by_key(|e| (e.0, e.1));
    let (mut n, mut usd, mut max_n, mut max_usd) = (0usize, 0.0f64, 0usize, 0.0f64);
    for (_, d, s) in ev {
        if d > 0 {
            (n, usd) = (n + 1, usd + s);
        } else {
            (n, usd) = (n.saturating_sub(1), usd - s);
        }
        (max_n, max_usd) = (max_n.max(n), max_usd.max(usd));
    }
    (max_n, max_usd)
}

#[derive(Default)]
struct Sum {
    n: usize,
    wins: usize,
    win_pct: f64,
    loss_pct: f64,
    win_r: f64,
    loss_r: f64,
    net_usd: f64,
    open_n: usize,
    open_usd: f64,
    ends: [usize; ENDS.len()],
    /// losers: at -1 R or worse, to -0.5 R, above -0.5 R
    lost: [usize; 3],
    /// winners: 0-1, 1-2, 2-3, 3-5, above 5 R
    won: [usize; 5],
    stops: usize,
    stop_dep: f64,
    stop_dep_worst: f64,
}

impl Sum {
    fn add(&mut self, x: &Trade, share: f64, rd: f64) {
        let usd = x.net_usd * share;
        if let Some(e) = self.ends.get_mut(x.end) {
            *e += 1;
        }
        if x.end == END_TAPE {
            self.open_n += 1;
            self.open_usd += usd;
            return;
        }
        self.n += 1;
        self.net_usd += usd;
        let in_r = if x.r > 0.0 {
            x.net_pct / (x.r * 100.0)
        } else {
            0.0
        };
        if x.net_pct > 0.0 {
            self.wins += 1;
            self.win_pct += x.net_pct;
            self.win_r += in_r;
            let b = [1.0, 2.0, 3.0, 5.0].iter().filter(|&&v| in_r > v).count();
            if let Some(c) = self.won.get_mut(b) {
                *c += 1;
            }
        } else {
            self.loss_pct += x.net_pct;
            self.loss_r += in_r;
            let b = usize::from(in_r > -0.95) + usize::from(in_r > -0.5);
            if let Some(c) = self.lost.get_mut(b) {
                *c += 1;
            }
        }
        if x.end == END_STOP {
            let dep = -usd / rd * 100.0;
            self.stops += 1;
            self.stop_dep += dep;
            self.stop_dep_worst = self.stop_dep_worst.max(dep);
        }
    }
}

const LOTS_HEAD: &str = "cell\tphase\tjob\tcoin\tpos\tsd\trung\tt_in_ms\tt_out_ms\tend\tr_pct\tsize_usd\tnet_pct\tnet_r\tmfe_r\tmae_r\tnet_usd\n";
const POS_HEAD: &str = "cell\tphase\tjob\tcoin\tpos\tside\tt_open_gmt4\tt_close_gmt4\tlots\tr_pct\tend\tsize_usd\tnet_pct\tnet_r\tmfe_r\tmae_r\tnet_usd\tnet_dep_pct\tloss_at_stop_dep_pct\tgranted\tt_m1_ms\tt_m05_ms\tt_back0_ms\tt_p05_ms\tt_p1_ms\tt_p2_ms\tt_p3_ms\n";

fn cells_head() -> String {
    let mut h = String::from("cell\tphase\taccount\tside\tmonth\ttrades\twins\twin_share\tmean_win_pct\tmean_loss_pct\tmean_win_r\tmean_loss_r\twin_loss\tnet_usd\tnet_dep_pct\topen_end\topen_end_usd");
    for e in ENDS {
        let _ = write!(h, "\tn_{e}");
    }
    h.push_str("\tlost_1r\tlost_half_to_1r\tlost_under_half_r\twon_0_1r\twon_1_2r\twon_2_3r\twon_3_5r\twon_5r\tstop_loss_dep_mean\tstop_loss_dep_worst\tplanned_q\trefused\tcut\tmax_open_pos\tmax_open_usd\n");
    h
}

fn mean(sum: f64, n: usize) -> f64 {
    if n > 0 {
        sum / f64_from_usize(n)
    } else {
        0.0
    }
}

/// The rows of `rr-cells.tsv` of one (cell, phase): the account (`planned` sizes, and under `rq` the `capped` one), by side and by GMT+4 month of the close.
fn cell_rows(t: &mut String, id: u32, ph: i64, ts: &[Trade], cfg: &RrCfg, suffix: &str) {
    let months: BTreeSet<String> = ts.iter().map(|x| month(x.t_close)).collect();
    let mut accounts = vec![("planned", false)];
    if cfg.rq > 0.0 {
        accounts.push(("capped", true));
    }
    for (name, capped) in accounts {
        let share = |x: &Trade| if capped { x.granted } else { 1.0 };
        let (max_n, max_usd) = most_open(ts, |x| x.usd_in * share(x));
        for side in ["all", "long", "short"] {
            for m in std::iter::once("all").chain(months.iter().map(String::as_str)) {
                let mut s = Sum::default();
                let (mut refused, mut cut) = (0usize, 0usize);
                for x in ts.iter().filter(|x| {
                    (side == "all" || x.long == (side == "long"))
                        && (m == "all" || month(x.t_close) == m)
                }) {
                    let sh = share(x);
                    if sh <= 0.0 {
                        refused += 1;
                        continue;
                    }
                    cut += usize::from(sh < 1.0 - 1e-9);
                    s.add(x, sh, cfg.rd);
                }
                let losses = s.n - s.wins;
                let (w, l) = (mean(s.win_pct, s.wins), mean(s.loss_pct, losses));
                let _ = write!(
                    t,
                    "{id}\t{ph}\t{name}{suffix}\t{side}\t{m}\t{}\t{}\t{:.4}\t{w:.4}\t{l:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.2}\t{:.4}\t{}\t{:.2}",
                    s.n,
                    s.wins,
                    mean(f64_from_usize(s.wins), s.n),
                    mean(s.win_r, s.wins),
                    mean(s.loss_r, losses),
                    if l < 0.0 { w / -l } else { 0.0 },
                    s.net_usd,
                    s.net_usd / cfg.rd * 100.0,
                    s.open_n,
                    s.open_usd,
                );
                for v in s.ends.iter().chain(&s.lost).chain(&s.won) {
                    let _ = write!(t, "\t{v}");
                }
                let _ = writeln!(
                    t,
                    "\t{:.4}\t{:.4}\t{}\t{refused}\t{cut}\t{max_n}\t{max_usd:.2}",
                    mean(s.stop_dep, s.stops),
                    s.stop_dep_worst,
                    cfg.rq,
                );
            }
        }
    }
}

fn month(ms: i64) -> String {
    gmt4(ms).chars().take(7).collect()
}

fn put(out: &Path, name: &str, text: &str) -> Result<()> {
    std::fs::write(out.join(name), text).with_context(|| format!("write {name}"))
}

/// The lots as `rq` doubled would size them, the entries and exits unchanged: size = min(D, D x Q / R) / n, so a lot grows by the ratio of the two minima; under the fill cap (`fc` percent of the matching $ `m_in`) no lot grows past what the prints
/// could give it, and a lot the cap already cut stays as it is. Lots of one window that share prints are not re-divided.
fn doubled(lots: &[DumpLot], cfg: &RrCfg, fc: u16) -> (Vec<DumpLot>, RrCfg) {
    let two = RrCfg {
        rq: 2.0 * cfg.rq,
        ..*cfg
    };
    let out = lots
        .iter()
        .map(|d| {
            let mut d = *d;
            let k = match (two.lot_usd(d.f.r, 1.0), cfg.lot_usd(d.f.r, 1.0)) {
                (Some(a), Some(b)) if b > 0.0 => a / b,
                _ => 1.0,
            };
            let size = lot_size(&d.f);
            let mut to = size * k;
            if fc > 0 && d.f.m_in.is_finite() {
                to = to.min((f64::from(fc) / 100.0 * d.f.m_in).max(size));
            }
            if size > 0.0 {
                d.f.w *= to / size;
            }
            d
        })
        .collect();
    (out, two)
}

/// The three files. `cells` = (cell id, phase, the cell's keys and `fc`, its (cell, phase) data); only the cells with the exits on have rows.
pub(super) fn write<'a>(
    out: &Path,
    cells: impl Iterator<Item = (u32, i64, RrCfg, u16, &'a CpData)>,
    block: impl Fn(usize) -> String,
    syms: &[String],
) -> Result<()> {
    let (mut lt, mut pt) = (String::from(LOTS_HEAD), String::from(POS_HEAD));
    let mut ct = cells_head();
    let name = |c: u16| syms.get(usize::from(c)).map_or("?", String::as_str);
    for (id, ph, cfg, fc, g) in cells.filter(|c| c.2.on()) {
        for d in &g.fd {
            let f = &d.f;
            let r = f.r * 100.0;
            let net = f.net / 100.0;
            let _ = writeln!(
                lt,
                "{id}\t{ph}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{r:.4}\t{:.2}\t{net:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}",
                block(d.job),
                name(d.coin),
                d.pos,
                f.sd,
                f.rung,
                f.t_in,
                f.t_out,
                ENDS.get(end_of(f.how)).copied().unwrap_or("other"),
                lot_size(f),
                net / r,
                f.mfe / 100.0 / r,
                f.mae / 100.0 / r,
                lot_net_usd(f),
            );
        }
        let ts = trades(&g.fd, &cfg);
        for x in &ts {
            let r = x.r * 100.0;
            let stop_dep = if x.end == END_STOP {
                format!("{:.4}", -x.net_usd / cfg.rd * 100.0)
            } else {
                String::new()
            };
            let _ = write!(
                pt,
                "{id}\t{ph}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{r:.4}\t{}\t{:.2}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{stop_dep}\t{:.4}",
                block(x.job),
                name(x.coin),
                x.pos,
                if x.long { "long" } else { "short" },
                gmt4(x.t_open),
                gmt4(x.t_close),
                x.lots,
                ENDS.get(x.end).copied().unwrap_or("other"),
                x.usd_in,
                x.net_pct,
                x.net_pct / r,
                x.mfe_pct / r,
                x.mae_pct / r,
                x.net_usd,
                x.net_usd / cfg.rd * 100.0,
                x.granted,
            );
            for &t in &x.touch {
                pt.push('\t');
                if t != 0 {
                    let _ = write!(pt, "{t}");
                }
            }
            pt.push('\n');
        }
        cell_rows(&mut ct, id, ph, &ts, &cfg, "");
        if cfg.rq > 0.0 {
            let (lots2, two) = doubled(&g.fd, &cfg, fc);
            cell_rows(&mut ct, id, ph, &trades(&lots2, &two), &two, "_2q");
        }
    }
    put(out, "rr-lots.tsv", &lt)?;
    put(out, "rr-positions.tsv", &pt)?;
    put(out, "rr-cells.tsv", &ct)
}
