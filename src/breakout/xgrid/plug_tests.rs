//! TK-1112 part A: the importers and the exporter (engine ftab / external-exit CSVs ↔ columns), the value-column mask with its look-ahead refusal, the run ledger.
//! The tape-bound pieces (the exit fill of a foreign moment) are in `xcols_tests.rs`; the round trip on the real windows is `tools/p42/tk1112/plug_check.sh`.

use super::*;
use crate::breakout::params::Params;
use crate::breakout::xgrid::spec::{parse_spec, Source};

const T0: i64 = 1_000_000;

fn sigs() -> Vec<Sig> {
    [(0u16, 100i64), (1, 200), (0, 300), (0, 400)]
        .iter()
        .map(|&(sym, ms)| Sig {
            sig_ms: ms,
            sym,
            ..Default::default()
        })
        .collect()
}

fn syms() -> Vec<String> {
    vec!["AAAUSDT".to_string(), "BBBUSDT".to_string()]
}

/// Four rows: AAA 100 (entry 110), BBB 200 (entry 215), AAA 300 (no lot), AAA 400 (entry 450).
fn info() -> TInfo {
    let s = sigs();
    TInfo {
        window: "w".into(),
        rows_key: rows_key(&s, &syms()),
        t0: T0,
        latx_ms: 4,
        syms: syms(),
        keys: s.iter().map(|x| (x.sym, x.sig_ms)).collect(),
        entry: vec![Some(110), Some(215), None, Some(450)],
    }
}

fn col(name: &str, scale: i64, k: KnownAt) -> ImpCol {
    ImpCol {
        name: name.into(),
        vs: None,
        scale,
        known_at: k,
    }
}

fn refused<T>(r: Result<T>) -> String {
    match r {
        Ok(_) => "accepted".to_string(),
        Err(e) => e.to_string(),
    }
}

const FTAB: &str = "sym,sig_ms,m3,h3,asof_ms\n\
AAAUSDT,100,1.25,,90\n\
BBBUSDT,200,-0.5,7,200\n\
CCCUSDT,300,1,1,1\n\
AAAUSDT,100,2.5,3,95\n";

#[test]
fn the_names_of_an_import_are_parsed() {
    let c = parse_imp_cols("m3=bc5m_dL_atr:1000:signal, h3:1, z=q", false).expect("cols");
    assert_eq!(c.len(), 3);
    assert_eq!(
        (
            c[0].name.as_str(),
            c[0].vs.as_deref(),
            c[0].scale,
            c[0].known_at
        ),
        ("m3", Some("bc5m_dL_atr"), 1000, KnownAt::Signal)
    );
    assert_eq!((c[1].scale, c[1].known_at), (1, KnownAt::Signal));
    assert_eq!(
        (c[2].scale, c[2].known_at),
        (DEFAULT_SCALE, KnownAt::Signal)
    );
    let f = parse_imp_cols("a=timer_sig_60s,b", true).expect("fire");
    assert_eq!(f[0].vs.as_deref(), Some("timer_sig_60s"));
    assert_eq!(f[1].known_at, KnownAt::Fire);
    for bad in [
        "",
        "a:0",
        "a:x",
        "a:1:later",
        "a:1:signal:9",
        "a,a",
        "a.fill_ms",
    ] {
        assert!(parse_imp_cols(bad, false).is_err(), "{bad}");
    }
    assert!(parse_imp_cols("a:1000", true).is_err());
}

#[test]
fn an_ftab_file_becomes_value_columns_as_the_engine_reads_it() {
    let cols = [
        col("m3", 1000, KnownAt::Signal),
        col("h3", 1, KnownAt::Fire),
    ];
    // `asof_ms` is checked for the signal-class column only: row 1 has asof 95 <= 100 and 200 <= 200
    let (m, rows) = import_ftab_text(&info(), FTAB, "f.csv", &cols[..1]).expect("import");
    assert_eq!(
        rows.iter().map(|r| r.v[0]).collect::<Vec<_>>(),
        [2500, -500, UNK, UNK]
    );
    let s = m.source.expect("source");
    assert_eq!(s.kind, "ftab");
    // 4 file rows: 3 keys of the table (one of them twice, the later wins as the engine's `keys.insert`), 1 other coin
    assert_eq!(
        (
            s.file_rows,
            s.rows_matched,
            s.rows_unmatched,
            s.rows_repeated
        ),
        (4, 3, 1, 1)
    );
    assert_eq!(s.table_rows_without_value, 2);
    assert_eq!(s.asof, "given");
    assert_eq!(m.cols[0].known_at, Some(KnownAt::Signal));
    assert!(!m.cols[0].checked);
    assert_eq!(m.rows, 4);
    assert_eq!(m.rows_key, info().rows_key);
    // an empty cell is «no value», not zero; a later `h3` row replaces the earlier one
    let (_, rows) = import_ftab_text(&info(), FTAB, "f.csv", &cols[1..]).expect("import");
    assert_eq!(
        rows.iter().map(|r| r.v[0]).collect::<Vec<_>>(),
        [3, 7, UNK, UNK]
    );
}

#[test]
fn a_datum_later_than_the_signal_is_refused() {
    let late = "sym,sig_ms,m3,asof_ms\nAAAUSDT,100,1,101\n";
    let e = refused(import_ftab_text(
        &info(),
        late,
        "f.csv",
        &[col("m3", 1000, KnownAt::Signal)],
    ));
    assert!(e.contains("look-ahead") && e.contains("signal"), "{e}");
    // the same row is fine for a column that is known at the fire; an `entry` column is held to the entry of lot 1 (110)
    assert!(import_ftab_text(&info(), late, "f.csv", &[col("m3", 1000, KnownAt::Fire)]).is_ok());
    assert!(import_ftab_text(&info(), late, "f.csv", &[col("m3", 1000, KnownAt::Entry)]).is_ok());
    let later = "sym,sig_ms,m3,asof_ms\nAAAUSDT,100,1,111\n";
    let e = refused(import_ftab_text(
        &info(),
        later,
        "f.csv",
        &[col("m3", 1000, KnownAt::Entry)],
    ));
    assert!(e.contains("look-ahead"), "{e}");
    // no `asof_ms` column: accepted, and said so in the meta
    let none = "sym,sig_ms,m3\nAAAUSDT,100,1\n";
    let (m, _) = import_ftab_text(&info(), none, "f.csv", &[col("m3", 1000, KnownAt::Signal)])
        .expect("import");
    assert_eq!(m.source.expect("source").asof, "absent");
}

#[test]
fn an_ftab_import_names_its_faults() {
    let c = [col("m3", 1000, KnownAt::Signal)];
    for (text, want) in [
        ("", "empty"),
        ("sig_ms,sym,m3\n", "must start with"),
        ("sym,sig_ms,h3\nAAAUSDT,100,1\n", "no column `m3`"),
        ("sym,sig_ms,m3\nAAAUSDT,100\n", "fields"),
        ("sym,sig_ms,m3\nAAAUSDT,x,1\n", "sig_ms"),
        ("sym,sig_ms,m3\nAAAUSDT,100,abc\n", "not a number"),
        ("sym,sig_ms,m3\nAAAUSDT,100,9999999999\n", "does not fit"),
    ] {
        let e = refused(import_ftab_text(&info(), text, "f.csv", &c));
        assert!(e.contains(want), "{text:?}: {e}");
    }
    // the engine's spellings of «no value»
    let t = "sym,sig_ms,m3\nAAAUSDT,100,NA\nBBBUSDT,200,none\nAAAUSDT,400,nan\n";
    let (_, rows) = import_ftab_text(&info(), t, "f.csv", &c).expect("import");
    assert!(rows.iter().all(|r| r.v[0] == UNK));
}

fn dir_with(cols: Vec<ColSpec>, rows: &[RowOut], tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("plug_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    let meta = XMeta {
        format: FORMAT.into(),
        rows: rows.len(),
        window: "w".into(),
        rows_key: info().rows_key,
        row_bytes: cols
            .iter()
            .map(|c| if c.kind == "i32" { 4 } else { 8 })
            .sum(),
        cols,
        ..Default::default()
    };
    xcols::write_part(&d, "xcols.t", &meta, rows).expect("write");
    d
}

#[test]
fn a_value_column_exports_as_an_engine_ftab_file_and_reads_back_to_the_same_integers() {
    let cols = [
        col("m3", 1000, KnownAt::Signal),
        col("h3", 1, KnownAt::Signal),
    ];
    let (m, rows) = import_ftab_text(&info(), FTAB, "f.csv", &cols).expect("import");
    let d = dir_with(m.cols.clone(), &rows, "ftab");
    let x = Xcols::read(&d).expect("read");
    let text = export_ftab_text(&sigs(), &syms(), &x, &["m3".into(), "h3".into()]).expect("export");
    assert_eq!(
        text,
        "sym,sig_ms,m3,h3\nAAAUSDT,100,2.5,3\nBBBUSDT,200,-0.5,7\nAAAUSDT,300,,\nAAAUSDT,400,,\n"
    );
    let (_, back) = import_ftab_text(&info(), &text, "g.csv", &cols).expect("import");
    for (a, b) in rows.iter().zip(&back) {
        assert_eq!(a.v, b.v);
    }
    // an odd value: 12345 / 1000 and its text read back as the same integer
    let r = vec![
        RowOut {
            v: vec![12_345, -7, i32::MAX, 0],
            f: Vec::new()
        };
        4
    ];
    let cs: Vec<ColSpec> = ["a", "b", "c", "d"]
        .iter()
        .map(|n| ColSpec {
            name: (*n).into(),
            kind: "i32".into(),
            scale: 1000,
            note: String::new(),
            known_at: Some(KnownAt::Signal),
            checked: false,
        })
        .collect();
    let d2 = dir_with(cs, &r, "odd");
    let x2 = Xcols::read(&d2).expect("read");
    let names: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
    let t2 = export_ftab_text(&sigs(), &syms(), &x2, &names).expect("export");
    let cols2: Vec<ImpCol> = names
        .iter()
        .map(|n| col(n, 1000, KnownAt::Signal))
        .collect();
    let (_, back2) = import_ftab_text(&info(), &t2, "h.csv", &cols2).expect("import");
    assert_eq!(back2[0].v, vec![12_345, -7, i32::MAX, 0]);
    // a fire column is not a value column
    let e = refused(export_ftab_text(&sigs(), &syms(), &x2, &["nope".into()]));
    assert!(e.contains("not a value column"), "{e}");
    let _ = fs::remove_dir_all(&d);
    let _ = fs::remove_dir_all(&d2);
}

#[test]
fn the_engines_own_ftab_reader_drops_what_the_mask_drops() {
    use crate::breakout::ftab::FeatTab;
    // the exported file is read by the engine's `FeatTab::parse` and filtered by its `passes`; the grid's mask must drop the same candidates
    let vals = [1500, UNK, -200, 3000];
    let rows: Vec<RowOut> = vals
        .iter()
        .map(|&v| RowOut {
            v: vec![v],
            f: Vec::new(),
        })
        .collect();
    let cs = vec![ColSpec {
        name: "mkt".into(),
        kind: "i32".into(),
        scale: 1000,
        note: String::new(),
        known_at: Some(KnownAt::Signal),
        checked: false,
    }];
    let d = dir_with(cs, &rows, "engine");
    let x = Xcols::read(&d).expect("read");
    let text = export_ftab_text(&sigs(), &syms(), &x, &["mkt".to_string()]).expect("export");
    let idx: HashMap<&str, u16> = [("AAAUSDT", 0u16), ("BBBUSDT", 1)].into_iter().collect();
    let tab = FeatTab::parse(&text, &idx, &["mkt"]).expect("the engine reads the file");
    let c = tab.col("mkt").expect("column");
    let t = ValTab::from_xcols(&x);
    for hi in [false, true] {
        for fv in [-0.5, -0.2, 0.0, 1.5, 2.0, 3.0, 4.0] {
            let mask = t.drop_mask("mkt", hi, fv).expect("mask");
            for (r, s) in sigs().iter().enumerate() {
                let engine_drops = !ftab::passes(tab.value(c, s.sym, s.sig_ms), hi, fv);
                let grid_drops = (mask[r / 64] >> (r % 64)) & 1 == 1;
                assert_eq!(engine_drops, grid_drops, "row {r} hi {hi} fv {fv}");
            }
        }
    }
    let _ = fs::remove_dir_all(&d);
}

const XE: &str = "cell,sym,sig_ms,t_ms\n\
1,AAAUSDT,1000100,1000250\n\
2,BBBUSDT,1000200,1000300\n\
1,CCCUSDT,1000100,1000250\n\
1,AAAUSDT,1000999,1001000\n";

#[test]
fn an_external_exit_file_is_read_as_the_engine_reads_it() {
    let x = parse_xe(&info(), XE, "xe.csv", 2).expect("parse");
    // epoch ms of the file against the window's grid start: row 0 is AAA at 100 + T0
    assert_eq!(x.moments[0], [Some(1_000_250), None, None, None]);
    assert_eq!(x.moments[1], [None, Some(1_000_300), None, None]);
    assert_eq!(
        (x.file_rows, x.matched, x.unmatched, x.asof_given),
        (4, 2, 2, false)
    );
    // the engine refuses a repeated (cell, sym, sig_ms); a cell without a name is refused
    let rep = format!("{XE}1,AAAUSDT,1000100,1000260\n");
    assert!(refused(parse_xe(&info(), &rep, "xe.csv", 2)).contains("repeated"));
    assert!(refused(parse_xe(&info(), XE, "xe.csv", 1)).contains("cell 2 has no name"));
    assert!(refused(parse_xe(&info(), "cell,sym,sig_ms\n", "xe.csv", 1)).contains("header"));
    // the asof form: the datum may not be later than the fire
    let ok = "cell,sym,sig_ms,t_ms,asof_ms\n1,AAAUSDT,1000100,1000250,1000250\n";
    assert!(
        parse_xe(&info(), ok, "xe.csv", 1)
            .expect("parse")
            .asof_given
    );
    let late = "cell,sym,sig_ms,t_ms,asof_ms\n1,AAAUSDT,1000100,1000250,1000251\n";
    assert!(refused(parse_xe(&info(), late, "xe.csv", 1)).contains("look-ahead"));
}

#[test]
fn a_mask_reads_a_value_column_as_the_engines_filter_does() {
    let rows: Vec<RowOut> = [1500, UNK, -200, 3000]
        .iter()
        .map(|&v| RowOut {
            v: vec![v, 5],
            f: Vec::new(),
        })
        .collect();
    let cs = vec![
        ColSpec {
            name: "sig_col".into(),
            kind: "i32".into(),
            scale: 1000,
            note: String::new(),
            known_at: Some(KnownAt::Signal),
            checked: false,
        },
        ColSpec {
            name: "late_col".into(),
            kind: "i32".into(),
            scale: 1,
            note: String::new(),
            known_at: Some(KnownAt::Fire),
            checked: false,
        },
    ];
    let d = dir_with(cs, &rows, "mask");
    let x = Xcols::read(&d).expect("read");
    let t = ValTab::from_xcols(&x);
    assert_eq!(t.cols.len(), 2);
    assert_eq!(t.value(0, 0), Some(1.5));
    assert_eq!(t.value(0, 1), None);
    // `fo=hi fv=2`: drop a value above 2 — the candidate without a value passes
    assert_eq!(t.drop_mask("sig_col", true, 2.0).expect("mask"), [0b1000]);
    // `fo=lo fv=1`: drop a value below 1
    assert_eq!(t.drop_mask("sig_col", false, 1.0).expect("mask"), [0b0100]);
    // the threshold itself passes in both directions
    assert_eq!(t.drop_mask("sig_col", true, 3.0).expect("mask"), [0]);
    assert_eq!(t.drop_mask("sig_col", false, 1.5).expect("mask"), [0b0100]);
    // look-ahead and unknown names are refused by name
    let e = refused(t.drop_mask("late_col", true, 1.0));
    assert!(e.contains("look-ahead") && e.contains("fire"), "{e}");
    let e = refused(t.drop_mask("nope", true, 1.0));
    assert!(
        e.contains("not a value column") && e.contains("sig_col"),
        "{e}"
    );
    let mut t2 = t.clone();
    t2.cols[0].known_at = None;
    assert!(refused(t2.drop_mask("sig_col", true, 1.0)).contains("no look-ahead class"));
    // more than 64 rows: bit r of word r / 64
    let big = ValTab {
        cols: vec![ValEntry {
            name: "x".into(),
            scale: 1,
            known_at: Some(KnownAt::Signal),
            v: (0..130).collect(),
        }],
    };
    let w = big.drop_mask("x", true, 126.0).expect("mask");
    assert_eq!(w.len(), 3);
    assert_eq!(w[1] >> 63, 1);
    assert_eq!(w[2], 0b11);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn the_ledger_line_counts_what_a_run_used() {
    let infos = vec![
        ColInfo {
            name: "timer_sig_60s".into(),
            family: "timers".into(),
            checked: true,
            imported: false,
            asof_absent: false,
        },
        ColInfo {
            name: "timer_sig_30s".into(),
            family: "timers".into(),
            checked: false,
            imported: false,
            asof_absent: false,
        },
        ColInfo {
            name: "idea".into(),
            family: "import:idea".into(),
            checked: false,
            imported: true,
            asof_absent: true,
        },
    ];
    let used = [
        "idea".to_string(),
        "timer_sig_30s".to_string(),
        "timer_sig_60s".to_string(),
        "ghost".to_string(),
    ];
    let v = ledger_line(
        "spec.txt",
        "xr = a b\n",
        "x_e25_cn s=2.5",
        16,
        1589,
        1_000_000,
        900_000,
        37_584,
        None,
        &used,
        &infos,
        7,
    );
    assert_eq!(v["cells_written"], 1_000_000);
    assert_eq!(v["cells"], 900_000);
    assert_eq!(v["walks"], 37_584);
    assert!(v["distinct_result_vectors"].is_null());
    assert!(v["distinct_result_vectors_note"]
        .as_str()
        .is_some_and(|s| s.contains("не посчитано")));
    assert_eq!(v["spec_fnv64"], fnv64_hex(b"xr = a b\n"));
    assert_eq!(v["columns_used_total"], 4);
    assert_eq!(v["columns_used_by_family"]["timers"], 2);
    assert_eq!(v["columns_used_by_family"]["import:idea"], 1);
    assert_eq!(v["columns_used_by_family"]["unknown"], 1);
    // never compared with the engine: the 30 s timer, the import, the name the tables do not know
    assert_eq!(v["unchecked_columns_used"], 3);
    assert_eq!(v["imported_columns_used"], 1);
    assert_eq!(v["imported_columns_without_asof_used"], 1);
    let counted = ledger_line("s", "", "e", 1, 1, 1, 1, 1, Some(9), &[], &[], 0);
    assert_eq!(counted["distinct_result_vectors"], 9);
    assert_eq!(counted["unchecked_columns_used"], 0);
    // one compact line per run, appended
    let p = std::env::temp_dir().join(format!("plug_ledger_{}.jsonl", std::process::id()));
    let _ = fs::remove_file(&p);
    append_ledger(&p, &v).expect("append");
    append_ledger(&p, &counted).expect("append");
    let t = fs::read_to_string(&p).expect("read");
    assert_eq!(t.lines().count(), 2);
    assert!(serde_json::from_str::<serde_json::Value>(t.lines().next().unwrap_or("")).is_ok());
    let _ = fs::remove_file(&p);
}

#[test]
fn the_used_rules_are_the_values_of_xr() {
    let names: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    let axes = parse_spec("s = 3 4\nxr = none c a").expect("spec");
    let g = Source::from_spec(&Params::base(), axes, -1, 5, &names, &[]).expect("grid");
    assert_eq!(used_rules(&g, &names), ["a", "c"]);
    let axes = parse_spec("s = 3 4").expect("spec");
    let g = Source::from_spec(&Params::base(), axes, -1, 5, &names, &[]).expect("grid");
    assert!(used_rules(&g, &names).is_empty());
    let l = Source::from_lines(
        &Params::base(),
        "c1 s=3 xr=b\nc2 s=4\nc3 s=5 xr=b\n",
        -1,
        5,
        &names,
        &[],
    )
    .expect("list");
    assert_eq!(used_rules(&l, &names), ["b"]);
}

#[test]
fn a_tag_comes_from_the_file_name() {
    assert_eq!(stem_of_path("/data/x/ftab-{window}.csv"), "ftab");
    assert_eq!(stem_of_path("C:\\a\\my idea.v2.csv"), "my_idea");
    assert!(valid_tag("idea-1_a"));
    assert!(!valid_tag("a.b") && !valid_tag("") && !valid_tag("a b"));
}

#[test]
fn the_ledger_is_written_by_default_beside_the_run_output_and_the_env_path_overrides() {
    let out = Path::new("runs/x1");
    assert_eq!(ledger_path(out, None), out.join("ledger.jsonl"));
    assert_eq!(ledger_path(out, Some("".into())), out.join("ledger.jsonl"));
    assert_eq!(
        ledger_path(out, Some("all/ledger.jsonl".into())),
        PathBuf::from("all/ledger.jsonl")
    );
    // a second run appends a line, it never replaces the first
    let dir = std::env::temp_dir().join(format!("tk1112-ledger-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let p = ledger_path(&dir.join("run"), None);
    let a = serde_json::json!({"cells": 1});
    let b = serde_json::json!({"cells": 2});
    append_ledger(&p, &a).unwrap();
    append_ledger(&p, &b).unwrap();
    let text = fs::read_to_string(&p).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines, vec![r#"{"cells":1}"#, r#"{"cells":2}"#]);
    fs::remove_dir_all(&dir).unwrap();
}
