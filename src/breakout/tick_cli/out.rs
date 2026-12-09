//! Писатели файлов результата `breakout tick`: сделки и сводки (`write_outputs`), заявки, сетапы, воронка, отказы входа, сигналы, исключения, уровни, подробности.

use crate::breakout::data::{Sym, MIN_MS, SCALE, START_DAY};
use crate::breakout::levels::build_levels_tracked;
use crate::breakout::orders::{write_orders_rows, SetupCtx, ORDERS_HEADER, SETUP_HEADER};
use crate::breakout::params::{ExitCfg, Params};
use crate::breakout::tick::{
    cons_range, exit_natr, gate_unit, old_entry, tape_last_side, Cursor, EntryRej, TSig,
    TickResult, TradeSrc, Watch, DAY_MS,
};
use crate::breakout::{funnel, Side};
use anyhow::Result;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub(in crate::breakout) fn write_outputs(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    r: &TickResult,
) -> Result<()> {
    let mut t = String::from(
        "sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day,sig_ms,entry_ms,exit_ms\n",
    );
    for x in &r.trades {
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{},{},{},{}",
            syms[x.sym as usize].name,
            x.level,
            x.sig_min,
            x.entry_ms / MIN_MS,
            x.exit_ms / MIN_MS,
            x.entry_px,
            x.kind.name(),
            x.takes,
            x.gross,
            x.fees,
            x.funding,
            x.net,
            x.entry_ms / DAY_MS - START_DAY as i64,
            x.sig_ms,
            x.entry_ms,
            x.exit_ms
        );
    }
    fs::write(dir.join(format!("{}-trades.csv", side.name())), t)?;
    // TK-773 (`zn`): номер попытки по уровню — строки в порядке trades.csv; файл только при перезаходах
    if r.trades.iter().any(|x| x.att > 1) {
        let mut l = String::from("sym,level,sig_ms,att\n");
        for x in &r.trades {
            let _ = writeln!(
                l,
                "{},{},{},{}",
                syms[x.sym as usize].name, x.level, x.sig_ms, x.att
            );
        }
        fs::write(dir.join(format!("{}-att.csv", side.name())), l)?;
    }
    // TK-677: лоты сделок при включённом втором входе — строки в порядке trades.csv; `lot2 = 0` — вошёл только лот 1
    if r.trades.iter().any(|x| x.net1.is_some()) {
        let mut l = String::from(
            "sym,level,sig_ms,lot2,kind1,kind2,net1,net2,entry2_ms,entry2_px_e8
",
        );
        for x in &r.trades {
            let n1 = x.net1.unwrap_or(x.net);
            let (k2, ms2, px2) = x
                .lot2
                .as_ref()
                .map_or(("", 0, 0), |t2| (t2.kind.name(), t2.entry_ms, t2.entry_px));
            let _ = writeln!(
                l,
                "{},{},{},{},{},{},{:.6},{:.6},{},{}",
                syms[x.sym as usize].name,
                x.level,
                x.sig_ms,
                u8::from(x.lot2.is_some()),
                x.kind1.name(),
                k2,
                n1,
                x.net - n1,
                ms2,
                px2
            );
        }
        fs::write(dir.join(format!("{}-lots.csv", side.name())), l)?;
    }
    // TK-953 (`x2`): lot 2 and the add-on lot (lot 3) of every trade — rows in the order of trades.csv; the file only with `x2`
    if r.trades.iter().any(|x| x.x2net.is_some()) {
        let mut l = String::from(
            "sym,level,sig_ms,net1,lot2,entry2_ms,entry2_px_e8,kind2,net2,lot3,entry3_ms,entry3_px_e8,kind3,net3
",
        );
        for x in &r.trades {
            let [n2, n3] = x.x2net.unwrap_or([0.0; 2]);
            let lot = |t: Option<&crate::breakout::tick::TickOut>| {
                t.map_or((0, 0, 0, ""), |t| {
                    (1, t.entry_ms, t.entry_px, t.kind.name())
                })
            };
            let (f2, m2, p2, k2) = lot(x.lot2.as_ref());
            let (f3, m3, p3, k3) = lot(x.lot3.as_ref());
            let _ = writeln!(
                l,
                "{},{},{},{:.6},{},{},{},{},{:.6},{},{},{},{},{:.6}",
                syms[x.sym as usize].name,
                x.level,
                x.sig_ms,
                x.net1.unwrap_or(x.net),
                f2,
                m2,
                p2,
                k2,
                n2,
                f3,
                m3,
                p3,
                k3,
                n3
            );
        }
        fs::write(dir.join(format!("{}-x2.csv", side.name())), l)?;
    }
    // TK-968 (`xbe`): the fate of the row per lot (0 none, 1 armed, 2 at or beyond the entry price at the first print) — rows in the order of trades.csv; the file only with `xbe`
    if r.trades.iter().any(|x| x.xbe.is_some()) {
        let mut l = String::from("sym,level,sig_ms,lot1,lot2,lot3\n");
        for x in &r.trades {
            let [a, b, c] = x.xbe.unwrap_or([0; 3]);
            let _ = writeln!(
                l,
                "{},{},{},{},{},{}",
                syms[x.sym as usize].name, x.level, x.sig_ms, a, b, c
            );
        }
        fs::write(dir.join(format!("{}-xbe.csv", side.name())), l)?;
    }
    // TK-936 (`lq`): части лесенки входа — строка на часть (исполненная или нет), сделки в порядке trades.csv; деньги части — `net`
    if r.trades.iter().any(|x| !x.lq.is_empty()) {
        let mut l = String::from(
            "sym,level,sig_ms,j,part,d_pm,trig_px_e8,u,filled,immediate,end_ms,entry_ms,entry_px_e8,exit_ms,exit_kind,takes,net\n",
        );
        for x in &r.trades {
            for q in &x.lq {
                let (filled, immediate) = match q.dec {
                    crate::breakout::tick::PartDec::Fill { immediate, .. } => {
                        (1, u8::from(immediate))
                    }
                    _ => (0, 0),
                };
                let _ = writeln!(
                    l,
                    "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6}",
                    syms[x.sym as usize].name,
                    x.level,
                    x.sig_ms,
                    q.part.j,
                    q.part.kind.name(),
                    q.part.d_pm,
                    side.s() * q.part.trig,
                    q.part.u,
                    filled,
                    immediate,
                    q.dec.end_ms(),
                    q.entry_ms,
                    q.entry_px,
                    q.exit_ms,
                    q.exit.map_or("", |k| k.name()),
                    q.takes,
                    q.net
                );
            }
        }
        fs::write(dir.join(format!("{}-ladder.csv", side.name())), l)?;
    }
    let mut d = String::from("day,pnl\n");
    for (i, v) in r.daily.iter().enumerate() {
        let _ = writeln!(d, "{i},{v:.6}");
    }
    fs::write(dir.join(format!("{}-daily.csv", side.name())), d)?;
    let mut cd = String::from("sym,day,pnl\n");
    for ((si, day), v) in &r.coinday {
        let _ = writeln!(cd, "{},{day},{v:.6}", syms[*si as usize].name);
    }
    fs::write(dir.join(format!("{}-coinday.csv", side.name())), cd)?;
    Ok(())
}

/// TK-743 (`--keep-orders`): все заявки сделок — `<side>-orders.csv` (формат — `docs/COMMANDS.md`, «Журнал заявок»); строки сделок в порядке `trades.csv`.
pub(super) fn write_orders(dir: &Path, syms: &[Sym], side: Side, r: &TickResult) -> Result<()> {
    let mut t = String::from(ORDERS_HEADER);
    for x in &r.trades {
        write_orders_rows(&mut t, syms, x);
    }
    fs::write(dir.join(format!("{}-orders.csv", side.name())), t)?;
    Ok(())
}

/// TK-743 (`--keep-orders`): уровни сетапа каждой сделки — `<side>-setup.csv`.
pub(super) fn write_setup(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    p: &Params,
    sigs: &[TSig],
    r: &TickResult,
) -> Result<()> {
    let mut ctx = SetupCtx::new(syms, side, p, sigs);
    let mut t = String::from(SETUP_HEADER);
    for i in 0..r.trades.len() {
        ctx.rows(&mut t, &r.trades, i);
    }
    fs::write(dir.join(format!("{}-setup.csv", side.name())), t)?;
    Ok(())
}

/// TK-749 (`P42_FUNNEL`): счётчики уровней `<side>-funnel.csv`, уровни периода `<side>-funnel-levels.csv` (`funnel::ROW_HEADER`) и события после кандидата `<side>-funnel-sig.csv`
/// (`kind,sym,level,minute,detail`: `sig` — сигнал по ленте; `rej` — отказ портфеля, причина 0 уровень уже торговался, 1 монета занята, 2 пауза монеты, 3 общая пауза, 4 потолок P; `ent` — отказ входа). Только период воронки.
pub(super) fn write_funnel(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    sigs: &[TSig],
    r: &TickResult,
) -> Result<()> {
    let name = side.name();
    fs::write(dir.join(format!("{name}-funnel.csv")), funnel::csv_levels())?;
    fs::write(
        dir.join(format!("{name}-funnel-levels.csv")),
        funnel::csv_rows(),
    )?;
    let (lo, hi) = funnel::range();
    let inside = |m: usize| m >= lo && m < hi;
    let mut t = String::from("kind,sym,level,minute,detail\n");
    for sg in sigs.iter().filter(|x| inside(x.t as usize)) {
        let _ = writeln!(
            t,
            "sig,{},{},{},",
            syms[usize::from(sg.sym)].name,
            sg.level,
            sg.t
        );
    }
    for (si, level, min, why) in r.rej_log.iter().filter(|x| inside(x.2 as usize)) {
        let _ = writeln!(t, "rej,{},{level},{min},{why}", syms[usize::from(*si)].name);
    }
    for (si, level, ms, why) in &r.entry_rej {
        let m = (*ms / MIN_MS) as usize;
        if inside(m) {
            let w = match why {
                EntryRej::Beyond => "beyond",
                EntryRej::Stale => "stale",
                EntryRej::Unfilled => "unfilled",
                EntryRej::Touched => "touched",
                EntryRej::NoTick => "notick",
                EntryRej::NoRoom => "noroom",
                EntryRej::Zone => "zone",
            };
            let _ = writeln!(t, "ent,{},{level},{m},{w}", syms[usize::from(*si)].name);
        }
    }
    fs::write(dir.join(format!("{name}-funnel-sig.csv")), t)?;
    Ok(())
}

/// §13.16: отвергнутые входом по ленте сигналы — `<side>-entryrej.csv` (только при `ew > 0`).
pub(super) fn write_entry_rej(dir: &Path, syms: &[Sym], side: Side, r: &TickResult) -> Result<()> {
    let mut t = String::from("sym,level,sig_ms,why\n");
    for (si, level, ms, why) in &r.entry_rej {
        let w = match why {
            EntryRej::Beyond => "beyond",
            EntryRej::Stale => "stale",
            EntryRej::Unfilled => "unfilled",
            EntryRej::Touched => "touched",
            EntryRej::NoTick => "notick",
            EntryRej::NoRoom => "noroom",
            EntryRej::Zone => "zone",
        };
        let _ = writeln!(t, "{},{level},{ms},{w}", syms[*si as usize].name);
    }
    fs::write(dir.join(format!("{}-entryrej.csv", side.name())), t)?;
    Ok(())
}

/// TK-676 (`vf > 0`): расстояние стопа от волатильности по сделкам — `<side>-vstop.csv`: `vd_pm` — тысячные процента цены входа (−1 — нет значения источника,
/// остался жёсткий `s`), `natr_e8` — NATR выхода на сигнале (для отношения стоп / тейк).
pub(super) fn write_vstop(dir: &Path, syms: &[Sym], side: Side, r: &TickResult) -> Result<()> {
    let mut t = String::from("sym,level,sig_ms,vd_pm,natr_e8\n");
    for x in &r.trades {
        let _ = writeln!(
            t,
            "{},{},{},{},{}",
            syms[x.sym as usize].name, x.level, x.sig_ms, x.vd_pm, x.natr_e8
        );
    }
    fs::write(dir.join(format!("{}-vstop.csv", side.name())), t)?;
    Ok(())
}

/// §13.28 (`mk > 0`, TK-688 `e1t != 0`): счётчики заявок мейкера — `<side>-maker.json`: лот 1 (заполнено, не заполнено, снято уровнем, заявок = сумма), число отказов
/// `notick` и лот 2 (`e2`: сразу, позже, отменён, отказ — как `lot2_[…]` в `meta.json`).
pub(super) fn write_maker(dir: &Path, side: Side, r: &TickResult) -> Result<()> {
    let n_of = |w: EntryRej| r.entry_rej.iter().filter(|x| x.3 == w).count();
    let [filled, unfilled, touched] = r.mk;
    let rec = serde_json::json!({
        "orders": filled + unfilled + touched,
        "filled": filled, "unfilled": unfilled, "touched": touched,
        "notick": n_of(EntryRej::NoTick),
        "lot2_[now,later,cancelled,rejected]": r.lot2,
    });
    fs::write(
        dir.join(format!("{}-maker.json", side.name())),
        serde_json::to_string_pretty(&rec)?,
    )?;
    Ok(())
}

/// Окно возраста для справочной колонки заменителя в `P42_SIGS`, мс (верхняя граница сетки калибровки §13.16).
const SIGS_CAP_MS: i64 = 5000;

/// `P42_SIGS=<сутки от>:<сутки до>` (сутки от 01.09): по каждому сигналу задания — `<side>-sigs.csv` для калибровки §13.16: монета,
/// уровень, время сигнала, цена уровня, цена и возраст последней сделки стороны ≤ `сигнал + lat` (окно 5 с), вход прежней модели.
pub(super) fn write_sigs(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    sigs: &[TSig],
    ex: &ExitCfg,
    src: &dyn TradeSrc,
    days: (usize, usize),
) -> Result<()> {
    let mut t = String::from(
        "sym,level,sig_ms,level_px_e8,proxy_px_e8,proxy_age_ms,old_entry_ms,old_entry_px_e8\n",
    );
    for sg in sigs {
        let d = usize::from(sg.day);
        if d < days.0 || d > days.1 {
            continue;
        }
        let sym = &syms[sg.sym as usize];
        let proxy = src.day(&sym.name, d).and_then(|ticks| {
            tape_last_side(
                src,
                &sym.name,
                d,
                &ticks,
                sg.ms + ex.lat_ms,
                side == Side::Short,
                SIGS_CAP_MS,
            )
        });
        let old = old_entry(src, sym, side, sg, ex);
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{},{}",
            sym.name,
            sg.level,
            sg.ms,
            side.s() * sg.lp,
            proxy.map_or(String::new(), |(p, _)| p.to_string()),
            proxy.map_or(String::new(), |(_, a)| a.to_string()),
            old.map_or(String::new(), |(m, _)| m.to_string()),
            old.map_or(String::new(), |(_, p)| p.to_string()),
        );
    }
    fs::write(dir.join(format!("{}-sigs.csv", side.name())), t)?;
    Ok(())
}

/// `P42_SIGSX=<сутки от>:<сутки до>` (§13.17): по каждому сигналу задания — `<side>-sigsx.csv`: монета, уровень, время сигнала, расстояние,
/// цена уровня на сигнале, рождение/конец уровня (минуты), бар первого пивота, NATR минуты `t−1` (×1e8), члены версии уровня на сигнале (`бар:цена|…`).
pub(in crate::breakout) fn write_sigsx(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    p: &Params,
    sigs: &[TSig],
    days: (usize, usize),
) -> Result<()> {
    let mut cache: HashMap<u16, Vec<crate::breakout::levels::Level>> = HashMap::new();
    let mut t =
        String::from("sym,level,sig_ms,dist_e8,level_px_e8,born,end,first_bar,natr_e8,members\n");
    for sg in sigs {
        let d = usize::from(sg.day);
        if d < days.0 || d > days.1 {
            continue;
        }
        let sym = &syms[sg.sym as usize];
        let levels = cache
            .entry(sg.sym)
            .or_insert_with(|| build_levels_tracked(sym, &p.sig.lv, side, true));
        let lv = &levels[sg.level as usize];
        let si = lv.segs.iter().rposition(|(m, _)| *m <= sg.t).unwrap_or(0);
        // TK-668: у уровней источника (`lx ≠ 0`) журнала членов нет — столбец пуст
        let mem: Vec<String> = lv
            .mem
            .get(si)
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|(b, px)| format!("{b}:{px}"))
            .collect();
        // TK-776 V1: столбец NATR — единица живости (`ug`; без него NATR `natr_p`, как раньше)
        let natr = gate_unit(sym, &p.sig).map_or(-1, |n| n[sg.t as usize - 1]);
        let _ = writeln!(
            t,
            "{},{},{},{},{},{},{},{},{},{}",
            sym.name,
            sg.level,
            sg.ms,
            sg.dist,
            side.s() * sg.lp,
            lv.born,
            lv.end,
            lv.first_bar,
            natr,
            mem.join("|"),
        );
    }
    fs::write(dir.join(format!("{}-sigsx.csv", side.name())), t)?;
    Ok(())
}

/// Ступеней отклонения в `P42_EXC` (шаг 0.25 NATR, 0.25 … 5.0).
const EXC_STEPS: usize = 20;

/// `P42_EXC=<горизонт, мин>:<окно проторговки W, мин>` (§13.31 шаг 0, описательно, P&L нет): по каждому сигналу задания — `<side>-exc.csv`: первые моменты
/// (мс от сигнала, −1 — не было за горизонт) касания уровня (`p ≥ L`), «продолжения» (`p ≥ L + 1·NATR`), ухода цены против позиции на `k·0.25·NATR` ниже уровня
/// (`l1…l20`) и ниже дальнего края проторговки (`r0…r20`, `r0` — на краю и ниже); сделки — строго после `сигнал + lat`, после касания и продолжения просмотр идёт
/// только пока не найдено продолжение. Единица `u = |L|·NATR` (NATR выхода на сигнале, как у `Pos`).
#[allow(clippy::too_many_arguments)]
pub(super) fn write_exc(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    sigs: &[TSig],
    ex: &ExitCfg,
    src: &dyn TradeSrc,
    hz_min: i64,
    w: usize,
) -> Result<()> {
    let s = side.s();
    let mut t = String::from(
        "sym,level,sig_ms,sig_min,dist_e8,lp_e8,natr_e8,nvalid_rng,rlo_e8,rhi_e8,touch,up1",
    );
    for k in 1..=EXC_STEPS {
        let _ = write!(t, ",l{k}");
    }
    for k in 0..=EXC_STEPS {
        let _ = write!(t, ",r{k}");
    }
    t.push('\n');
    for sg in sigs {
        let sym = &syms[sg.sym as usize];
        let natr = exit_natr(sym, ex, sg.t as usize);
        if natr <= 0 {
            continue;
        }
        let u = (i128::from(sg.lp.abs()) * i128::from(natr) / i128::from(SCALE)) as i64;
        if u <= 0 {
            continue;
        }
        let rng = cons_range(sym, s, sg.t as usize, w);
        let t0 = sg.ms + ex.lat_ms;
        let end = sg.ms + hz_min * 60_000;
        let mut cur = Cursor::new(src, &sym.name, usize::from(sg.day), sg.idx as usize + 1);
        let (mut touch, mut up1) = (-1i64, -1i64);
        let mut l = [-1i64; EXC_STEPS];
        let mut r = [-1i64; EXC_STEPS + 1];
        let (mut nl, mut nr) = (0usize, 0usize);
        while let Some((ms, px, _)) = cur.next_tick() {
            if ms > end {
                break;
            }
            if ms <= t0 {
                continue;
            }
            let rel = ms - sg.ms;
            let p = s * px;
            if touch < 0 {
                if p >= sg.lp {
                    touch = rel;
                } else {
                    let d = ((sg.lp - p) as i128 * 4 / i128::from(u)) as usize;
                    while nl < d.min(EXC_STEPS) {
                        l[nl] = rel;
                        nl += 1;
                    }
                    if let Some((rlo, _)) = rng {
                        if p <= rlo {
                            let d = 1 + ((rlo - p) as i128 * 4 / i128::from(u)) as usize;
                            while nr < d.min(EXC_STEPS + 1) {
                                r[nr] = rel;
                                nr += 1;
                            }
                        }
                    }
                }
            }
            if touch >= 0 && up1 < 0 && p >= sg.lp + u {
                up1 = rel;
            }
            if touch >= 0 && up1 >= 0 {
                break;
            }
        }
        let (rlo, rhi, nv) = rng.map_or((String::new(), String::new(), 0), |(a, b)| {
            ((s * a).to_string(), (s * b).to_string(), 1)
        });
        let _ = write!(
            t,
            "{},{},{},{},{},{},{},{nv},{rlo},{rhi},{touch},{up1}",
            sym.name,
            sg.level,
            sg.ms,
            sg.t,
            sg.dist,
            s * sg.lp,
            natr
        );
        for v in l {
            let _ = write!(t, ",{v}");
        }
        for v in r {
            let _ = write!(t, ",{v}");
        }
        t.push('\n');
    }
    fs::write(dir.join(format!("{}-exc.csv", side.name())), t)?;
    Ok(())
}

/// `P42_LEVELS=1` (§13.17): все уровни всех монет задания — `<side>-levels.csv`: монета, номер, рождение, конец (минуты; `u32::MAX` — до
/// конца данных), бар первого пивота, версии цены (`минута:цена|…`) и члены каждой версии (`бар:цена,…` через `|`, по версиям).
pub(in crate::breakout) fn write_levels(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    p: &Params,
) -> Result<()> {
    let mut t = String::from(
        "sym,level,born,end,first_bar,segs,members
",
    );
    for sym in syms {
        for (i, lv) in build_levels_tracked(sym, &p.sig.lv, side, true)
            .iter()
            .enumerate()
        {
            let segs: Vec<String> = lv.segs.iter().map(|(m, px)| format!("{m}:{px}")).collect();
            let mem: Vec<String> = lv
                .mem
                .iter()
                .map(|v| {
                    v.iter()
                        .map(|(b, px)| format!("{b}:{px}"))
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .collect();
            let _ = writeln!(
                t,
                "{},{i},{},{},{},{},{}",
                sym.name,
                lv.born,
                lv.end,
                lv.first_bar,
                segs.join("|"),
                mem.join("|"),
            );
        }
    }
    fs::write(dir.join(format!("{}-levels.csv", side.name())), t)?;
    Ok(())
}

/// TK-855 `P42_WATCH=1`: levels alive at each coin's last data minute — `<side>-watch.csv`: coin, level number (as in `setup.csv`), setting
/// minute of the last price version and the last data minute (minutes of the grid), level price, far edge of the entry zone (empty — no price bound)
/// and the close of the last minute, ×1e8; coins in order, levels by number.
pub(in crate::breakout) fn write_watch(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    w: &[(u16, Watch)],
) -> Result<()> {
    let mut t = String::from(
        "sym,level,set_min,last_min,px_e8,zone_e8,close_e8
",
    );
    for (si, x) in w {
        let zone = x.zone_e8.map_or(String::new(), |z| z.to_string());
        let _ = writeln!(
            t,
            "{},{},{},{},{},{zone},{}",
            syms[*si as usize].name, x.level, x.set, x.last, x.px_e8, x.close_e8
        );
    }
    fs::write(dir.join(format!("{}-watch.csv", side.name())), t)?;
    Ok(())
}

/// `P42_DETAIL=1`: построчно (JSONL) всё, что нужно для графика сделки — уровень на сигнале с членами, ноги, NATR.
pub(super) fn write_detail(
    dir: &Path,
    syms: &[Sym],
    side: Side,
    p: &Params,
    r: &TickResult,
) -> Result<()> {
    let mut cache: HashMap<u16, Vec<crate::breakout::levels::Level>> = HashMap::new();
    let mut t = String::new();
    for (i, x) in r.trades.iter().enumerate() {
        let sym = &syms[x.sym as usize];
        let levels = cache
            .entry(x.sym)
            .or_insert_with(|| build_levels_tracked(sym, &p.sig.lv, side, true));
        let lv = &levels[x.level as usize];
        let si = lv
            .segs
            .iter()
            .rposition(|(m, _)| *m <= x.sig_min)
            .unwrap_or(0);
        let mut rec = serde_json::json!({
            "i": i, "sym": sym.name, "side": side.name(), "level": x.level,
            "born": lv.born, "end": lv.end, "first_bar": lv.first_bar,
            "level_px_e8": lv.segs[si].1, "members": lv.mem.get(si).map_or(&[][..], Vec::as_slice),
            "sig_ms": x.sig_ms, "sig_min": x.sig_min, "dist_e8": x.dist,
            "entry_ms": x.entry_ms, "entry_px_e8": x.entry_px, "exit_ms": x.exit_ms,
            "kind": x.kind.name(), "takes": x.takes, "natr_e8": x.natr_e8,
            "legs": x.legs.iter().map(|l| serde_json::json!([l.ms, l.px, l.u, l.maker])).collect::<Vec<_>>(),
            "gross": x.gross, "fees": x.fees, "funding": x.funding, "net": x.net,
        });
        if p.sig.ap != 0 {
            rec["ws"] = serde_json::Value::Bool(x.ws);
        }
        // TK-811: признаки слабого пробоя на минуте сигнала (`kv` — маска: 1 закол каскада, 2 нет ноги с объёмом; `k` — ступеней заколото; `v` — объём ноги ×1000, −1 нет базы)
        if p.sig.kc > 0 || p.sig.ov_m > 0 {
            let lp = side.s() * lv.segs[si].1;
            let (kv, k, v) = crate::breakout::weak::weak_at(
                sym,
                &p.sig,
                side.s(),
                (lp, lv.fresh_at(si)),
                x.sig_min as usize,
            );
            rec["weak"] = serde_json::json!({"kv": kv, "k": k, "v": v});
        }
        if let Some((ms, px)) = x.old_entry {
            rec["old_entry_ms"] = ms.into();
            rec["old_entry_px_e8"] = px.into();
        }
        if let Some((ms, px)) = x.tl {
            rec["tl"] = serde_json::json!([ms, px]);
        }
        if let Some(t2) = &x.lot2 {
            rec["kind1"] = x.kind1.name().into();
            rec["lot2"] = serde_json::json!({
                "entry_ms": t2.entry_ms, "entry_px_e8": t2.entry_px, "exit_ms": t2.exit_ms,
                "kind": t2.kind.name(), "takes": t2.takes,
                "legs": t2.legs.iter().map(|l| serde_json::json!([l.ms, l.px, l.u, l.maker])).collect::<Vec<_>>(),
            });
            if let Some((ms, px)) = t2.tl {
                rec["lot2"]["tl"] = serde_json::json!([ms, px]);
            }
        }
        // TK-773b (`jw`): сделка по сигналу линии — порог линии и e1 (третий лот)
        if x.line_px != 0 {
            rec["line_px_e8"] = x.line_px.into();
            if let Some(t3) = &x.lot3 {
                rec["lot3"] = serde_json::json!({
                    "entry_ms": t3.entry_ms, "entry_px_e8": t3.entry_px, "exit_ms": t3.exit_ms,
                    "kind": t3.kind.name(), "takes": t3.takes,
                    "legs": t3.legs.iter().map(|l| serde_json::json!([l.ms, l.px, l.u, l.maker])).collect::<Vec<_>>(),
                });
            }
        }
        // TK-808 (`gk`): ступени 2…K лесенки первой пачки — лимит, размер, исход заявки; исполненные — лот
        if !x.lad.is_empty() {
            rec["ladder"] = x
                .lad
                .iter()
                .map(|g| {
                    let mut r = serde_json::json!({
                        "j": g.j, "limit_px_e8": side.s() * g.limit, "u": g.u, "stop_px_e8": g.stop.map(|s| side.s() * s),
                        "end_ms": g.end.ms, "filled": g.end.filled, "why": g.end.why,
                    });
                    if let Some(o) = &g.out {
                        r["entry_ms"] = o.entry_ms.into();
                        r["entry_px_e8"] = o.entry_px.into();
                        r["exit_ms"] = o.exit_ms.into();
                        r["kind"] = o.kind.name().into();
                        r["takes"] = o.takes.into();
                        r["legs"] = o
                            .legs
                            .iter()
                            .map(|l| serde_json::json!([l.ms, l.px, l.u, l.maker]))
                            .collect::<Vec<_>>()
                            .into();
                    }
                    r
                })
                .collect::<Vec<_>>()
                .into();
        }
        t.push_str(&rec.to_string());
        t.push('\n');
    }
    fs::write(dir.join(format!("{}-detail.jsonl", side.name())), t)?;
    Ok(())
}

/// TK-683: память процесса из `/proc/self/status` (сейчас и пик) — строка журнала, на результат не влияет.
pub(super) fn mem_line(stage: &str) -> String {
    let st = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let gb = |key: &str| {
        st.lines()
            .find_map(|l| l.strip_prefix(key))
            .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<f64>().ok())
            .map_or(0.0, |kb| kb / 1_048_576.0)
    };
    format!(
        "память {stage}: сейчас {:.2} ГБ, пик {:.2} ГБ",
        gb("VmRSS:"),
        gb("VmHWM:")
    )
}
