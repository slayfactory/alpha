//! The stand-aside decision and the frozen / skipped window sets: port of `levers_agg.decide` (`coin_fit_agg.choose` over the base money of the coin's earlier burst windows) and of `wick_only.stage_frozen` +
//! the critic's `skipw.py` (the armed windows of the main selector the frozen run does not hold).
//!
//! The row index `w` of a window is its place in the concatenation of the shard files of `levers.stage_run` (coins with at least `MINKNOWN + 1` bursts, sorted by their burst count, dealt out `coins[shard::nsh]`,
//! the shard files in the order of their names); the stored `frozen.npz` / `skipped.npz` carry that index, so it is rebuilt the same way.

use super::windows::WinRow;

/// `coin_fit.MEVAL` / `coin_fit.MINEVAL`: the last 8 earlier burst windows decide, at least 3 are needed.
const MEVAL: usize = 8;
const MINEVAL: usize = 3;
/// `coin_fit.KNOWN`: a burst is known at D when its last event + 20 min <= D.
const KNOWN: f64 = 1_200_000.0;

/// The decision of one armed window: `Some(v)` with `v >= 0` the variant, `Some(-1)` stand aside, `None` not decided.
pub type Vf = Option<i32>;

/// The history windows of a coin in the order of `levers_agg.pools` (`t_first` ascending, NaN last): `(t_last, row index)`.
fn pool_of(rows: &[(usize, &WinRow)]) -> Vec<(f64, usize)> {
    let mut h: Vec<(f64, f64, usize)> = rows
        .iter()
        .filter(|(_, r)| r.fam == 0 && r.status == 0 && r.nk >= 2)
        .map(|&(w, r)| (r.t_first, r.t_last, w))
        .collect();
    h.sort_by(|a, b| match (a.0.is_nan(), b.0.is_nan()) {
        (true, true) => std::cmp::Ordering::Equal,
        (true, false) => std::cmp::Ordering::Greater,
        (false, true) => std::cmp::Ordering::Less,
        (false, false) => a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal),
    });
    h.into_iter().map(|(_, tl, w)| (tl, w)).collect()
}

/// `coin_fit_agg.choose`: the best variant by the summed base money of the last `MEVAL` earlier burst windows, -1 when the best sum is not above zero, `None` with fewer than `MINEVAL` such windows.
pub fn choose(pool: &[(f64, usize)], money: &dyn Fn(usize) -> [f64; 4], d: f64) -> Vf {
    let known: Vec<usize> = pool
        .iter()
        .filter(|(tl, _)| tl + KNOWN <= d)
        .map(|&(_, w)| w)
        .collect();
    let take = known.len().saturating_sub(MEVAL);
    let last = known.get(take..).unwrap_or(&[]);
    if last.len() < MINEVAL {
        return None;
    }
    let mut sc = [0.0f64; 4];
    for (k, &w) in last.iter().enumerate() {
        let m = money(w);
        for (s, v) in sc.iter_mut().zip(m) {
            // numpy `sum(axis=0)` starts from the first row, then adds the next rows in order
            if k == 0 {
                *s = v;
            } else {
                *s += v;
            }
        }
    }
    let mut b = 0usize;
    for (i, v) in sc.iter().enumerate() {
        if *v > sc.get(b).copied().unwrap_or(f64::NEG_INFINITY) {
            b = i;
        }
    }
    let best = sc.get(b).copied().unwrap_or(0.0);
    Some(if best > 0.0 {
        i32::try_from(b).unwrap_or(0)
    } else {
        -1
    })
}

/// The frozen and skipped sets.
pub struct Sets {
    /// `Wf` rows of `frozen.npz`: w, coin, D, wend, vf, nk (sorted by coin, D)
    pub frozen: Vec<[f64; 6]>,
    /// `Wf` rows + `why` of `skipped.npz` (w order): w, coin, D, wend, vf (0), nk, why (0 stood aside, 1 not decided)
    pub skipped: Vec<[f64; 7]>,
    /// `Bf` of `frozen.npz`: w, coin, vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre
    pub bf: Vec<[f64; 13]>,
    /// armed fam-1 status-0 windows, decided, run (vf >= 0)
    pub n_armed: usize,
    pub n_decided: usize,
    pub n_run: usize,
    /// the variants of the run windows: counts of vf 0 .. 3
    pub variants: [usize; 4],
}

fn f(x: usize) -> f64 {
    crate::wickwalk::num::f64_from_usize(x)
}

/// `stage_frozen` + `skipw.py` over the global window table (`rows` in `w` order).
pub fn sets(rows: &[WinRow]) -> Sets {
    sets_with(rows, false)
}

/// `sets`, with the D7 switch (TK-1125): `all_armed` keeps every armed window with tape (status 0) in the frozen / skipped sets, also one in which the main selector («top 20, 24 h») arms no second;
/// `false` is the stored rule. The stand-aside decision of a window is the same either way (it reads the coin's earlier burst windows only).
pub fn sets_with(rows: &[WinRow], all_armed: bool) -> Sets {
    // per coin: the rows (w, row)
    let mut by_coin: std::collections::BTreeMap<usize, Vec<(usize, &WinRow)>> =
        std::collections::BTreeMap::new();
    for (w, r) in rows.iter().enumerate() {
        by_coin.entry(r.coin).or_default().push((w, r));
    }
    let pools: std::collections::BTreeMap<usize, Vec<(f64, usize)>> =
        by_coin.iter().map(|(&c, v)| (c, pool_of(v))).collect();
    let money = |w: usize| rows.get(w).map_or([0.0; 4], |r| r.money);
    let mut vf: Vec<Vf> = vec![None; rows.len()];
    for (w, r) in rows.iter().enumerate() {
        if r.fam == 1 && r.status == 0 {
            if let Some(pl) = pools.get(&r.coin) {
                if let Some(slot) = vf.get_mut(w) {
                    *slot = choose(pl, &money, r.d);
                }
            }
        }
    }
    let mut frozen: Vec<[f64; 6]> = Vec::new();
    let mut skipped: Vec<[f64; 7]> = Vec::new();
    let mut bf: Vec<[f64; 13]> = Vec::new();
    let (mut n_armed, mut n_decided, mut variants) = (0usize, 0usize, [0usize; 4]);
    for (w, r) in rows.iter().enumerate() {
        if !(r.fam == 1 && r.status == 0 && (all_armed || r.armed_main)) {
            continue;
        }
        n_armed += 1;
        let v = vf.get(w).copied().flatten();
        let head = |vv: f64| [f(w), f(r.coin), r.d, r.wend, vv, f(r.nk)];
        match v {
            Some(x) if x >= 0 => {
                n_decided += 1;
                if let Some(c) = variants.get_mut(usize::try_from(x).unwrap_or(0)) {
                    *c += 1;
                }
                frozen.push(head(f64::from(x)));
            }
            Some(_) => {
                n_decided += 1;
                let h = head(0.0);
                skipped.push([h[0], h[1], h[2], h[3], h[4], h[5], 0.0]);
            }
            None => {
                let h = head(0.0);
                skipped.push([h[0], h[1], h[2], h[3], h[4], h[5], 1.0]);
            }
        }
    }
    // the base fills of the frozen variant, in the row order of the shards (w ascending)
    for (w, r) in rows.iter().enumerate() {
        let Some(Some(x)) = vf.get(w).copied() else {
            continue;
        };
        if x < 0 || !(r.fam == 1 && r.status == 0 && (all_armed || r.armed_main)) {
            continue;
        }
        for fl in &r.fills {
            let vid = fl.first().copied().unwrap_or(-1.0);
            if vid == f64::from(x) {
                let g = |i: usize| fl.get(i).copied().unwrap_or(f64::NAN);
                bf.push([
                    f(w),
                    f(r.coin),
                    g(0),
                    g(1),
                    g(2),
                    g(3),
                    g(4),
                    g(5),
                    g(6),
                    g(7),
                    g(8),
                    g(9),
                    g(10),
                ]);
            }
        }
    }
    let n_run = frozen.len();
    frozen.sort_by(|a, b| {
        a[1].partial_cmp(&b[1])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a[2].partial_cmp(&b[2]).unwrap_or(std::cmp::Ordering::Equal))
    });
    Sets {
        frozen,
        skipped,
        bf,
        n_armed,
        n_decided,
        n_run,
        variants,
    }
}
