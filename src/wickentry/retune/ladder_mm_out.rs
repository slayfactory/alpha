//! TK-1125 retune run M-MACD, the output half of the tables (`ladder_mm.rs` holds the reading): the files, the equality prints of § 2.
//! Files written by `retune ladder-mm-tables`: `mm-cells.tsv`, `mm-slices.md` (the reading, the labels, the thesis label), `mm-headline.md` (the best ladder against R1 and the run J ladder: return, drawdown, return / drawdown, return at equal drawdown,
//! `calmar` without 23 Oct, the drawdown axis, the risk columns, by month), `mm-curves.md` (Q3), `mm-stop.md` (the stop's reach, F3), `mm-cost-pick.tsv` (the rows of the cost pass of PS-1446 (f)).

use super::combos_tables::{draws_of, parse_f, read_tsv};
use super::ladder_mm::{
    boot_of, grid_of, load, mx, read_slice, thesis_label, Bt, LadderMmArgs, Mx, RowD, SliceRes,
    Table, COMBOS, LN, LR, LS, XS,
};
use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Everything the reading computed.
pub struct Reading {
    pub mxs: Vec<Option<Mx>>,
    pub slices: Vec<SliceRes>,
}

fn fx(x: f64, d: usize) -> String {
    if x.is_nan() {
        "n/a".to_string()
    } else if x.is_infinite() {
        if x > 0.0 { "inf" } else { "-inf" }.to_string()
    } else {
        format!("{x:.d$}")
    }
}

fn nf(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

fn med(v: &[f64]) -> f64 {
    let mut w: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    w.sort_by(f64::total_cmp);
    let n = w.len();
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        w.get(n / 2).copied().unwrap_or(f64::NAN)
    } else {
        (w.get(n / 2 - 1).copied().unwrap_or(f64::NAN) + w.get(n / 2).copied().unwrap_or(f64::NAN))
            / 2.0
    }
}

/// The reading of every slice: the metrics of every row, the bootstrap of the combo rows, the 20 slices.
pub fn read_all(t: &Table, a: &LadderMmArgs) -> Reading {
    let mxs: Vec<Option<Mx>> = t.rows.iter().map(|r| r.ok.then(|| mx(r, a.d0))).collect();
    let n = t
        .rows
        .iter()
        .filter(|r| r.ok)
        .flat_map(|r| r.days.iter().map(Vec::len))
        .filter(|&l| l > 0)
        .min()
        .unwrap_or(0);
    let idxs = draws_of(n, a.block, a.draws, a.seed);
    let boots: Vec<Option<Bt>> = t
        .rows
        .iter()
        .map(|r| {
            (r.ok && r.def.role == "combo" && r.def.setting == "default" && !r.days.is_empty())
                .then(|| boot_of(&r.days, &idxs, a.d0))
        })
        .collect();
    let mut slices = Vec::new();
    for c in COMBOS {
        for x in XS {
            if let Some(s) = read_slice(t, &boots, c, x, a, &mxs) {
                slices.push(s);
            }
        }
    }
    Reading { mxs, slices }
}

fn name_of(d: &super::ladder_mm::Def) -> String {
    if (1..=240).contains(&d.host) {
        format!("h{} ls {} ln {} lr {}", d.host, d.ls, d.ln, d.lr)
    } else {
        format!(
            "h{} (ls {} lk {} ln {} lr {} cap {})",
            d.host, d.ls, d.lk, d.ln, d.lr, d.cap
        )
    }
}

fn twin_of(t: &Table, r: &RowD) -> Option<usize> {
    let d = &r.def;
    let key = match d.role.as_str() {
        "stop" => super::ladder_mm::row_key(d.host, "off", "-", "-", "-"),
        "combo" => super::ladder_mm::row_key(d.host, "combo0", &d.combo, &d.setting, "-"),
        _ => return None,
    };
    t.by_key
        .get(&key)
        .copied()
        .filter(|&i| t.rows.get(i).is_some_and(|x| x.ok))
}

fn differs(t: &Table, i: usize) -> Option<bool> {
    let r = t.rows.get(i).filter(|r| r.ok)?;
    let w = t.rows.get(twin_of(t, r)?)?;
    Some(super::ladder_mm::book_key(r) != super::ladder_mm::book_key(w))
}

fn cells_tsv(t: &Table, rd: &Reading) -> String {
    let mut s = String::new();
    s.push_str("host\tls\tlk\tln\tlr\tcap\trole\tcombo\tsetting\tX\tok\tret_pct\tdd_pct\tdd_usd\tcalmar\tcalmar_ex23\tex23_dd_share_pct\tpos_months\tpos_weeks_pct\thi_days\tgap_max_h\tgap_over_15d\tliq_iso2\tliq_iso3\tliq_iso5\twipe_2500\tpeak_notional_usd\tpos_loss_usd\tloss_dep2\tloss_dep3\tloss_dep5\tloss_dep10\tdd_dep2\tdd_dep3\tdd_dep5\tdd_dep10\tret_oct\tret_nov\tret_dec\tcal_oct\tcal_nov\tcal_dec\tarm_share_pct\tlots\tstop_exits\tnet_bps_fill\tdiffers_from_twin\n");
    for (i, r) in t.rows.iter().enumerate() {
        let d = &r.def;
        let _ = write!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            d.host,
            d.ls,
            d.lk,
            d.ln,
            d.lr,
            d.cap,
            d.role,
            d.combo,
            d.setting,
            d.x,
            u8::from(r.ok)
        );
        if let Some(m) = rd.mxs.get(i).and_then(Option::as_ref) {
            let v = [
                m.ret,
                m.dd_pct,
                m.dd_usd,
                m.calmar,
                m.ex23,
                m.ex23_share,
                m.pos_m,
                m.pos_w,
                m.hi,
                m.gap_h,
                m.gap15,
                m.liq[0],
                m.liq[1],
                m.liq[2],
                m.wipe,
                m.peak,
                m.pos_loss,
                m.dep_loss[0],
                m.dep_loss[1],
                m.dep_loss[2],
                m.dep_loss[3],
                m.dep_dd[0],
                m.dep_dd[1],
                m.dep_dd[2],
                m.dep_dd[3],
                m.month[0],
                m.month[1],
                m.month[2],
                m.calm_m[0],
                m.calm_m[1],
                m.calm_m[2],
                m.arm_share,
                m.lots,
                m.stop_n,
                m.net_bps,
            ];
            for x in v {
                let _ = write!(s, "\t{}", fx(x, 4));
            }
        } else {
            for _ in 0..35 {
                s.push_str("\tn/a");
            }
        }
        let dv = differs(t, i).map_or("-", |b| if b { "1" } else { "0" });
        let _ = writeln!(s, "\t{dv}");
    }
    s
}

fn lab_note(t: &Table, a: &LadderMmArgs) -> String {
    if t.np < 4 {
        format!(
            "**p0 only, not the reading** (phases {:?}; the label of § 4 stays on the 4-phase medians)",
            a.phases
        )
    } else {
        "4-phase medians (the reading of § 4)".to_string()
    }
}

fn slices_md(t: &Table, rd: &Reading, a: &LadderMmArgs) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# TK-1125 run M-MACD: the reading by slice (PS-1443 § 4 + PS-1444 + PS-1445 + PS-1446) — {}\n",
        lab_note(t, a)
    );
    let _ = writeln!(
        s,
        "| slice | label | beaters (chance 4.2) | family-wise | R1 rank of {} / weak | best host by `calmar` (gain, 5 % end) | best plateau host (gain, 5 % end) | Q4 B2 B3 B4 B5 B6 | outside Nov | edge | DD lower in ≥ 95 % of draws vs R1 / vs R2 (of them `calmar` above) | why not «matters» |\n|---|---|---|---|---|---|---|---|---|---|---|---|",
        rd.slices.first().map_or(0, |x| x.n_hosts)
    );
    for sl in &rd.slices {
        let hostdesc = |row: Option<usize>| {
            row.and_then(|i| t.rows.get(i).map(|r| (i, r)))
                .map_or("-".to_string(), |(i, r)| {
                    let h = sl.hosts.iter().find(|h| h.row == i);
                    format!(
                        "{} {} ({}, {})",
                        r.def.host,
                        fx(
                            rd.mxs
                                .get(i)
                                .and_then(Option::as_ref)
                                .map_or(f64::NAN, |m| m.calmar),
                            2
                        ),
                        fx(h.map_or(f64::NAN, |h| h.diff), 2),
                        fx(h.map_or(f64::NAN, |h| h.lo), 2)
                    )
                })
        };
        let (pl, q4, on) = sl
            .plat
            .as_ref()
            .map_or(("-".to_string(), "-".to_string(), "-"), |p| {
                let h = sl.hosts.iter().find(|h| h.row == p.row);
                (
                    format!(
                        "{} ({}, {})",
                        p.host,
                        fx(h.map_or(f64::NAN, |h| h.diff), 2),
                        fx(h.map_or(f64::NAN, |h| h.lo), 2)
                    ),
                    p.q4.iter()
                        .map(|&b| if b { "1" } else { "0" })
                        .collect::<Vec<_>>()
                        .join(" "),
                    if p.out_nov { "yes" } else { "no" },
                )
            });
        let edge = if sl.edge.is_empty() || sl.label == "no" {
            "-".to_string()
        } else {
            format!("edge, not bracketed: {}", sl.edge.join("; "))
        };
        let _ = writeln!(
            s,
            "| {} X {} % | **{}** | {} | {} | {}{} | {} | {} | {} | {} | {} | {} / {} | {} |",
            sl.combo,
            sl.x,
            sl.label,
            sl.n_beat,
            sl.n_fw,
            sl.r1_rank,
            if sl.r1_weak {
                " **R1 weak in this slice**"
            } else {
                ""
            },
            hostdesc(sl.best_any),
            pl,
            q4,
            on,
            edge,
            format!("{} ({})", sl.dd95_r1.0, sl.dd95_r1.1),
            format!("{} ({})", sl.dd95_r2.0, sl.dd95_r2.1),
            sl.why.join("; ")
        );
    }
    // the thesis
    let cs: BTreeMap<u32, (usize, usize, usize)> = t
        .rows
        .iter()
        .filter_map(|r| grid_of(&r.def).map(|c| (r.def.host, c)))
        .collect();
    let list: Vec<(String, String, &'static str, Option<u32>)> = rd
        .slices
        .iter()
        .map(|x| {
            (
                x.combo.clone(),
                x.x.clone(),
                x.label,
                x.plat.as_ref().map(|p| p.host),
            )
        })
        .collect();
    let mut cnt: BTreeMap<&str, usize> = BTreeMap::new();
    for x in &rd.slices {
        *cnt.entry(x.label).or_insert(0) += 1;
    }
    let plat_hosts: HashSet<u32> = rd
        .slices
        .iter()
        .filter_map(|x| x.plat.as_ref().map(|p| p.host))
        .collect();
    // the correlation of the slices' host calmar vectors
    let vecs: Vec<Vec<f64>> = rd
        .slices
        .iter()
        .map(|x| {
            let mut v: Vec<(u32, f64)> = x.hosts.iter().map(|h| (h.host, h.cal)).collect();
            v.sort_by_key(|p| p.0);
            v.into_iter().map(|p| p.1).collect()
        })
        .collect();
    let mut cors = Vec::new();
    for (i, p) in vecs.iter().enumerate() {
        for q in vecs.iter().skip(i + 1) {
            cors.push(super::ladder_mm::pearson(p, q));
        }
    }
    let books: HashSet<Vec<u64>> = t
        .rows
        .iter()
        .filter(|r| r.ok)
        .map(super::ladder_mm::book_key)
        .collect();
    let bad = t.rows.iter().filter(|r| !r.ok).count();
    let _ = writeln!(
        s,
        "\n## Thesis label (§ 4): **{}** — {}\n\nSlice labels: {} (slices read: {} of 20). Distinct best-plateau hosts across the slices: {}. Median pairwise correlation of the slices' host `calmar` vectors: {} ({} pairs). Distinct books among the {} rows read: {}. Rows the tables cannot read (a pass or a cell missing): {}. Trials: 2 407 new, family 51 230 (PS-1443 § 1; the cost pass of PS-1446 (f) adds ≤ 36).\n",
        thesis_label(&list, &cs),
        lab_note(t, a),
        cnt.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "),
        rd.slices.len(),
        plat_hosts.len(),
        fx(med(&cors), 3),
        cors.iter().filter(|c| !c.is_nan()).count(),
        t.rows.len() - bad,
        books.len(),
        bad
    );
    s
}

/// The rows printed per slice: (tag, row index).
fn slice_rows(sl: &SliceRes) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = Vec::new();
    if let Some(p) = &sl.plat {
        v.push(("best plateau host".to_string(), p.row));
    }
    if let Some(b) = sl.best_any {
        match v.iter_mut().find(|(_, r)| *r == b) {
            Some(e) => e.0 = "best plateau host = best by calmar".to_string(),
            None => v.push(("best by calmar".to_string(), b)),
        }
    }
    v.push(("R1 (run L's best, host 111)".to_string(), sl.r1));
    if let Some(r2) = sl.r2 {
        v.push(("R2 (run J ladder, host 0)".to_string(), r2));
    }
    v
}

fn headline_md(t: &Table, rd: &Reading, a: &LadderMmArgs) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# TK-1125 run M-MACD: the best ladder against R1 and the run J ladder, per combo × stop level — {}\n", lab_note(t, a));
    let mut h1 = String::from("## H1 return, drawdown, return / drawdown, return at equal drawdown, `calmar` without 23 Oct, the drawdown axis (columns, not labels)\n\n| slice | row | ladder | return % | max DD % | return / max DD | return % at R2's DD | `calmar` without 23 Oct (day 22 = share of DD %) | DD lower % of draws vs R1 / vs R2 | label |\n|---|---|---|---|---|---|---|---|---|---|\n");
    let mut h2 = String::from("## H2 positive months / weeks, highs, liquidations, worst position loss in % of the deposit at 2 / 3 / 5 / 10× and max DD in % of that deposit, lots closed before the stop arms\n\n| slice | row | positive months / weeks % | new-high days / longest gap h / gaps over 15 d | iso liq 2× / 3× / 5× / wipe 2 500 $ | worst position loss % of deposit 2× / 3× / 5× / 10× | max DD % of deposit 2× / 3× / 5× / 10× | peak open $ | lots closed before the stop arms % |\n|---|---|---|---|---|---|---|---|---|\n");
    let mut h3 = String::from("## H3 by month (Oct / Nov / Dec; December is 18 days): marked return % of `D0` and the block's `calmar`\n\n| slice | row | return % Oct / Nov / Dec | `calmar` Oct / Nov / Dec |\n|---|---|---|---|\n");
    for sl in &rd.slices {
        let r2m = sl.r2.and_then(|i| rd.mxs.get(i).and_then(Option::as_ref));
        let r1m = rd.mxs.get(sl.r1).and_then(Option::as_ref);
        for (tag, i) in slice_rows(sl) {
            let (Some(r), Some(m)) = (t.rows.get(i), rd.mxs.get(i).and_then(Option::as_ref)) else {
                continue;
            };
            let hr = sl.hosts.iter().find(|h| h.row == i);
            let at_r2 = r2m.map_or(f64::NAN, |q| m.ret * q.dd_usd / m.dd_usd);
            let at_r1 = r1m.map_or(f64::NAN, |q| m.ret * q.dd_usd / m.dd_usd);
            let sl_name = format!("{} X {} %", sl.combo, sl.x);
            let _ = writeln!(
                h1,
                "| {sl_name} | {tag} | {} | {} | {} | {} | {} (vs R1's DD {}) | {} ({} %) | {} / {} | {} |",
                name_of(&r.def),
                fx(m.ret, 1),
                fx(m.dd_pct, 1),
                fx(m.calmar, 2),
                fx(at_r2, 1),
                fx(at_r1, 1),
                fx(m.ex23, 2),
                fx(m.ex23_share, 0),
                fx(hr.map_or(f64::NAN, |h| h.dd_lo_r1), 0),
                fx(hr.map_or(f64::NAN, |h| h.dd_lo_r2), 0),
                sl.label
            );
            let _ = writeln!(
                h2,
                "| {sl_name} | {tag} | {} / {} | {} / {} / {} | {} / {} / {} / {} | {} / {} / {} / {} | {} / {} / {} / {} | {} | {} |",
                fx(m.pos_m, 0),
                fx(m.pos_w, 0),
                fx(m.hi, 0),
                fx(m.gap_h, 0),
                fx(m.gap15, 0),
                fx(m.liq[0], 0),
                fx(m.liq[1], 0),
                fx(m.liq[2], 0),
                fx(m.wipe, 0),
                fx(m.dep_loss[0], 0),
                fx(m.dep_loss[1], 0),
                fx(m.dep_loss[2], 0),
                fx(m.dep_loss[3], 0),
                fx(m.dep_dd[0], 0),
                fx(m.dep_dd[1], 0),
                fx(m.dep_dd[2], 0),
                fx(m.dep_dd[3], 0),
                fx(m.peak, 0),
                fx(m.arm_share, 1)
            );
            let _ = writeln!(
                h3,
                "| {sl_name} | {tag} | {} / {} / {} | {} / {} / {} |",
                fx(m.month[0], 1),
                fx(m.month[1], 1),
                fx(m.month[2], 1),
                fx(m.calm_m[0], 2),
                fx(m.calm_m[1], 2),
                fx(m.calm_m[2], 2)
            );
        }
    }
    s.push_str(&h1);
    s.push('\n');
    s.push_str(&h2);
    s.push('\n');
    s.push_str(&h3);
    s
}

/// The median over `idx` hosts' `calmar` at one level of an axis, etc.: Q3 as the curves and the two surfaces.
fn curves_md(t: &Table, rd: &Reading, a: &LadderMmArgs) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# TK-1125 run M-MACD: the titration curves (Q3, printed, no rule) — {}\n",
        lab_note(t, a)
    );
    for sl in &rd.slices {
        let _ = writeln!(s, "## {} X {} % (label **{}**)\n", sl.combo, sl.x, sl.label);
        let cell: Vec<(usize, usize, usize, f64)> = sl
            .hosts
            .iter()
            .filter_map(|h| {
                let r = t.rows.get(h.row)?;
                let c = grid_of(&r.def)?;
                Some((c.0, c.1, c.2, h.cal))
            })
            .collect();
        let pooled = |f: &dyn Fn(&(usize, usize, usize, f64)) -> usize, k: usize| {
            med(&cell
                .iter()
                .filter(|c| f(c) == k)
                .map(|c| c.3)
                .collect::<Vec<f64>>())
        };
        let _ = writeln!(
            s,
            "median `calmar` by level, the other axes pooled: `ls` {} | `lr` {} | `ln` {}\n",
            LS.iter()
                .enumerate()
                .map(|(k, l)| format!("{l}: {}", fx(pooled(&|c| c.0, k), 2)))
                .collect::<Vec<_>>()
                .join(", "),
            LR.iter()
                .enumerate()
                .map(|(k, l)| format!("{l}: {}", fx(pooled(&|c| c.1, k), 2)))
                .collect::<Vec<_>>()
                .join(", "),
            LN.iter()
                .enumerate()
                .map(|(k, l)| format!("{l}: {}", fx(pooled(&|c| c.2, k), 2)))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let _ = writeln!(
            s,
            "`ls` × `lr` (median over `ln`):\n\n| `ls` \\ `lr` | {} |\n|---|{}",
            LR.iter()
                .map(|l| l.to_string())
                .collect::<Vec<_>>()
                .join(" | "),
            "---|".repeat(LR.len())
        );
        for (i, l) in LS.iter().enumerate() {
            let row: Vec<String> = (0..LR.len())
                .map(|j| {
                    fx(
                        med(&cell
                            .iter()
                            .filter(|c| c.0 == i && c.1 == j)
                            .map(|c| c.3)
                            .collect::<Vec<f64>>()),
                        2,
                    )
                })
                .collect();
            let _ = writeln!(s, "| {l} | {} |", row.join(" | "));
        }
        let _ = writeln!(
            s,
            "\n`ln` × `lr` (median over `ls`):\n\n| `ln` \\ `lr` | {} |\n|---|{}",
            LR.iter()
                .map(|l| l.to_string())
                .collect::<Vec<_>>()
                .join(" | "),
            "---|".repeat(LR.len())
        );
        for (i, l) in LN.iter().enumerate() {
            let row: Vec<String> = (0..LR.len())
                .map(|j| {
                    fx(
                        med(&cell
                            .iter()
                            .filter(|c| c.2 == i && c.1 == j)
                            .map(|c| c.3)
                            .collect::<Vec<f64>>()),
                        2,
                    )
                })
                .collect();
            let _ = writeln!(s, "| {l} | {} |", row.join(" | "));
        }
        s.push('\n');
    }
    s
}

/// F3 / PS-1445 (d): how many stop rows differ from the no-stop twin, per host, per combo and per X; the lots closed before the stop arms.
fn stop_md(t: &Table, rd: &Reading, a: &LadderMmArgs) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# TK-1125 run M-MACD: the stop's reach (PS-1444 F3, PS-1445 (d)) — {}\n",
        lab_note(t, a)
    );
    // per host: [OFF + stop, C1, C2, C3, C4] -> (rows read, rows that differ)
    let mut per: BTreeMap<u32, [(usize, usize); 5]> = BTreeMap::new();
    let mut per_cx: BTreeMap<(String, String), (usize, usize)> = BTreeMap::new();
    let (mut tot, mut dif) = (0usize, 0usize);
    for (i, r) in t.rows.iter().enumerate() {
        let d = &r.def;
        let slot = match (d.role.as_str(), d.setting.as_str()) {
            ("stop", _) => Some(0),
            ("combo", "default") => COMBOS.iter().position(|c| *c == d.combo).map(|k| k + 1),
            _ => None,
        };
        let (Some(k), Some(df)) = (slot, differs(t, i)) else {
            continue;
        };
        let e = per.entry(d.host).or_insert([(0, 0); 5]);
        if let Some(c) = e.get_mut(k) {
            c.0 += 1;
            c.1 += usize::from(df);
        }
        let c = per_cx
            .entry((
                if k == 0 {
                    "OFF".to_string()
                } else {
                    d.combo.clone()
                },
                d.x.clone(),
            ))
            .or_insert((0, 0));
        c.0 += 1;
        c.1 += usize::from(df);
        tot += 1;
        dif += usize::from(df);
    }
    let _ = writeln!(s, "Stop rows read (default setting; OFF + stop and combo + stop): **{tot}**; whose book differs from the no-stop twin: **{dif}**; rows equal to the twin (the stop never fired): {}.\n", tot - dif);
    let _ = writeln!(
        s,
        "| exit | {} |\n|---|{}",
        XS.iter()
            .map(|x| format!("X {x} %"))
            .collect::<Vec<_>>()
            .join(" | "),
        "---|".repeat(XS.len())
    );
    for e in std::iter::once("OFF").chain(COMBOS) {
        let row: Vec<String> = XS
            .iter()
            .map(|x| {
                let c = per_cx
                    .get(&(e.to_string(), (*x).to_string()))
                    .copied()
                    .unwrap_or((0, 0));
                format!("{} of {}", c.1, c.0)
            })
            .collect();
        let _ = writeln!(s, "| {e} | {} |", row.join(" | "));
    }
    let never: Vec<u32> = per
        .iter()
        .filter(|(_, e)| e.iter().skip(1).all(|c| c.0 > 0 && c.1 == 0))
        .map(|(h, _)| *h)
        .collect();
    let none_differs = per
        .iter()
        .filter(|(_, e)| e.iter().all(|c| c.1 == 0))
        .count();
    let _ = writeln!(s, "\nHosts for which no stop row of any exit differs from its twin: **{none_differs}** of {}. Hosts flagged «stop never binds» (5 of 5 equal in every combo, F3): {}.\n", per.len(), if never.is_empty() { "none".to_string() } else { never.iter().map(u32::to_string).collect::<Vec<_>>().join(", ") });
    // the lots closed before the stop arms, by exit
    let _ = writeln!(s, "Lots closed before the stop arms, % of the row's lots (median over the combo + stop rows; G {} s, the position's window):\n\n| exit | {} |\n|---|{}", super::ladder_mm::G_S, XS.iter().map(|x| format!("X {x} %")).collect::<Vec<_>>().join(" | "), "---|".repeat(XS.len()));
    for e in COMBOS {
        let row: Vec<String> = XS
            .iter()
            .map(|x| {
                let v: Vec<f64> = t
                    .rows
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| {
                        r.def.role == "combo"
                            && r.def.setting == "default"
                            && r.def.combo == e
                            && r.def.x == *x
                    })
                    .filter_map(|(i, _)| {
                        rd.mxs.get(i).and_then(Option::as_ref).map(|m| m.arm_share)
                    })
                    .collect();
                fx(med(&v), 2)
            })
            .collect();
        let _ = writeln!(s, "| {e} | {} |", row.join(" | "));
    }
    let _ = writeln!(s, "\nPer host (default setting): rows that differ of 5, OFF + stop / C1 / C2 / C3 / C4:\n\n| host | ladder | OFF + stop | C1 | C2 | C3 | C4 | flag |\n|---|---|---|---|---|---|---|---|");
    for (h, e) in &per {
        let d = t
            .rows
            .iter()
            .find(|r| r.def.host == *h)
            .map(|r| name_of(&r.def))
            .unwrap_or_default();
        let flag = if never.contains(h) {
            "stop never binds"
        } else {
            ""
        };
        let _ = writeln!(
            s,
            "| {h} | {d} | {} | {} | {} | {} | {} | {flag} |",
            e.first().map_or(0, |c| c.1),
            e.get(1).map_or(0, |c| c.1),
            e.get(2).map_or(0, |c| c.1),
            e.get(3).map_or(0, |c| c.1),
            e.get(4).map_or(0, |c| c.1)
        );
    }
    s
}

/// PS-1446 (f): the rows of the cost pass — per combo the top cell (the best plateau host of the five slices by `calmar`; none: the best grid host over the slices), with R1 and R2 at the same X.
fn cost_pick(t: &Table, rd: &Reading) -> String {
    let mut s = String::from("combo\tX\ttag\thost\tchunk\tid\n");
    for c in COMBOS {
        let sls: Vec<&SliceRes> = rd.slices.iter().filter(|x| x.combo == c).collect();
        let cal = |i: usize| {
            rd.mxs
                .get(i)
                .and_then(Option::as_ref)
                .map_or(f64::NEG_INFINITY, |m| m.calmar)
        };
        let top = sls
            .iter()
            .filter_map(|x| x.plat.as_ref().map(|p| (*x, p.row)))
            .max_by(|p, q| cal(p.1).total_cmp(&cal(q.1)))
            .or_else(|| {
                sls.iter()
                    .filter_map(|x| {
                        x.hosts
                            .iter()
                            .filter(|h| {
                                t.rows.get(h.row).is_some_and(|r| grid_of(&r.def).is_some())
                            })
                            .max_by(|p, q| p.cal.total_cmp(&q.cal))
                            .map(|h| (*x, h.row))
                    })
                    .max_by(|p, q| cal(p.1).total_cmp(&cal(q.1)))
            });
        let Some((sl, row)) = top else { continue };
        let mut picks = vec![("top", row), ("R1", sl.r1)];
        if let Some(r2) = sl.r2 {
            picks.push(("R2", r2));
        }
        for (tag, i) in picks {
            if let Some(r) = t.rows.get(i) {
                let _ = writeln!(
                    s,
                    "{c}\t{}\t{tag}\t{}\t{}\t{}",
                    sl.x, r.def.host, r.def.chunk, r.def.id
                );
            }
        }
    }
    s
}

/// `retune ladder-mm-tables`.
pub fn cmd_tables(a: &LadderMmArgs) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let t = load(a)?;
    let rd = read_all(&t, a);
    let w = |name: &str, body: String| {
        std::fs::write(a.out.join(name), body).with_context(|| name.to_string())
    };
    w("mm-cells.tsv", cells_tsv(&t, &rd))?;
    w("mm-slices.md", slices_md(&t, &rd, a))?;
    w("mm-headline.md", headline_md(&t, &rd, a))?;
    w("mm-curves.md", curves_md(&t, &rd, a))?;
    w("mm-stop.md", stop_md(&t, &rd, a))?;
    w("mm-cost-pick.tsv", cost_pick(&t, &rd))?;
    println!(
        "ladder-mm-tables: {} rows ({} read), {} slices, labels: {}",
        t.rows.len(),
        t.rows.iter().filter(|r| r.ok).count(),
        rd.slices.len(),
        rd.slices
            .iter()
            .map(|s| s.label)
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------------
// the equality of § 2

/// A `book.tsv` (the comment line skipped): the header and the rows by (cell, part, block).
fn read_book(p: &Path) -> Result<(Vec<String>, HashMap<(String, String, String), Vec<String>>)> {
    let f = std::fs::File::open(p).with_context(|| format!("open {}", p.display()))?;
    let mut head: Vec<String> = Vec::new();
    let mut rows = HashMap::new();
    for line in BufReader::new(f).lines() {
        let line = line?;
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let f: Vec<String> = line.split('\t').map(str::to_string).collect();
        if head.is_empty() {
            head = f;
            continue;
        }
        let g = |i: usize| f.get(i).cloned().unwrap_or_default();
        rows.insert((g(0), g(1), g(2)), f);
    }
    Ok((head, rows))
}

/// The registered columns of the book compared in § 2 (counters, positions, float sums).
const BOOK_COLS: [&str; 27] = [
    "days",
    "n_pos",
    "n_fills",
    "coins",
    "net",
    "net_pct30",
    "dd",
    "dd_pct",
    "n_win",
    "usd_win",
    "n_loss",
    "usd_loss",
    "avg_win",
    "avg_loss",
    "best",
    "worst",
    "peak_open",
    "mean_open",
    "p99_open",
    "inmkt",
    "net_per_k",
    "net_bps_fill",
    "max_lots",
    "n_end",
    "end_net",
    "n_netted",
    "netted_net",
];

fn same(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (x, y) = (parse_f(a), parse_f(b));
    !x.is_nan() && !y.is_nan() && (x - y).abs() <= 1e-12 * 1.0f64.max(x.abs()).max(y.abs())
}

/// cell id -> base string of a `cells.tsv`.
fn read_bases(p: &Path) -> Result<HashMap<String, String>> {
    let (h, rows) = read_tsv(p)?;
    let (ic, ib) = (
        h.iter()
            .position(|c| c == "cell")
            .ok_or_else(|| anyhow!("no cell column"))?,
        h.iter()
            .position(|c| c == "base")
            .ok_or_else(|| anyhow!("no base column"))?,
    );
    Ok(rows
        .iter()
        .filter_map(|r| Some((r.get(ic)?.clone(), r.get(ib)?.clone())))
        .collect())
}

pub struct EqualArgs {
    pub dir: std::path::PathBuf,
    pub cells: std::path::PathBuf,
    pub phases: Vec<i64>,
    /// run M's edge directory (`book.tsv`, `cells.tsv`)
    pub ref_m: std::path::PathBuf,
    /// the combos grid's directory holding `H-J-p<phase>`
    pub ref_hj: std::path::PathBuf,
    pub out: std::path::PathBuf,
}

/// § 2 (1): the OFF row of every host against its run M row; (2): host 0's other rows against the combos grid's H-J rows. The books by base string, block by block.
pub fn cmd_equal(a: &EqualArgs) -> Result<String> {
    let defs = super::ladder_mm::read_defs(&a.cells)?;
    let (mh, mbook) = read_book(&a.ref_m.join("book.tsv"))?;
    let mbase = read_bases(&a.ref_m.join("cells.tsv"))?;
    let by_base_m: HashMap<&String, &String> = mbase.iter().map(|(k, v)| (v, k)).collect();
    let mut s = String::from("# TK-1125 run M-MACD: equality before reading (PS-1443 § 2)\n\n");
    let mut miss: Vec<String> = Vec::new();
    for ph in &a.phases {
        let (mut n1, mut e1, mut ref1_missing) = (0usize, 0usize, 0usize);
        let (mut n2, mut e2, mut n2r, mut e2r, mut ref2_missing) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        let hj = a.ref_hj.join(format!("H-J-p{ph}"));
        let hj_base: HashMap<String, String> = if hj.join("cells.tsv").exists() {
            read_bases(&hj.join("cells.tsv"))?
                .into_iter()
                .map(|(k, v)| (v, k))
                .collect()
        } else {
            HashMap::new()
        };
        let (hjh, hjbook) = if hj.join("out/book.tsv").exists() {
            read_book(&hj.join("out/book.tsv"))?
        } else {
            (Vec::new(), HashMap::new())
        };
        let hj_risk: HashMap<String, Vec<String>> = if hj.join("out/risk.tsv").exists() {
            read_tsv(&hj.join("out/risk.tsv"))?
                .1
                .into_iter()
                .filter_map(|r| Some((r.first()?.clone(), r)))
                .collect()
        } else {
            HashMap::new()
        };
        let hj_risk_head = if hj.join("out/risk.tsv").exists() {
            read_tsv(&hj.join("out/risk.tsv"))?.0
        } else {
            Vec::new()
        };
        for c in 0..=defs.iter().map(|d| d.chunk).max().unwrap_or(0) {
            let pass = a.dir.join(format!("M{c}-p{ph}"));
            let pb = read_bases(&pass.join("cells.tsv"))?;
            let (ph_head, pbook) = read_book(&pass.join("out/book.tsv"))?;
            let (prh, prr) = read_tsv(&pass.join("out/risk.tsv"))?;
            let prisk: HashMap<String, Vec<String>> = prr
                .into_iter()
                .filter_map(|r| Some((r.first()?.clone(), r)))
                .collect();
            for d in defs.iter().filter(|d| d.chunk == c) {
                let id = d.id.to_string();
                let Some(base) = pb.get(&id) else { continue };
                let blocks = ["2026-10", "2026-11", "2026-12"];
                // (1) the OFF rows against run M
                if d.role == "off" {
                    match by_base_m.get(base) {
                        None => ref1_missing += 1,
                        Some(mid) => {
                            for b in blocks {
                                let cols: Vec<(usize, usize)> = BOOK_COLS
                                    .iter()
                                    .filter_map(|n| {
                                        Some((
                                            ph_head.iter().position(|c| c == n)?,
                                            mh.iter().position(|c| c == n)?,
                                        ))
                                    })
                                    .collect();
                                let x = pbook.get(&(id.clone(), ph.to_string(), b.to_string()));
                                let y = mbook.get(&((*mid).clone(), ph.to_string(), b.to_string()));
                                if let (Some(x), Some(y)) = (x, y) {
                                    n1 += 1;
                                    let bad: Vec<&str> = cols
                                        .iter()
                                        .filter(|(i, j)| {
                                            !same(
                                                x.get(*i).map_or("", String::as_str),
                                                y.get(*j).map_or("", String::as_str),
                                            )
                                        })
                                        .filter_map(|(i, _)| ph_head.get(*i).map(String::as_str))
                                        .collect();
                                    if bad.is_empty() {
                                        e1 += 1;
                                    } else if miss.len() < 12 {
                                        miss.push(format!(
                                            "(1) p{ph} host {} {b}: {}",
                                            d.host,
                                            bad.join(",")
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                // (2) host 0's other rows against the combos grid's H-J rows
                if d.host == 0 && d.role != "off" {
                    match hj_base.get(base) {
                        None => ref2_missing += 1,
                        Some(hid) => {
                            for b in blocks {
                                let cols: Vec<(usize, usize)> = BOOK_COLS
                                    .iter()
                                    .filter_map(|n| {
                                        Some((
                                            ph_head.iter().position(|c| c == n)?,
                                            hjh.iter().position(|c| c == n)?,
                                        ))
                                    })
                                    .collect();
                                let x = pbook.get(&(id.clone(), ph.to_string(), b.to_string()));
                                let y = hjbook.get(&(hid.clone(), ph.to_string(), b.to_string()));
                                if let (Some(x), Some(y)) = (x, y) {
                                    n2 += 1;
                                    let ok = cols.iter().all(|(i, j)| {
                                        same(
                                            x.get(*i).map_or("", String::as_str),
                                            y.get(*j).map_or("", String::as_str),
                                        )
                                    });
                                    e2 += usize::from(ok);
                                    if !ok && miss.len() < 12 {
                                        miss.push(format!("(2) p{ph} row {id} {b}: book differs"));
                                    }
                                }
                            }
                            if let (Some(x), Some(y)) = (prisk.get(&id), hj_risk.get(hid)) {
                                n2r += 1;
                                let ok = prh.iter().enumerate().skip(1).all(|(i, name)| {
                                    hj_risk_head
                                        .iter()
                                        .position(|c| c == name)
                                        .is_some_and(|j| {
                                            same(
                                                x.get(i).map_or("", String::as_str),
                                                y.get(j).map_or("", String::as_str),
                                            )
                                        })
                                });
                                e2r += usize::from(ok);
                                if !ok && miss.len() < 12 {
                                    miss.push(format!("(2) p{ph} row {id}: risk row differs"));
                                }
                            }
                        }
                    }
                }
            }
        }
        let _ = writeln!(
            s,
            "- phase {ph}: **(1)** OFF rows: {e1} of {n1} (row, block) books equal run M's (no reference row: {ref1_missing}); **(2)** host 0's other rows: books {e2} of {n2}, risk rows {e2r} of {n2r} equal the combos grid's H-J rows (no reference row: {ref2_missing})."
        );
    }
    if !miss.is_empty() {
        let _ = writeln!(s, "\nFirst differences:\n");
        for m in &miss {
            let _ = writeln!(s, "- {m}");
        }
    }
    let _ = writeln!(s, "\nCompared columns: {}; tolerance 1e-12 (relative); S is a function of these book columns and is not recomputed here.", BOOK_COLS.join(", "));
    std::fs::create_dir_all(&a.out)?;
    std::fs::write(a.out.join("mm-equal.md"), &s)?;
    Ok(s)
}

#[cfg(test)]
#[path = "ladder_mm_tests.rs"]
mod tests;
