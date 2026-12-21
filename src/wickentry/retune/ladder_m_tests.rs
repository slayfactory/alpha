//! Tests of the run M tables (`ladder_m.rs`): the cap order none - 12 - 8, the one-step neighbours and «M2 on N of 8», the gain against max(own bands, 4.73), the plateau reading (gain > Y), the paired `ln` differences WITH / WITHOUT (e),
//! the deep fills, and one run of `ladder-tables --run m` over a generated world of 244 rows (the month concentration label, the cap twins, the dump ids).

use super::*;
use crate::wickentry::retune::ladder::{cmd_ladder_tables, LadderArgs};
use std::path::PathBuf;

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ladder-m-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(name), text).unwrap();
}

fn read_tsv(dir: &Path, name: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(dir.join(name))
        .unwrap()
        .lines()
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

const LS: [f64; 5] = [0.45, 0.525, 0.6, 0.7, 0.8];
const LR: [f64; 4] = [1.1, 1.15, 1.2, 1.25];

/// S of a grid cell by the positions of its levels: deeper and higher `ls` are better, a denser ladder and a tighter cap are slightly worse.
fn s_by(ls: usize, lr: usize, ln: usize, cap: usize) -> f64 {
    let f = |i: usize| f64::from(u32::try_from(i).unwrap());
    20.0 + 3.0 * f(ln) + f(ls) - 0.5 * f(lr) - 0.2 * f(cap)
}

fn mkc(id: u32, ax: [usize; 4], flags: &str) -> Cell {
    let s = s_by(ax[0], ax[1], ax[2], ax[3]);
    Cell {
        id,
        ax: [
            LS[ax[0]],
            1.0,
            LN_LEVELS[ax[2]],
            LR[ax[1]],
            CAP_ORDER[ax[3]],
            0.0,
        ],
        base: String::new(),
        rows: Vec::new(),
        fp: format!("f{id}"),
        peak: 5000.0,
        pos_med: 0.0,
        depth: 0.0,
        visits: 0.0,
        s,
        band: 1.0,
        flags: flags.to_string(),
        net_usd: 0.0,
        pos30_min: 0.0,
        min_block: String::new(),
        s_re: s,
    }
}

/// The full product of the grid: ids 1 - 240 in the order of the loops.
fn world(fail_e: &[(usize, usize, usize, usize)]) -> Vec<Cell> {
    let mut out = Vec::new();
    let mut id = 1;
    for ls in 0..5 {
        for lr in 0..4 {
            for ln in 0..4 {
                for cap in 0..3 {
                    let f = if fail_e.contains(&(ls, lr, ln, cap)) {
                        "1111011"
                    } else {
                        "1111111"
                    };
                    out.push(mkc(id, [ls, lr, ln, cap], f));
                    id += 1;
                }
            }
        }
    }
    out
}

fn refs_of(own: f64, band: f64) -> Refs {
    Refs {
        s: own / 2.0,
        band,
        peak: 5000.0,
        own,
        ls: f64::NAN,
        lr: f64::NAN,
    }
}

fn id_of(ls: usize, lr: usize, ln: usize, cap: usize) -> u32 {
    u32::try_from(1 + ((ls * 4 + lr) * 4 + ln) * 3 + cap).unwrap()
}

#[test]
fn the_cap_levels_are_ordered_none_12_8() {
    let w = world(&[]);
    let g: Vec<&Cell> = w.iter().collect();
    assert_eq!(lv(&g, 4), vec![0.0, 12.0, 8.0]);
    assert_eq!(lv(&g, 3), LR.to_vec());
    assert_eq!(lv(&g, 2), LN_LEVELS.to_vec());
}

#[test]
fn neighbours_are_one_level_on_one_axis_and_an_edge_has_fewer() {
    let w = world(&[]);
    let g: Vec<&Cell> = w.iter().collect();
    // a corner (ls 0.8, lr 1.1, ln 15, cap none): one step down on ls, up on lr, down on ln, up on cap = 4 of 8
    let corner = &w[usize::try_from(id_of(4, 0, 3, 0) - 1).unwrap()];
    let ns = neighbours(&g, corner);
    assert_eq!(ns.len(), 4);
    assert!(ns
        .iter()
        .any(|n| n.0 == "cap" && n.1 == "+" && same(axv(n.2, 4), 12.0)));
    // an inner cell with cap 12: both neighbours on the cap axis are none and 8; lr 1.2 has 2 neighbours, ls and ln 2 each = 8
    let inner = &w[usize::try_from(id_of(2, 2, 1, 1) - 1).unwrap()];
    let ns = neighbours(&g, inner);
    assert_eq!(ns.len(), 8);
    let caps: Vec<f64> = ns
        .iter()
        .filter(|n| n.0 == "cap")
        .map(|n| axv(n.2, 4))
        .collect();
    assert!(caps.contains(&0.0) && caps.contains(&8.0));
    // the highest lr (1.25) loses its upper neighbour
    let top_lr = &w[usize::try_from(id_of(2, 3, 1, 1) - 1).unwrap()];
    assert_eq!(neighbours(&g, top_lr).len(), 7);
}

#[test]
fn the_gain_must_pass_the_larger_own_band_and_the_floor() {
    let mut m = mkc(1, [4, 0, 3, 1], "1111111");
    m.s = 35.0; // S_own 70
    m.band = 0.5; // own band 1.0
                  // run L's own band 5.0 binds (R band 2.5 x 10000 / 5000)
    let r = refs_of(65.0, 2.5);
    let g = gain_of(&m, &r);
    assert!((g.gain - 5.0).abs() < 1e-9 && (g.bar - 5.0).abs() < 1e-9 && !g.holds);
    // a small band: the floor 4.73 binds
    let r = refs_of(65.0, 0.1);
    let g = gain_of(&m, &r);
    assert!((g.bar - BAR_FLOOR).abs() < 1e-9 && g.holds);
    let r = refs_of(66.0, 0.1);
    assert!(!gain_of(&m, &r).holds);
}

#[test]
fn y_is_the_spread_over_the_cell_and_its_neighbours_eligible_or_not() {
    // the corner fails (e): it still counts as a neighbour of the cell next to it
    let w = world(&[(4, 0, 3, 0)]);
    let g: Vec<&Cell> = w.iter().collect();
    let cs = cands(&g, Var::With);
    let m = best(&cs).unwrap();
    assert_eq!(m.id, id_of(4, 0, 3, 1));
    let (y, n) = y_of(&g, m);
    assert_eq!(n, 5);
    // own = 2 S: the cell 65.6, the corner 66.0, ln 13 at the same cap 59.6
    assert!((y - 6.4).abs() < 1e-9, "{y}");
    let cs = cands(&g, Var::Without);
    assert_eq!(best(&cs).unwrap().id, id_of(4, 0, 3, 0));
    let r = m2_row(Var::With, "245", m, &g, &refs_of(60.0, 1.0));
    assert_eq!(r[3], "5 of 8");
    assert_eq!(r[6], "no"); // the gain 5.6 is below Y 6.4: a plateau, not a lone peak
    assert_eq!(r[8], "yes"); // M1 alone holds (5.6 > 4.73)
    assert_eq!(r[9], "no");
    assert_eq!(r[10], "M2 on 5 of 8 neighbours, not bracketed");
}

#[test]
fn the_paired_ln_differences_count_only_triples_whose_three_cells_pass() {
    let w = world(&[(2, 1, 2, 1)]); // one ln 13 cell fails (e)
    let g: Vec<&Cell> = w.iter().collect();
    let tr = triples(&g);
    assert_eq!(tr.len(), 60);
    let with = m3_summary(&tr, Var::With);
    let without = m3_summary(&tr, Var::Without);
    assert_eq!(with[2], "59");
    assert_eq!(without[2], "60");
    // 2 S per ln step of 3 S: ln 13 - ln 11 = 6, ln 15 - ln 11 = 12; every triple is positive
    assert_eq!((with[3].as_str(), with[4].as_str()), ("6.00", "59"));
    assert_eq!((without[5].as_str(), without[6].as_str()), ("12.00", "60"));
}

#[test]
fn deep_fills_count_the_rung_index_11_and_up_per_cell_and_phase() {
    let d = tmp("deep");
    let mut f = String::from("cell\tphase\tjob\trung\n");
    for (cell, ph, rung) in [
        (7, "0", 3),
        (7, "0", 11),
        (7, "250", 12),
        (7, "250", 10),
        (8, "0", 4),
    ] {
        f.push_str(&format!("{cell}\t{ph}\tj\t{rung}\n"));
    }
    write(&d, "fills.tsv", &f);
    let m = deep_fills(&d.join("fills.tsv")).unwrap();
    assert_eq!(m[&7]["0"], 1);
    assert_eq!(m[&7]["250"], 1);
    assert_eq!(m[&8]["0"], 0); // seen, no deep lot
    assert!(m.get(&9).is_none());
}

const BOOK_HEAD: &str = "cell\tpart\tblock\tdays\tn_pos\tnet\tnet_pct30\tdd\tpeak_open\tfp_all\td_rs_unit\td_rs_floor\td_rs_depth\td_rs_thru\td_rs_touch\td_rs_far\td_rs_none\td_att\td_rej_cap\n";
const BLOCKS: [&str; 3] = ["2026-10", "2026-11", "2026-12"];

/// The generated world on disk: 244 rows (0 = the centre, 1 - 240 the grid, 241 - 243 references), 2 phases x 3 months, peak 5000 everywhere (S_own = 2 S).
/// The corner (ls 0.8, lr 1.1, ln 15, cap none) fails (e); the star (the best passing cell) has the monthly percents `star_pct`, every other row 10 / 12 / 10.
fn disk(tag: &str, star_pct: [f64; 3]) -> (PathBuf, LadderArgs) {
    let d = tmp(tag);
    let edge = d.join("edge");
    let corner = id_of(4, 0, 3, 0);
    let star = id_of(4, 0, 3, 1);
    let mut cells = String::from("cell\tgroup\tbase\tcanon\tV_E14\n");
    let mut book = String::from(
        "# d0=10000 blocks=2026-10,2026-11,2026-12 phases=0,250 stage=edge schema=3\n",
    );
    book.push_str(BOOK_HEAD);
    let mut sc = String::from("cell\tstage\tbase\tS\tS_mean\tmin_block\tband_lo\tband_hi\tnet_usd\ta\tb\tc\td\te\th\tp\tpos30_min\n");
    let mut rows: Vec<(u32, [f64; 4], f64, f64, String, bool)> = Vec::new();
    // 0: the centre, 241 - 243: references outside the grid's levels
    rows.push((0, [0.25, 2.0, 10.0, 0.0], 0.0, 18.0, "fc".to_string(), true));
    for w in world(&[]) {
        let (cap, ln) = (axv(&w, 4), axv(&w, 2));
        // a cap of 12 does not bind below `ln` 13: the same book as its cap-none twin
        let cap_eff = if same(cap, 12.0) && ln < 12.5 {
            0.0
        } else {
            cap
        };
        let fp = format!("{}|{}|{}|{}", axv(&w, 0), axv(&w, 3), ln, cap_eff);
        rows.push((
            w.id,
            [axv(&w, 0), 1.0, ln, cap],
            axv(&w, 3),
            w.s,
            fp,
            w.id != corner,
        ));
    }
    rows.push((
        241,
        [0.4, 2.0, 10.0, 0.0],
        1.2,
        25.0,
        "f241".to_string(),
        true,
    ));
    rows.push((
        242,
        [0.675, 1.0, 8.0, 0.0],
        1.3,
        26.0,
        "f242".to_string(),
        true,
    ));
    rows.push((
        243,
        [0.525, 1.0, 10.0, 0.0],
        0.0,
        22.0,
        "f243".to_string(),
        true,
    ));
    for (id, [ls, lk, ln, cap], lr, s, fp, pass_e) in rows {
        let lrp = if lr > 0.0 {
            format!(";lr={lr}")
        } else {
            String::new()
        };
        let base =
            format!("r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;dmax=0;ls={ls};lk={lk};ln={ln}{lrp}");
        cells.push_str(&format!("{id}\tedge:m:0\t{base}\t{base}\t{cap}\n"));
        let pcts = if id == star {
            star_pct
        } else {
            [10.0, 12.0, 10.0]
        };
        let rej = if same(cap, 8.0) || (same(cap, 12.0) && ln > 12.5) {
            5
        } else {
            0
        };
        for ph in ["0", "250"] {
            for (b, blk) in BLOCKS.iter().enumerate() {
                let p = pcts.get(b).copied().unwrap_or(0.0);
                book.push_str(&format!("{id}\t{ph}\t{blk}\t30\t100\t{}\t{p}\t5\t5000\t{fp}\t0\t0\t0\t0\t0\t0\t0\t0\t{rej}\n", p * 100.0));
            }
        }
        let e = if pass_e { "1" } else { "0" };
        sc.push_str(&format!(
            "edge:{id}\tedge\tb\t{s}\t{s}\tNovember 2026\t0\t1\t1000\t1\t1\t1\t1\t{e}\t1\t1\t500\n"
        ));
    }
    write(&edge, "cells.tsv", &cells);
    write(&edge, "book.tsv", &book);
    // the star's top-3 coins over the tune months: 3000 + 1500 + 900 of the net per phase
    write(&edge, "coin3.tsv", &format!("cell\tphase\tspan\tcoins\tc1_sym\tc1_net\tc2_sym\tc2_net\tc3_sym\tc3_net\n{star}\t0\ttune\t50\tA\t3000\tB\t1500\tC\t900\n{star}\t250\ttune\t50\tA\t3000\tB\t1500\tC\t900\n"));
    write(&d, "cells-scored.tsv", &sc);
    write(&d.join("jedge"), "book.tsv", BOOK_HEAD);
    write(
        &d,
        "cells-l-scored.tsv",
        "cell\tS\tband\tpeak_open_usd\tS_own\n373\t25\t1.0\t5000\t50\n245\t30\t1.0\t5000\t60\n",
    );
    let a = LadderArgs {
        edge,
        scored: d.join("cells-scored.tsv"),
        ref_scored: d.join("cells-l-scored.tsv"),
        ref_edge: d.join("jedge"),
        eq: String::new(),
        fills: None,
        dump_first: 1,
        speed_in: None,
        out: d.join("out"),
        run: "m".to_string(),
        ref_best: "373".to_string(),
        ref_best2: "245".to_string(),
        ref_edge2: None,
        eq2: String::new(),
        ref_edge3: None,
        eq3: String::new(),
        dump_top: 5,
    };
    (d, a)
}

fn cell_of(t: &[Vec<String>], key: &str) -> String {
    t.iter()
        .find(|r| r.first().map(String::as_str) == Some(key))
        .map(|r| r.join("|"))
        .unwrap_or_default()
}

#[test]
fn run_m_tables_end_to_end_chosen_on_november() {
    let (_d, a) = disk("nov", [4.0, 50.0, 4.0]);
    cmd_ladder_tables(&a).unwrap();
    let star = id_of(4, 0, 3, 1).to_string();
    // M1: WITH (e) the star beats the corner that fails (e); WITHOUT (e) the corner is M*
    let m1 = read_tsv(&a.out, "m1.tsv");
    assert_eq!(m1.len(), 5);
    assert_eq!(
        (m1[1][0].as_str(), m1[1][1].as_str(), m1[1][10].as_str()),
        ("with_e", star.as_str(), "373")
    );
    assert_eq!(m1[1][13], "15.60"); // 65.60 - 50
    assert_eq!(m1[2][13], "5.60"); // 65.60 - 60 (R 245)
    assert_eq!(m1[3][1], id_of(4, 0, 3, 0).to_string());
    // M2: the gain over 245 (5.6) is below Y (6.4): a plateau, not beyond best-of-N; over 373 it is beyond
    let m2 = read_tsv(&a.out, "m2.tsv");
    assert_eq!((m2[1][9].as_str(), m2[2][9].as_str()), ("yes", "no"));
    assert_eq!(m2[2][10], "M2 on 5 of 8 neighbours, not bracketed");
    // M3: the corner is the one `ln` 15 cell (e) removes in its triple; WITH (e) 59 triples, WITHOUT 60
    let tri = read_tsv(&a.out, "m3-triples.tsv");
    let removed: Vec<&Vec<String>> = tri.iter().skip(1).filter(|r| !r[10].is_empty()).collect();
    assert_eq!(removed.len(), 1);
    assert_eq!(
        (
            removed[0][0].as_str(),
            removed[0][1].as_str(),
            removed[0][2].as_str(),
            removed[0][10].as_str()
        ),
        ("0.8", "1.1", "0", "15")
    );
    let m3 = read_tsv(&a.out, "m3.tsv");
    assert_eq!((m3[1][2].as_str(), m3[2][2].as_str()), ("59", "60"));
    // F6: no fills yet: n/a, said so
    assert!(cell_of(
        &read_tsv(&a.out, "m-summary.tsv"),
        "ln 13 / 15 cells with 0 deep fills (rung index >= 11)"
    )
    .contains("not computed"));
    // M4: the cap twins and the cells where the cap binds
    let cap = read_tsv(&a.out, "m4-cap.tsv");
    let row = |c: &str, ln: &str| {
        cap.iter()
            .find(|r| r[0] == c && r[1] == ln)
            .unwrap()
            .clone()
    };
    assert_eq!(row("12", "9")[4], "20"); // cap 12 below ln 13: all 20 collapse onto the cap-none twin
    assert_eq!(row("12", "13")[3], "20"); // and binds from ln 13
    assert_eq!(row("12", "13")[4], "0");
    assert_eq!(row("8", "9")[3], "20");
    let m4 = read_tsv(&a.out, "m4.tsv");
    assert_eq!(m4.len(), 6);
    assert_eq!(m4[1][1], star);
    assert_eq!(m4[1][10], "93.1"); // (3000 + 1500 + 900) / 5800
    assert_eq!(m4[1][3], "3.038"); // d1 0.8 x 1.1^14: the deepest rung in units
                                   // M6: the star is the November pick: top 5 in November, last in October and December
    let c6 = read_tsv(&a.out, "m6-counts.tsv");
    assert_eq!(
        cell_of(&c6, "M* chosen on November"),
        "M* chosen on November|yes"
    );
    assert_eq!(cell_of(&c6, "candidates"), "candidates|239");
    let rd = read_tsv(&a.out, "m-reading.tsv");
    assert!(
        cell_of(&rd, "thesis label").contains("not supported: M6 does not say chosen on November"),
        "{rd:?}"
    );
    // the dump pass: every `ln` 13 / 15 cell (120), the star, the corner, the top 5, 373 and 245 (row 111 and 242)
    let ids: Vec<u32> = std::fs::read_to_string(a.out.join("dump-ids.txt"))
        .unwrap()
        .lines()
        .map(|l| l.parse().unwrap())
        .collect();
    assert!(
        ids.len() >= 120
            && ids.contains(&id_of(4, 0, 3, 1))
            && ids.contains(&id_of(4, 0, 3, 0))
            && ids.contains(&ROW_373)
            && ids.contains(&ROW_245)
    );
    assert!(ids.iter().filter(|&&i| (1..=240).contains(&i)).count() >= 120);
}

#[test]
fn run_m_tables_end_to_end_supported_with_deep_fills_and_margin() {
    let (d, mut a) = disk("ok", [12.0, 14.0, 12.0]);
    let dump = d.join("dump");
    // fills: every ln 13 / 15 cell has a deep lot in phase 0, except three cells
    let mut f = String::from("cell\tphase\tjob\tep\tcoin\tpos\tlot\tsd\trung\tie\twin_d_ms\tt_in_ms\tp_in\tlevel\tcentre\tt_out_ms\tp_out\thow\tnet_bps\tnet_usd\tmfe_bps\tmae_bps\n");
    let mut zero = Vec::new();
    for ls in 0..5 {
        for ln in [2, 3] {
            let id = id_of(ls, 1, ln, 0);
            let deep = if ls == 0 {
                zero.push(id);
                3
            } else {
                12
            };
            for ph in ["0", "250"] {
                f.push_str(&format!("{id}\t{ph}\tj\t1\tAAA\t1\t1\t-1\t{deep}\t0\t0\t0\t1\t1\t1\t0\t1\t0\t10\t1\t1\t1\n"));
            }
        }
    }
    write(&dump, "fills.tsv", &f);
    let star = id_of(4, 0, 3, 1);
    write(&dump, "marks.tsv", &format!("cell\tphase\tblock\tdd_real_usd\tdd_mtm_close_usd\tdd_mtm_worst_usd\n{star}\t0\t2026-10\t1000\t2000\t2500\n{star}\t250\t2026-10\t1500\t3000\t3500\n"));
    write(&dump, "margin.tsv", &format!("cell\tphase\tblock\tA1_breach_s\tA2.5_breach_s\tratio_min\tB2_n\tB3_n\tB5_n\tB10_n\n{star}\t0\t2026-10\t0\t0\t1.8\t1\t2\t3\t4\n{star}\t250\t2026-10\t5\t0\t1.2\t1\t2\t3\t6\n"));
    a.fills = Some(dump.join("fills.tsv"));
    cmd_ladder_tables(&a).unwrap();
    let sm = read_tsv(&a.out, "m-summary.tsv");
    assert_eq!(
        cell_of(&sm, "ln 13 / 15 cells with fills in the dump pass"),
        "ln 13 / 15 cells with fills in the dump pass|10"
    );
    assert_eq!(
        cell_of(&sm, "ln 13 / 15 cells with 0 deep fills (rung index >= 11)"),
        "ln 13 / 15 cells with 0 deep fills (rung index >= 11)|2"
    );
    let m5 = read_tsv(&a.out, "m5.tsv");
    assert_eq!(m5.len(), 2);
    assert_eq!(
        (m5[1][3].as_str(), m5[1][4].as_str(), m5[1][5].as_str()),
        ("15.00", "30.00", "35.00")
    ); // the worst phase, % of D0
    assert_eq!(
        (m5[1][6].as_str(), m5[1][7].as_str(), m5[1][8].as_str()),
        ("1 of 2", "0 of 2", "1.200")
    );
    assert_eq!(m5[1][12], "5.0"); // B10 liquidations, median of 4 and 6
                                  // M1, M2, M3 and M6 all hold: the label
    let c6 = read_tsv(&a.out, "m6-counts.tsv");
    assert_eq!(
        cell_of(&c6, "M* chosen on November"),
        "M* chosen on November|no"
    );
    let rd = read_tsv(&a.out, "m-reading.tsv");
    assert_eq!(
        cell_of(&rd, "thesis label"),
        "thesis label|supported on the tune months|",
        "{rd:?}"
    );
    let _ = zero;
}
