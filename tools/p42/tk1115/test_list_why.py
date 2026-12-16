"""TK-1116: `list_why.py` — the reasons a signal list does not trade, read from the engine files of the base line (the numbers below are the y10 windows of the rehearsal of 16.12)."""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import list_why as L  # noqa: E402

PARAMS = "Params { exit: ExitCfg { lat_ms: 4, ent_w_ms: 5, ent_x_bp: 0, ls_m: 0 } }"


def window(root, w, signals, trades, rej, entered, why):
    d = root / w / "engine" / "a"
    d.mkdir(parents=True)
    meta = {"id": "a", "params": PARAMS, "short": {"signals_total": signals, "trades": trades, "rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]": rej}}
    (d / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    (d / "short-entryrej.csv").write_text("sym,level,sig_ms,why\n" + "".join(f"S{i}USDT,0,{i},{k}\n" for k, n in why.items() for i in range(n)), encoding="utf-8")
    (root / w / "log").write_text(f"x\nxgrid batch {w}: configs 1, stream rows {signals} (sum), union rows {signals} (1.00 per row), walked rows {entered} against {entered} walked by single tables (1.00x)\n", encoding="utf-8")


def test_counts_add_up_and_the_tsv_is_written(tmp_path):
    # ident y10: 238 rows, 199 enter the table (the table refused 39, 11 of them behind a spent level in the engine), 101 trades, 109 level spent, 28 refused by the entry rule
    window(tmp_path, "y10", 238, 101, [109, 0, 0, 0, 0, 28], 199, {"beyond": 18, "stale": 3, "zone": 7})
    window(tmp_path, "y11", 100, 60, [10, 0, 0, 0, 0, 30], 80, {"beyond": 10, "stale": 0, "zone": 20})
    out = L.summarize(str(tmp_path), "a", ["y10", "y11"])
    assert len(out) == 1  # 279 of 338 enter: no warning
    assert "rows 338, enter the table 279 (83 %)" in out[0] and "engine trades of the base line 161" in out[0]
    assert "level already spent 119" in out[0] and "entry rule refused 58: stale 3, beyond 28, zone 27" in out[0]
    tsv = (tmp_path / "list-why.tsv").read_text(encoding="utf-8").splitlines()
    assert tsv[0].split("\t")[:3] == ["window", "rows", "entered_table"] and tsv[1].split("\t")[0] == "y10" and len(tsv) == 3


def test_a_list_that_hardly_trades_says_why(tmp_path):
    # the delayed list of the rehearsal: 1 944 rows, 3 enter, 1 908 stale (no print within ew of sig_ms + lat)
    window(tmp_path, "y10", 1944, 3, [0, 0, 0, 0, 0, 1941], 3, {"stale": 1908, "beyond": 20, "zone": 13})
    out = L.summarize(str(tmp_path), "a", ["y10"])
    assert len(out) == 2
    assert "WARN only 3 of 1944 list rows enter (0 %)" in out[1] and "ew=5 ex=0" in out[1] and "stale 1908" in out[1]


def test_a_window_without_files_is_named_not_fatal(tmp_path):
    window(tmp_path, "y10", 10, 8, [0, 0, 0, 0, 0, 2], 8, {"stale": 2})
    out = L.summarize(str(tmp_path), "a", ["y10", "y11"])
    assert any("y11: no log" in o for o in out) and out[0].startswith("list why: rows 10")


def test_cli_exit_code_is_zero_and_usage_is_two(tmp_path):
    window(tmp_path, "y10", 10, 8, [0, 0, 0, 0, 0, 2], 8, {"stale": 2})
    r = subprocess.run([sys.executable, os.path.join(HERE, "list_why.py"), str(tmp_path), "a", "y10"], capture_output=True, text=True)
    assert r.returncode == 0 and "list why: rows 10" in r.stdout
    assert subprocess.run([sys.executable, os.path.join(HERE, "list_why.py")], capture_output=True, text=True).returncode == 2
