//! Счёт монеты вселенной: исход каждой строки (сетап, минута, тик), граница Парето по осям, строки и сетапы.

use super::{UniRec, NAX, ROWS, ZONES};
use crate::breakout::data::Sym;
use crate::breakout::params::{Params, PortCfg, SigCfg};
use crate::breakout::tick::{
    run_tick, signals_for_coin, RunOpts, TSig, TickCtr, TickTrade, TradeSrc,
};
use crate::breakout::Side;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::atomic::AtomicUsize;

pub(super) static LO: AtomicUsize = AtomicUsize::new(0);
pub(super) static HI: AtomicUsize = AtomicUsize::new(0);

/// Граница Парето: строки одного сетапа в порядке минут; для каждой ступени зоны `k` строка нужна, если нет более ранней строки той же ступени, сдающей все оси не меньше.
/// Возвращает `kmask` по строкам (строки без исхода в `rows` быть не должны — вызывающий отбирает).
pub fn pareto(rows: &[(u16, [u8; NAX])]) -> Vec<u16> {
    let mut out = vec![0u16; rows.len()];
    for k in 0..ZONES.len() {
        let mut kept: Vec<usize> = Vec::new();
        for (i, (zm, q)) in rows.iter().enumerate() {
            if zm >> k & 1 == 0 {
                continue;
            }
            let dominated = kept
                .iter()
                .any(|&j| rows[j].1.iter().zip(q).all(|(a, b)| a >= b));
            if !dominated {
                kept.push(i);
                out[i] |= 1 << k;
            }
        }
    }
    out
}

/// Строка уровня для границы Парето: ступени зоны и квантованный вектор.
pub type PRow = (u16, [u8; NAX]);

/// Граница Парето с исходами: `levels[l]` — строки уровня по минутам; `sim` получает пачку `(уровень, строка)` и говорит, у каких из них есть исход (вход принят).
/// Минута без исхода порог не сдаёт и следующих не закрывает: строки без исхода выбывают, граница считается заново, пока на границе не останется несмоделированных строк.
/// Возвращает `kmask` по строкам и состояние (`1` — исход есть, `2` — входа не было, `0` — не моделировалась: закрыта более ранней строкой с исходом).
pub fn settle(
    levels: &[Vec<PRow>],
    mut sim: impl FnMut(&[(usize, usize)]) -> Vec<bool>,
) -> (Vec<Vec<u16>>, Vec<Vec<u8>>) {
    let mut state: Vec<Vec<u8>> = levels.iter().map(|v| vec![0u8; v.len()]).collect();
    loop {
        let mut batch: Vec<(usize, usize)> = Vec::new();
        for (l, rows) in levels.iter().enumerate() {
            let (alive, idx) = alive_rows(rows, &state[l]);
            for (j, m) in pareto(&alive).into_iter().enumerate() {
                if m != 0 && state[l][idx[j]] == 0 {
                    batch.push((l, idx[j]));
                }
            }
        }
        if batch.is_empty() {
            break;
        }
        let ok = sim(&batch);
        for (&(l, i), o) in batch.iter().zip(ok) {
            state[l][i] = if o { 1 } else { 2 };
        }
    }
    let km = levels
        .iter()
        .enumerate()
        .map(|(l, rows)| {
            let (alive, idx) = alive_rows(rows, &state[l]);
            let mut out = vec![0u16; rows.len()];
            for (j, m) in pareto(&alive).into_iter().enumerate() {
                out[idx[j]] = m;
            }
            out
        })
        .collect();
    (km, state)
}

/// Строки уровня, не отвергнутые входом (состояние ≠ 2), и их номера.
fn alive_rows(rows: &[PRow], st: &[u8]) -> (Vec<PRow>, Vec<usize>) {
    let idx: Vec<usize> = (0..rows.len()).filter(|&i| st[i] != 2).collect();
    (idx.iter().map(|&i| rows[i]).collect(), idx)
}

/// Результат монеты: строки файлов и счётчики.
#[derive(Default)]
pub(super) struct CoinOut {
    pub(super) text: String,
    pub(super) stext: String,
    pub(super) n_cand: usize,
    pub(super) n_sigs: usize,
    pub(super) n_setups: usize,
    pub(super) n_sim: usize,
    pub(super) n_front: usize,
    pub(super) n_rounds: usize,
}

/// Записи кандидат-минут монеты, накопленные хуками при расчёте её сигналов.
fn take_recs(name: &str) -> Vec<UniRec> {
    let mut out = Vec::new();
    if let Ok(mut r) = ROWS.lock() {
        let mut keep = Vec::with_capacity(r.len());
        for (n, v) in r.drain(..) {
            if n == name {
                out.extend(v);
            } else {
                keep.push((n, v));
            }
        }
        *r = keep;
    }
    out
}

type Sig = (TSig, u16, [u8; NAX]);

/// Одна монета: сигналы всех ступеней зоны → сетапы → граница Парето с исходами (сделки моделируются только на границе, портфель без ограничений) → строки файлов.
#[allow(clippy::too_many_arguments)]
pub(super) fn coin(
    i: usize,
    syms: &[Sym],
    jobs: &[(SigCfg, Side)],
    p: &Params,
    free: &PortCfg,
    side: Side,
    src: &dyn TradeSrc,
    stat_only: bool,
) -> CoinOut {
    let name = &syms[i].name;
    let mut outs: Vec<Vec<TSig>> = vec![Vec::new(); jobs.len()];
    let mut ctrs: Vec<TickCtr> = vec![TickCtr::default(); jobs.len()];
    signals_for_coin(&syms[i], i as u16, jobs, src, &mut outs, &mut ctrs);
    let recs = take_recs(name);
    let mut co = CoinOut {
        n_cand: recs.len(),
        ..CoinOut::default()
    };
    // сигналы: ключ (уровень, мс) → (сигнал, ступени зоны)
    let mut m: HashMap<(u32, i64), (TSig, u16)> = HashMap::new();
    for (k, v) in outs.iter().enumerate() {
        for sg in v {
            m.entry((sg.level, sg.ms)).or_insert((*sg, 0)).1 |= 1 << k;
        }
    }
    drop(outs);
    let r: HashMap<(u32, u32), &UniRec> = recs.iter().map(|r| ((r.li, r.t), r)).collect();
    let mut by_level: HashMap<u32, Vec<Sig>> = HashMap::new();
    for (sg, zm) in m.into_values() {
        co.n_sigs += 1;
        if let Some(rec) = r.get(&(sg.level, sg.t)) {
            by_level.entry(sg.level).or_default().push((sg, zm, rec.q));
        }
    }
    let mut lvs: Vec<u32> = by_level.keys().copied().collect();
    lvs.sort_unstable();
    // сетап: первая минута в зоне и вектор на ней
    let mut firsts: HashMap<u32, (u32, [u8; NAX], usize)> = HashMap::new();
    for rec in &recs {
        let e = firsts.entry(rec.li).or_insert((rec.t, rec.q, 0));
        e.2 += 1;
        if rec.t < e.0 {
            e.0 = rec.t;
            e.1 = rec.q;
        }
    }
    co.n_setups = firsts.len();
    let rows: Vec<Vec<Sig>> = lvs
        .iter()
        .map(|l| {
            let mut v = by_level.remove(l).unwrap_or_default();
            v.sort_unstable_by_key(|x| (x.0.t, x.0.ms));
            v
        })
        .collect();
    let inp: Vec<Vec<PRow>> = rows
        .iter()
        .map(|v| v.iter().map(|x| (x.1, x.2)).collect())
        .collect();
    let mut trades: HashMap<(u32, i64), TickTrade> = HashMap::new();
    let (km, state) = if stat_only {
        // замер: граница без исходов (оценка сверху)
        let km = inp.iter().map(|v| pareto(v)).collect::<Vec<_>>();
        let st = inp.iter().map(|v| vec![0u8; v.len()]).collect::<Vec<_>>();
        (km, st)
    } else {
        settle(&inp, |batch| {
            co.n_rounds += 1;
            let mut sigs: Vec<TSig> = batch.iter().map(|&(l, j)| rows[l][j].0).collect();
            sigs.sort_unstable_by_key(|s| (s.ms, s.dist, s.sym, s.level));
            co.n_sim += sigs.len();
            for t in run_tick(syms, &sigs, side, &p.exit, free, src, RunOpts::of(p)).trades {
                trades.insert((t.level, t.sig_ms), t);
            }
            batch
                .iter()
                .map(|&(l, j)| trades.contains_key(&(rows[l][j].0.level, rows[l][j].0.ms)))
                .collect()
        })
    };
    for (l, lv) in lvs.iter().enumerate() {
        let mut nf = 0usize;
        for (j, (sg, zm, q)) in rows[l].iter().enumerate() {
            let k = km[l][j];
            if k == 0 {
                continue;
            }
            nf += 1;
            let Some(tr) = trades.get(&(sg.level, sg.ms)) else {
                continue;
            };
            let _ = writeln!(
                co.text,
                "{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{}",
                sg.level,
                sg.t,
                sg.ms,
                zm,
                k,
                q[0],
                q[1],
                q[2],
                q[3],
                q[4],
                q[5],
                q[6],
                q[7],
                q[8],
                q[9],
                tr.entry_ms,
                tr.exit_ms,
                tr.entry_px,
                tr.kind.name(),
                tr.takes,
                tr.net,
                tr.dist
            );
        }
        let n_sim = state[l].iter().filter(|&&s| s != 0).count();
        if let Some((ft, fq, nc)) = firsts.get(lv) {
            let _ = writeln!(
                co.stext,
                "{name},{lv},{ft},{nc},{},{n_sim},{nf},{},{},{},{},{},{},{},{},{},{}",
                rows[l].len(),
                fq[0],
                fq[1],
                fq[2],
                fq[3],
                fq[4],
                fq[5],
                fq[6],
                fq[7],
                fq[8],
                fq[9]
            );
        }
        co.n_front += nf;
    }
    co
}
