//! TK-825 (`breakout tick --ext-entries`): строка файла внешних входов заменяет сигнал фазы 1 — `ext_sig` ставит сигнал на последнюю сделку ≤ `sig_ms`, дальше обычный `run_tick`;
//! строка `long` на ленте даёт зеркальные ноги строки `short` на зеркальной ленте (цена → 200 − цена, сторона сделки наоборот).

use super::*;
use crate::breakout::rowcache::{Kind, RowCache};
use crate::breakout::tick::{ext_sig, zone_at, TickTrade};
use crate::breakout::tick_cli::{
    check_ext_days, ext_key, ext_sigs, ext_sigs_with, parse_ext_entries, ExtRow,
};
use std::sync::atomic::{AtomicUsize, Ordering};

const LEVEL: f64 = 100.025;

/// Лента лонга вокруг минуты `t1` (мс внутри минуты, цена, продавец-тейкер): сделка на 20 000 мс — сигнал, на 30 000 — первая сделка покупателя после неё (вход), в следующей минуте — пробой стопа.
fn long_tape() -> Vec<(u32, f64, bool)> {
    vec![
        (0, 99.0, false),
        (10_000, 99.5, false),
        (20_000, 99.8, false),
        (30_000, 100.10, false),
        (40_000, 99.9, true),
        (60_000, 90.0, true),
    ]
}

/// Мир одной монеты TEST и её сутки: `flip` — зеркало для шорта.
fn ext_world(t1: usize, flip: bool) -> (Sym, MemSrc) {
    let mut c = level_world();
    for m in t1 - 5..t1 {
        set(&mut c, m, 99.5, 99.6, 99.4, 99.5); // волатильность до сигнала: NATR выхода > 0
    }
    if flip {
        c = mirror(&c, 200.0);
    }
    let ticks: Vec<Tick> = long_tape()
        .into_iter()
        .map(|(ms, p, bm)| {
            let (p, bm) = if flip { (200.0 - p, !bm) } else { (p, bm) };
            Tick::new(px(p), (t1 % 1440) as u32 * 60_000 + ms, bm)
        })
        .collect();
    let mut m = HashMap::new();
    m.insert(("TEST".to_string(), t1 / 1440), Arc::new(ticks));
    (Sym::from_cols("TEST", c, Vec::new()), MemSrc(m))
}

/// Мир нескольких монет (одна лента на всех): имена `names`, сутки каждой — те же сделки, что у `ext_world`.
fn ext_world_coins(t1: usize, names: &[&str]) -> (Vec<Sym>, MemSrc) {
    let (_, src0) = ext_world(t1, false);
    let ticks = src0.day("TEST", t1 / 1440).expect("сутки");
    let (mut syms, mut m) = (Vec::new(), HashMap::new());
    for n in names {
        let mut c = level_world();
        for mi in t1 - 5..t1 {
            set(&mut c, mi, 99.5, 99.6, 99.4, 99.5);
        }
        syms.push(Sym::from_cols(n, c, Vec::new()));
        m.insert((n.to_string(), t1 / 1440), Arc::clone(&ticks));
    }
    (syms, MemSrc(m))
}

fn ext_run(t1: usize, side: Side, lp: f64, id: u32) -> (Vec<TickTrade>, i64) {
    let flip = side == Side::Short;
    let (s, src) = ext_world(t1, flip);
    let p = lv_params();
    let sig_ms = (t1 as i64 / 1440) * DAY_MS + (t1 as i64 % 1440) * MIN_MS + 20_000;
    let day = src.day("TEST", t1 / 1440).expect("сутки");
    let mut sg = ext_sig(0, id, (sig_ms, px(lp)), side, &day).expect("сигнал");
    sg.zone = zone_at(&s, &p.sig, sg.t as usize).unwrap_or(0);
    let syms = [s];
    let r = run_tick(
        &syms,
        &[sg],
        side,
        &p.exit,
        &p.port,
        &src,
        RunOpts::default(),
    );
    (r.trades, sig_ms)
}

#[test]
fn ext_row_long_gives_the_mirror_of_the_short_row() {
    let t1 = BORN + 100;
    let (long, sig_ms) = ext_run(t1, Side::Long, LEVEL, 7);
    let (short, _) = ext_run(t1, Side::Short, 200.0 - LEVEL, 7);
    assert_eq!((long.len(), short.len()), (1, 1), "обе строки дают сделку");
    let (l, s) = (&long[0], &short[0]);
    // время входа и выхода, вид и тейки — те же; цена входа — зеркало (200 − цена) с точностью проскальзывания
    assert_eq!(l.sig_ms, sig_ms);
    assert_eq!((l.level, s.level), (7, 7), "level = id строки");
    assert_eq!(l.entry_ms, s.entry_ms);
    assert_eq!(l.entry_ms % DAY_MS, (t1 as i64 % 1440) * MIN_MS + 30_000);
    assert_eq!(l.exit_ms, s.exit_ms);
    assert_eq!((l.kind, l.takes), (s.kind, s.takes));
    assert_eq!(l.kind, ExitKind::HardStop);
    assert!(
        (l.entry_px + s.entry_px - px(200.0)).abs() < px(200.0) / 100,
        "вход лонга {} и шорта {}",
        l.entry_px,
        s.entry_px
    );
    assert!(l.net < 0.0 && s.net < 0.0, "стоп убыточен в обе стороны");
}

/// TK-1115 (part X): the list a stored table or the `P42_SIGSX` dump gives — one level number on several rows of a coin (the level fires again, same price) and on several
/// coins — passes the parse unchanged; the rows keep their `id`, and the signals made of them carry it as `level` (the walk's level key `(sym, level)`).
#[test]
fn ext_entries_list_exported_from_a_table_enters_with_repeated_levels() {
    let exported = "id,sym,sig_ms,side,lp_e8\n\
        2,AIAUSDT,1213203055,short,28001000\n\
        0,AVNTUSDT,1248502475,short,195700000\n\
        0,AVNTUSDT,1248541913,short,195700000\n\
        0,AVNTUSDT,1248600000,short,195600000\n\
        0,AIAUSDT,1250000000,short,29000000\n\
        2,AIAUSDT,1260000000,short,28001000\n\
        0,AVNTUSDT,1248502475,long,195700000\n";
    let rows = parse_ext_entries(exported).expect("разбор");
    assert_eq!(rows.len(), 7, "ни одна строка не потеряна");
    let key = |r: &crate::breakout::tick_cli::ExtRow| (r.sym.clone(), r.id);
    let mut ks: Vec<_> = rows.iter().map(key).collect();
    ks.sort();
    ks.dedup();
    assert_eq!(
        ks.len(),
        3,
        "три уровня (монета, id) на семи строках: уровни повторяются и номера общие у монет"
    );
    assert_eq!(rows.iter().filter(|r| r.id == 0).count(), 5);
    // a level whose price moved between its signals (a version of the level: 5 pairs of the 891 in the 16 stored windows, up to 14.7 bps) is still one level — not refused
    assert_eq!(
        rows.iter()
            .filter(|r| r.sym == "AVNTUSDT" && r.id == 0 && r.side == Side::Short)
            .map(|r| r.lp_e8)
            .collect::<Vec<_>>(),
        vec![195_700_000, 195_700_000, 195_600_000]
    );
    // the same id on two rows of a coin gives two signals of one level
    let t1 = BORN + 100;
    let (_, src) = ext_world(t1, false);
    let day = src.day("TEST", t1 / 1440).expect("сутки");
    let m0 = (t1 as i64 / 1440) * DAY_MS + (t1 as i64 % 1440) * MIN_MS;
    let a = ext_sig(0, 5, (m0 + 20_000, px(LEVEL)), Side::Long, &day).expect("сигнал");
    let b = ext_sig(0, 5, (m0 + 30_000, px(LEVEL)), Side::Long, &day).expect("сигнал");
    assert_eq!((a.sym, a.level, b.sym, b.level), (0, 5, 0, 5));
    assert_ne!(a.ms, b.ms);
}

/// TK-1115 (list lane): rows of ONE ms are ordered as phase 1 orders its signals — `(ms, lx == 0, dist, sym, level)` (`sort_tsigs`) — not by `(ms, level)`: a tie across coins and levels is met by the portfolio
/// in the same order as with phase 1. Four rows at one ms: the near-level rows (small distance) go first, among them by coin index, then the far-level row although its level number is the smallest.
#[test]
fn ext_sigs_order_ties_of_one_ms_as_phase_1_does() {
    let t1 = BORN + 100;
    let (syms, src) = ext_world_coins(t1, &["AAA", "BBB", "CCC"]);
    let ms = (t1 as i64 / 1440) * DAY_MS + (t1 as i64 % 1440) * MIN_MS + 20_000;
    let (near, far) = (px(LEVEL), px(LEVEL + 1.0));
    let row = |id: u32, sym: &str, lp_e8: i64| ExtRow {
        id,
        sym: sym.to_string(),
        sig_ms: ms,
        side: Side::Long,
        lp_e8,
    };
    let rows = [
        row(3, "AAA", far),
        row(7, "BBB", near),
        row(5, "CCC", near),
        row(9, "AAA", near),
    ];
    let (sigs, st) = ext_sigs(&rows, &syms, Side::Long, &src, 2);
    assert_eq!((st.rows, st.used, st.no_day, st.no_trade), (4, 4, 0, 0));
    assert!(sigs.iter().all(|s| s.ms == ms), "одна мс у всех строк");
    assert!(
        sigs[3].dist > sigs[0].dist && sigs[0].dist == sigs[1].dist && sigs[1].dist == sigs[2].dist
    );
    let order: Vec<(u16, u32)> = sigs.iter().map(|s| (s.sym, s.level)).collect();
    assert_eq!(
        order,
        vec![(0, 9), (1, 7), (2, 5), (0, 3)],
        "порядок фазы 1"
    );
    // the old key `(ms, level)` would have given 3, 5, 7, 9
    let mut old: Vec<u32> = sigs.iter().map(|s| s.level).collect();
    old.sort_unstable();
    assert_eq!(old, vec![3, 5, 7, 9]);
    assert_ne!(order.iter().map(|o| o.1).collect::<Vec<_>>(), old);
}

/// TK-1115 (list lane): the portfolio books the grid days `[START_DAY, START_DAY + COUNT_DAYS)` = `[14, 74)`; a row of a job's side outside them was an unsigned underflow deep in the run (a list from day 0 panicked
/// with «index out of bounds: the len is 60 but the index is 18446744073709551604»): now an error before phase 1 that names the row; rows of the other side are not judged.
#[test]
fn ext_rows_outside_the_signal_days_are_refused_before_phase_1() {
    let row = |sig_ms: i64, side: Side| ExtRow {
        id: 4,
        sym: "AAA".to_string(),
        sig_ms,
        side,
        lp_e8: 100,
    };
    let sh = [Side::Short];
    assert!(check_ext_days(&[row(14 * DAY_MS, Side::Short)], &sh).is_ok());
    assert!(check_ext_days(&[row(74 * DAY_MS - 1, Side::Short)], &sh).is_ok());
    let early = check_ext_days(&[row(14 * DAY_MS - 1, Side::Short)], &sh).expect_err("до суток 14");
    let (late, e) = (74 * DAY_MS, early.to_string());
    assert!(
        e.contains("AAA") && e.contains("сутки 13") && e.contains("[14, 74)"),
        "{e}"
    );
    assert!(check_ext_days(&[row(late, Side::Short)], &sh).is_err());
    assert!(
        check_ext_days(&[row(0, Side::Long)], &sh).is_ok(),
        "строка другой стороны не судится"
    );
    assert!(check_ext_days(&[row(0, Side::Long)], &[Side::Short, Side::Long]).is_err());
}

#[test]
fn ext_sig_fields_idx_between_trades_and_the_short_frame() {
    let t1 = BORN + 100;
    let (_, src) = ext_world(t1, false);
    let day = src.day("TEST", t1 / 1440).expect("сутки");
    let m0 = (t1 as i64 / 1440) * DAY_MS + (t1 as i64 % 1440) * MIN_MS;
    // на сделку (20 000) и между сделками (25 000) — один и тот же idx (последняя до 25 000); на 30 000 — следующая
    let at = |ms: i64| ext_sig(3, 9, (m0 + ms, px(LEVEL)), Side::Long, &day).expect("сигнал");
    assert_eq!((at(20_000).idx, at(25_000).idx, at(30_000).idx), (2, 2, 3));
    let sg = at(20_000);
    assert_eq!(
        (sg.sym, sg.level, sg.t as usize, sg.day as usize),
        (3, 9, t1, t1 / 1440)
    );
    assert_eq!(sg.ms, m0 + 20_000);
    assert_eq!(
        (sg.lp, sg.far, sg.nxt, sg.lx, sg.zone, sg.pa),
        (px(LEVEL), px(LEVEL), 0, 0, 0, 0)
    );
    assert!(!sg.ws);
    // расстояние сделки idx до уровня: (100,025 − 99,8) / 100,025 = 22 494 e8
    assert_eq!(sg.dist, 224_943);
    // шорт: рама с обратным знаком — цена уровня и ленты берутся с минусом
    let (_, srcs) = ext_world(t1, true);
    let days = srcs.day("TEST", t1 / 1440).expect("сутки");
    let ss = ext_sig(3, 9, (m0 + 20_000, px(200.0 - LEVEL)), Side::Short, &days).expect("сигнал");
    assert_eq!(ss.lp, -px(200.0 - LEVEL));
    assert_eq!(ss.idx, 2);
    assert!(
        (i64::from(ss.dist) - i64::from(sg.dist)).abs() < 300,
        "дистанция зеркальна с точностью рамы"
    );
    // сигнал раньше первой сделки суток и вне суток времён — нет строки
    assert!(ext_sig(3, 9, (m0 - 1, px(LEVEL)), Side::Long, &day).is_none());
    assert!(ext_sig(3, 9, (-1, px(LEVEL)), Side::Long, &day).is_none());
}

#[test]
fn ext_entries_file_parse_rules() {
    let ok = "id,sym,sig_ms,side,lp_e8\n1,BTCUSDT,1000,short,5000000000\r\n\n2,ETHUSDT,2000,long,300000000\n";
    let rows = parse_ext_entries(ok).expect("разбор");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (
            rows[0].id,
            rows[0].sym.as_str(),
            rows[0].sig_ms,
            rows[0].side,
            rows[0].lp_e8
        ),
        (1, "BTCUSDT", 1000, Side::Short, 5_000_000_000)
    );
    assert_eq!(rows[1].side, Side::Long);
    let bad = |t: &str| parse_ext_entries(t).expect_err(t).to_string();
    assert!(bad("sym,id,sig_ms,side,lp_e8\n1,A,1,short,5\n").contains("заголовок"));
    // TK-1115: a repeated id is a level that fires again (or another coin's level number) — accepted; the same signal twice is a duplicated row — refused
    assert!(bad("id,sym,sig_ms,side,lp_e8\n1,A,1,short,5\n1,A,1,short,5\n").contains("повторён"));
    assert!(
        bad("id,sym,sig_ms,side,lp_e8\n1,A,1,short,5\n2,A,2,short,5\n1,A,1,short,6\n")
            .contains("строка 4")
    );
    assert!(bad("id,sym,sig_ms,side,lp_e8\n1,A,1,up,5\n").contains("side"));
    assert!(bad("id,sym,sig_ms,side,lp_e8\n1,A,1,short\n").contains("полей 4"));
    assert!(bad("id,sym,sig_ms,side,lp_e8\n1,A,x,short,5\n").contains("sig_ms"));
    assert!(bad("id,sym,sig_ms,side,lp_e8\n1,A,1,short,0\n").contains("положительными"));
    assert!(bad("id,sym,sig_ms,side,lp_e8\n").contains("нет строк"));
}

#[test]
fn ext_sig_idx_is_the_first_trade_of_the_sig_ms_else_the_last_before() {
    // сделки суток 0 в мс 10, 20, 20, 20, 30: сигнал в 20 — первая из трёх (остальные — после сигнала, как у R2); между сделками — последняя до него
    let ticks: Vec<Tick> = [10u32, 20, 20, 20, 30]
        .iter()
        .map(|&ms| Tick::new(px(100.0), ms, false))
        .collect();
    let idx = |ms: i64| ext_sig(0, 1, (ms, px(LEVEL)), Side::Long, &ticks).map(|s| s.idx);
    assert_eq!(idx(10), Some(0));
    assert_eq!(idx(20), Some(1));
    assert_eq!(idx(25), Some(3));
    assert_eq!(idx(30), Some(4));
    assert_eq!(idx(9), None, "до первой сделки суток");
}

/// A source that counts the days it hands out and stamps its files with a fixed text (the row cache's view of «the same files» / «other files»).
struct CountSrc<'a> {
    inner: &'a MemSrc,
    stamp: &'a str,
    days: AtomicUsize,
}

impl TradeSrc for CountSrc<'_> {
    fn day(&self, sym: &str, day: usize) -> Option<Arc<Vec<Tick>>> {
        self.days.fetch_add(1, Ordering::Relaxed);
        self.inner.day(sym, day)
    }
    fn day_stamp(&self, _sym: &str, _day: usize) -> Option<String> {
        Some(self.stamp.to_string())
    }
}

/// TK-1115 part LS: a list row whose record exists is built from it without reading the day of ticks, with the same signal; another stamp of the day file is a miss; a record that disagrees with the
/// ticks is found by the sampled check.
#[test]
fn ext_row_cache_gives_the_same_signals_without_reading_the_ticks() {
    let t1 = BORN + 100;
    let (syms, mem) = ext_world_coins(t1, &["AAA", "BBB"]);
    let ms = (t1 as i64 / 1440) * DAY_MS + (t1 as i64 % 1440) * MIN_MS + 20_000;
    let row = |id: u32, sym: &str, lp_e8: i64| ExtRow {
        id,
        sym: sym.to_string(),
        sig_ms: ms,
        side: Side::Short,
        lp_e8,
    };
    let rows = [
        row(3, "AAA", px(LEVEL)),
        row(4, "BBB", px(LEVEL + 1.0)),
        row(5, "AAA", px(LEVEL + 2.0)),
    ];
    let dir = std::env::temp_dir().join(format!("rc-ext-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rc = RowCache::new(dir.clone(), "t".into(), 0);
    let (cold_src, warm_src, other_src) = (
        CountSrc {
            inner: &mem,
            stamp: "a",
            days: AtomicUsize::new(0),
        },
        CountSrc {
            inner: &mem,
            stamp: "a",
            days: AtomicUsize::new(0),
        },
        CountSrc {
            inner: &mem,
            stamp: "b",
            days: AtomicUsize::new(0),
        },
    );
    let (plain, _) = ext_sigs_with(None, &rows, &syms, Side::Short, &cold_src, 1);
    let (cold, st) = ext_sigs_with(Some(&rc), &rows, &syms, Side::Short, &cold_src, 1);
    assert_eq!(format!("{plain:?}"), format!("{cold:?}"));
    assert_eq!((st.rows, st.used), (3, 3));
    assert_eq!(rc.hits(Kind::Ext), 0);
    let (warm, st) = ext_sigs_with(Some(&rc), &rows, &syms, Side::Short, &warm_src, 1);
    assert_eq!(
        format!("{plain:?}"),
        format!("{warm:?}"),
        "the cached signals are the computed ones"
    );
    assert_eq!((st.rows, st.used, st.no_day, st.no_trade), (3, 3, 0, 0));
    assert_eq!(rc.hits(Kind::Ext), 3);
    assert_eq!(
        warm_src.days.load(Ordering::Relaxed),
        0,
        "a hit reads no day of ticks"
    );
    let (_, _) = ext_sigs_with(Some(&rc), &rows, &syms, Side::Short, &other_src, 1);
    assert_eq!(rc.hits(Kind::Ext), 3, "another file stamp is a miss");
    assert!(other_src.days.load(Ordering::Relaxed) > 0);
    // a record that is not the ticks' answer: the sampled check (every hit here) counts it
    let strict = RowCache::new(dir.clone(), "t".into(), 1);
    let key = ext_key("AAA", &rows[0], ms / DAY_MS, &warm_src).expect("key");
    strict.store(Kind::Ext, &key, &[0, 0, 0, 0, 7, 0, 0, 0]);
    let _ = ext_sigs_with(Some(&strict), &rows, &syms, Side::Short, &warm_src, 1);
    assert_eq!(strict.bad(), 1, "the wrong record is found");
    let _ = std::fs::remove_dir_all(dir);
}
