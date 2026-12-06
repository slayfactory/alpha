"""TK-927: keep_book.py on a synthetic collector day + bot run dir (needs the `zstd` binary, as on srv). Run: python3 -m pytest test_keep_book.py"""
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import keep_book as K  # noqa: E402

T0 = "2026-12-01"
D0 = K.ms("2026-12-04")  # the event day


def shard(path, rows):
    """rows: (T ms, sym, bid, ask) -> collector `b` lines (first line absolute rx ns, then dns; lag 5 ms, ET 0)."""
    lines, prev = [], None
    for T, s, bid, ask in rows:
        rx = (T + 5) * 1_000_000
        lines.append("\t".join(["b", str(rx if prev is None else rx - prev), "5", "0", s, "1", bid, "7", ask, "9"]))
        prev = rx
    raw = path + ".raw"
    open(raw, "w").write("\n".join(lines) + "\n")
    subprocess.run(["zstd", "-q", "-f", raw, "-o", path], check=True)
    os.remove(raw)


def setup_dirs(tmp):
    root, bot, keep = (os.path.join(tmp, x) for x in ("root", "bot", "keep"))
    os.makedirs(os.path.join(root, "2026-12-04"))
    os.makedirs(os.path.join(root, "2026-12-05"))
    os.makedirs(os.path.join(bot, "f190c"))
    json.dump({"env": {"P42_T0": T0}}, open(os.path.join(bot, "run-env.json"), "w"))
    base = K.ms(T0)
    sig = D0 + 3_600_000 - base  # 01:00 on the event day, rel. T0
    ext = sig + 600_000
    tch = sig - 1_800_000  # 00:30, same day
    open(os.path.join(bot, "f190c", "short-trades.csv"), "w").write(
        "sym,level,sig_min,entry_min,exit_min,entry_px_e8,kind,takes,gross,fees,funding,net,entry_day,sig_ms,entry_ms,exit_ms\n"
        f"AAAUSDT,1,0,0,0,100,rt,0,0,0,0,0,0,{sig},{sig + 4},{ext}\n")
    open(os.path.join(bot, "f190c", "short-setup.csv"), "w").write(
        "sym,level,sig_ms,role,px_e8,from_ms,to_ms,reason\n"
        f"AAAUSDT,1,{sig},level,9900000000,0,0,traded\n"
        f"AAAUSDT,1,{sig},touch,9900000000,0,0,pivot bar 1;extremum_ms={tch};confirm_ms=0\n")
    t = D0 + 3_600_000
    rows = [(t - 120_000, "AAAUSDT", "100.0", "100.1"),  # before every window of the signal: the state at lo
            (t - 70_000, "AAAUSDT", "100.2", "100.3"),
            (t - 30_000, "BBBUSDT", "5", "6"),  # other coin: never kept
            (t - 10_000, "AAAUSDT", "100.2", "100.3"),  # same state: dropped
            (t + 1_000, "AAAUSDT", "99.9", "100.0"),
            (t + 59_000, "AAAUSDT", "99.8", "99.9"),
            (t + 61_000, "AAAUSDT", "99.7", "99.8"),  # after the signal window
            (t + 600_000, "AAAUSDT", "99.0", "99.1")]  # exit time
    tm = base + tch
    rows = sorted(rows + [(tm - 1_000, "AAAUSDT", "99.5", "99.6"), (tm + 30_000, "AAAUSDT", "99.0", "99.1")])
    shard(os.path.join(root, "2026-12-04", "book00-1.tsv.zst"), [r for r in rows if r[0] < t])
    shard(os.path.join(root, "2026-12-04", "book01-1.tsv.zst"), [r for r in rows if r[0] >= t])
    return root, bot, keep, t, tm


def test_keep_windows_and_done(tmp_path):
    root, bot, keep, t, tm = setup_dirs(str(tmp_path))
    os.makedirs(keep)
    K.run(root, bot, keep, 2, "2026-12-06")
    d = os.path.join(keep, "2026-12-04")
    got = sorted(os.listdir(d))
    assert got == [f"AAAUSDT-exit-{t + 600_000}.json", f"AAAUSDT-sig-{t}.json", f"AAAUSDT-touch-{tm}.json"]
    s = json.load(open(os.path.join(d, f"AAAUSDT-sig-{t}.json")))
    assert s["lo"] == t - 60_000 and s["hi"] == t + 60_000 and s["L"] == 99.0 and s["variant"] == "f190c"
    # first row = state in force at lo (the 100.2 quote of t − 70 s), the repeat at t − 10 s dropped, t + 61 s outside
    assert s["rows"] == [[t - 60_000, "100.2", "7", "100.3", "9"], [t + 1_000, "99.9", "7", "100.0", "9"], [t + 59_000, "99.8", "7", "99.9", "9"]]
    x = json.load(open(os.path.join(d, f"AAAUSDT-touch-{tm}.json")))
    assert x["lo"] == tm - 60_000 and x["hi"] == tm + 120_000 and [r[1] for r in x["rows"]] == ["99.5", "99.0"]
    assert os.path.exists(os.path.join(keep, "2026-12-04.done"))
    assert not os.path.exists(os.path.join(keep, "2026-12-05.done"))  # yesterday: not final


def test_not_final_day_and_idempotent(tmp_path):
    root, bot, keep, t, _ = setup_dirs(str(tmp_path))
    os.makedirs(keep)
    K.run(root, bot, keep, 2, "2026-12-05")  # 04.12 = yesterday: kept, not done
    assert not os.path.exists(os.path.join(keep, "2026-12-04.done"))
    f = os.path.join(keep, "2026-12-04", f"AAAUSDT-sig-{t}.json")
    m = os.path.getmtime(f)
    os.remove(os.path.join(root, "2026-12-04", "book00-1.tsv.zst"))  # a re-run must not re-read kept events
    K.run(root, bot, keep, 2, "2026-12-06")
    assert os.path.getmtime(f) == m and os.path.exists(os.path.join(keep, "2026-12-04.done"))


def test_today_untouched(tmp_path):
    root, bot, keep, _, _ = setup_dirs(str(tmp_path))
    os.makedirs(keep)
    K.run(root, bot, keep, 2, "2026-12-04")  # the event day is today: nothing read, nothing kept
    assert os.listdir(keep) == []


def test_prune_holds_day_without_keep(tmp_path):
    """prune_binance.py: a closed archived day is deleted only with <keep>/<day>.done; without it — held up to KEEP_WAIT_D days."""
    import datetime as dt
    root, fwd, keep = (tmp_path / x for x in ("root", "fwd", "keep"))
    today = dt.datetime.now(dt.timezone.utc).date()
    days = [(today - dt.timedelta(days=k)).isoformat() for k in (10, 3, 2)]
    for d in days:
        (root / d).mkdir(parents=True)
    (fwd / f"w-{today.isoformat()}" / "universe").mkdir(parents=True)
    (fwd / f"w-{today.isoformat()}" / "universe" / "symbols-crypto.txt").write_text("A\n")
    (fwd / f"w-{today.isoformat()}" / "n2" / "tree").mkdir(parents=True)
    keep.mkdir()
    (keep / f"{days[1]}.done").write_text("1 events\n")
    env = {**os.environ, "PRUNE_ROOT": str(root), "PRUNE_FWD": str(fwd), "PRUNE_KEEP": str(keep)}
    out = subprocess.run([sys.executable, os.path.join(os.path.dirname(K.__file__), "prune_binance.py"), "--go"], env=env, capture_output=True, text=True, check=True).stdout
    assert not (root / days[0]).exists() and "keep missing" in out  # 10 days old, no keep: disk guard deletes
    assert not (root / days[1]).exists()  # kept + done: deleted
    assert (root / days[2]).exists() and f"hold {root / days[2]}" in out  # no keep yet: held
