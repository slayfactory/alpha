#!/usr/bin/env python3
"""TK-962: forward shadow line «K5N + entry zone e 0,25» beside the paper bot (prereg in the Chronicle, kb/task/TK-962.md). srv, daily.

  python3 shadow962.py run [--day YYYY-MM-DD]     one pass (default cut = today 00:00 UTC = all closed UTC days)
  python3 shadow962.py status                     gate + per month: bot (K5N e 0,30) vs shadow (K5N e 0,25), the owner key metrics (08.12)

The bot `p42-fwdbot` and its files under /data/tk855/ are only READ (never touched). A pass = the TK-926 shadow plumbing (tools/p42/tk926/shadow.py: tree of
the bot's closed UTC days, shared engine lock, the bot's binary + graph + `--ftab @hot` + tick-store args, window T0 05.11) with two variants of one engine run:
  g30 = K5N, e 0,30 (the bot's f190c; the GATE: its closed trades must equal the bot's own run/f190c trades, 0 differing),
  s25 = K5N, e 0,25 (the shadow line).
K5N = `fa=h3n` = overheated skip OR the night skip 00–04 GMT+4 (ftab.rs: «the line K5 + N in one filter»): «K5N + e 0,25 + night skip» is the SAME variant
as «K5N + e 0,25» — one shadow line. Counted: signal ≥ 25.11.2026 00:00 UTC (the bot's forward start LO). Money = engine net × 5 (500 $ margin, lev 5, p = 3, simple P&L).
"""
from __future__ import annotations

import datetime as dt
import fcntl
import importlib.util
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import time

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("shadow926", os.path.join(HERE, "..", "tk926", "shadow.py"))
s926 = importlib.util.module_from_spec(_spec)         # TK-926 plumbing: tree links, engine lock, trade reading, gate (loaded by path: both files are «shadow.py»)
_spec.loader.exec_module(s926)

ROOT = os.environ.get("TK962_ROOT", "/data/tk962/shadow")
BOT = os.environ.get("TK962_BOT", "/data/tk855/bot")
T0 = s926.T0                          # engine window start (the bot's)
LO = "2026-11-25"                     # bot forward start; counted = signal >= LO 00:00 UTC
USD = s926.USD
DAY = s926.DAY
BASE30 = s926.BASE                    # e=0.3
BASE25 = BASE30.replace("e=0.3 ", "e=0.25 ")
K5N = " fa=h3n fo=hi fv=0.5 fu=1"
VARIANTS = {"g30": BASE30 + K5N, "s25": BASE25 + K5N}


def log(*a):
    s926.log(*a)


# ------------------------------------------------------------------ pure parts (unit-tested)

def klass(kind, usd):
    """win = P&L > 0; stop = a stop-out; every other loss = small minus."""
    return "win" if usd > 0 else "stop" if kind == "stop" else "small"


def stretches(tr, lo, hi):
    """tr: [(exit_ms, usd)] -> the stretches [(a, b)] without a new P&L high over [lo, hi] (the line starts at 0 at lo)."""
    cum = peak = 0.0
    last, iv = lo, []
    for t, p in sorted(tr):
        cum += p
        if cum > peak + 1e-9:
            iv.append((last, t))
            peak, last = cum, t
    iv.append((last, hi))
    return iv


def metrics(tr, iv, lo, hi):
    """owner key metrics (08.12) over [lo, hi): tr = [(exit_ms, usd, kind)] inside it; iv = the stretches of the whole line (clipped here)."""
    tr = sorted(tr)
    gap = max([(min(b, hi) - max(a, lo)) / DAY for a, b in iv if min(b, hi) > max(a, lo)] or [0.0])
    cls = [klass(k, p) for _, p, k in tr]
    wins = [p for (_, p, _), c in zip(tr, cls) if c == "win"]
    mins = [p for (_, p, _), c in zip(tr, cls) if c != "win"]
    st = [p for (_, p, _), c in zip(tr, cls) if c == "stop"]
    sm = [p for (_, p, _), c in zip(tr, cls) if c == "small"]
    nd = max(1, round((hi - lo) / DAY))
    dp = np.zeros(nd)
    for t, p, _ in tr:
        dp[min(nd - 1, max(0, int((t - lo) // DAY)))] += p
    sd = dp.std(ddof=1) if nd > 1 else 0.0
    sh = float(dp.mean() / sd * np.sqrt(365)) if sd > 0 else 0.0
    ss = ms = cs = cm = 0
    for c in cls:
        cs = cs + 1 if c == "stop" else 0
        cm = cm + 1 if c != "win" else 0
        ss, ms = max(ss, cs), max(ms, cm)
    rr = float(np.mean(wins) / abs(np.mean(mins))) if wins and mins and np.mean(mins) != 0 else float("nan")
    return dict(n=len(tr), gap=gap, wr=100 * len(wins) / len(tr) if tr else 0.0, sh=sh, ss=ss, ms=ms, mn=len(mins), sn=len(st), st=sum(st),
                smn=len(sm), sm=sum(sm), wn=len(wins), w=sum(wins), tot=sum(p for _, p, _ in tr), rr=rr)


def month_bounds(lo, hi):
    """[(label, a_ms, b_ms)] calendar months (UTC) cut to [lo, hi)."""
    out = []
    d = dt.datetime.fromtimestamp(lo / 1000, dt.timezone.utc).replace(day=1, hour=0, minute=0, second=0, microsecond=0)
    while int(d.timestamp() * 1000) < hi:
        n = (d.replace(day=28) + dt.timedelta(days=4)).replace(day=1)
        a, b = int(d.timestamp() * 1000), int(n.timestamp() * 1000)
        out.append((d.strftime("%Y-%m"), max(a, lo), min(b, hi)))
        d = n
    return out


def line_rows(trades, lo, hi):
    """trades of one line = [dict(sig_ms, exit_ms, usd, kind)] -> counted (signal >= lo, exit < hi) as [(exit_ms, usd, kind)]."""
    return [(x["exit_ms"], x["usd"], x["kind"]) for x in trades if x["sig_ms"] >= lo and x["exit_ms"] < hi]


def report(lines, lo, hi):
    """lines = {name: trades}; (month | total, line, metrics) rows."""
    out = []
    for name, trades in lines.items():
        tr = line_rows(trades, lo, hi)
        iv = stretches([(t, p) for t, p, _ in tr], lo, hi)
        for lab, a, b in month_bounds(lo, hi) + [("total", lo, hi)]:
            out.append((lab, name, metrics([x for x in tr if a <= x[0] < b], iv, a, b)))
    return sorted(out, key=lambda r: (r[0] == "total", r[0], r[1] != "bot"))


def fmt(rows):
    h = ("| month | line | trades | перехай d | WR % | Sharpe | max stops in a row | max minuses in a row | minuses n | stops n · $ | small minuses n · $ | R:R | Σ $ |\n"
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
    return h + "\n".join(f"| {lab} | {name} | {m['n']} | {m['gap']:.1f} | {m['wr']:.0f} | {m['sh']:.2f} | {m['ss']} | {m['ms']} | {m['mn']} | {m['sn']} · {m['st']:+.1f} | "
                         f"{m['smn']} · {m['sm']:+.1f} | {m['rr']:.2f} | {m['tot']:+.1f} |" for lab, name, m in rows)


SCHEMA = """
CREATE TABLE IF NOT EXISTS trade (run_day TEXT, line TEXT, sym TEXT, sig_ms INTEGER, entry_ms INTEGER, exit_ms INTEGER, kind TEXT, net REAL, usd REAL,
  PRIMARY KEY (run_day, line, sym, sig_ms));
CREATE TABLE IF NOT EXISTS run (run_day TEXT PRIMARY KEY, cut_ms INTEGER, bin TEXT, bin_md5 TEXT, g30_n INTEGER, s25_n INTEGER, gate_bot_n INTEGER,
  gate_bot_diff INTEGER, only_bot INTEGER, only_shadow INTEGER, created TEXT);
"""
RCOLS = ("run_day", "cut_ms", "bin", "bin_md5", "g30_n", "s25_n", "gate_bot_n", "gate_bot_diff", "only_bot", "only_shadow", "created")


def store(db, run_day, lines, run_rec):
    """one pass -> the DB; a re-run of the same day replaces that day's rows (idempotent)."""
    con = sqlite3.connect(db)
    con.executescript(SCHEMA)
    with con:
        con.execute("DELETE FROM trade WHERE run_day = ?", (run_day,))
        for name, trades in lines.items():
            con.executemany("INSERT INTO trade VALUES (?,?,?,?,?,?,?,?,?)",
                            [(run_day, name, x["sym"], x["sig_ms"], x["entry_ms"], x["exit_ms"], x["kind"], x["net"], x["usd"]) for x in trades])
        con.execute(f"INSERT OR REPLACE INTO run VALUES ({','.join('?' * len(RCOLS))})", [run_rec[c] for c in RCOLS])
    con.close()


def with_usd(tr):
    return [dict(x, usd=x["net"] * USD) for x in tr]


def overlap(bot, shadow):
    """trades only in the bot's line / only in the shadow line (key coin + signal ms)."""
    kb, ks = {(x["sym"], x["sig_ms"]) for x in bot}, {(x["sym"], x["sig_ms"]) for x in shadow}
    return len(kb - ks), len(ks - kb)


# ------------------------------------------------------------------ srv parts

def run(cut_day):
    t = time.time()
    s926.ROOT = ROOT                      # the TK-926 helpers read the module-level ROOT
    os.makedirs(ROOT, exist_ok=True)
    cut_ms, t0_ms = s926.day_ms(cut_day), s926.day_ms(T0)
    bn, syms = s926.bot_bin(), s926.universe()
    n = s926.link_tree(cut_day)
    log(f"cut {cut_day}: tree {n} links, {len(syms)} coins, bin {bn}")
    with open(os.path.join(ROOT, "variants.txt"), "w") as f:
        f.write("".join(f"{k} {v}\n" for k, v in VARIANTS.items()))
    env = dict(os.environ, P42_T0=T0, P42_SIDES="short")
    out = os.path.join(ROOT, "run.new")
    with open(s926.LOCK, "a") as lk:
        for _ in range(180):              # <= 30 min for the lock (the bot holds it ~1 min per 5-min cycle)
            try:
                fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except BlockingIOError:
                time.sleep(10)
        else:
            raise SystemExit("engine lock busy > 30 min")
        if s926.other_engine():
            raise SystemExit("another breakout tick runs: one engine at a time")
        subprocess.run([bn, "breakout", "convert", "--src", f"{ROOT}/tree/klines", "--out", f"{ROOT}/cache", "--threads", "1"], check=True, env=env,
                       stdout=open(f"{ROOT}/convert.log", "w"), stderr=subprocess.STDOUT)
        shutil.rmtree(out, ignore_errors=True)
        subprocess.run([bn, "breakout", "tick", "--cache", f"{ROOT}/cache", "--trades", f"{ROOT}/tree/aggtrades", "--variants", f"{ROOT}/variants.txt",
                        "--out", out, "--symbols", ",".join(syms), "--threads", "1", "--cap-gb", "6", "--graph", s926.GRAPH, "--ftab", "@hot"] + s926.TICKS,
                       check=True, env=env, stdout=open(f"{ROOT}/run.log", "w"), stderr=subprocess.STDOUT)
        bot_tr = s926.read_trades(os.path.join(BOT, "run", "f190c", "short-trades.csv"), t0_ms, cut_ms)   # read under the lock (the bot cannot swap its run dir)
    shutil.rmtree(os.path.join(ROOT, "run"), ignore_errors=True)
    os.rename(out, os.path.join(ROOT, "run"))
    g30 = s926.read_trades(f"{ROOT}/run/g30/short-trades.csv", t0_ms, cut_ms)
    s25 = s926.read_trades(f"{ROOT}/run/s25/short-trades.csv", t0_ms, cut_ms)
    gn, gd = s926.gate_bot(g30, bot_tr)
    lines = {"bot": with_usd(g30), "shadow": with_usd(s25)}
    ob, os_ = overlap(lines["bot"], lines["shadow"])
    run_day = s926.utc_day(cut_ms - DAY)
    rec = dict(run_day=run_day, cut_ms=cut_ms, bin=bn, bin_md5=s926.md5(bn), g30_n=len(g30), s25_n=len(s25), gate_bot_n=gn, gate_bot_diff=gd, only_bot=ob,
               only_shadow=os_, created=dt.datetime.now(dt.timezone.utc).strftime("%F %T"))
    store(os.path.join(ROOT, "tk962.sqlite"), run_day, lines, rec)
    log(json.dumps({k: v for k, v in rec.items() if k != "bin"}, ensure_ascii=False))
    log(f"done ({time.time() - t:.0f} s)")
    if gd:
        log(f"FAIL gate: e 0,30 shadow differs from the bot's f190c in {gd} trades (bot {gn})")
        raise SystemExit(3)


def status(db=None):
    con = sqlite3.connect(db or os.path.join(ROOT, "tk962.sqlite"))
    r = con.execute("SELECT run_day, cut_ms, g30_n, s25_n, gate_bot_n, gate_bot_diff, only_bot, only_shadow, bin_md5 FROM run ORDER BY run_day DESC LIMIT 1").fetchone()
    if not r:
        print("no pass yet")
        return
    day, cut_ms, gn, sn, bn, bd, ob, os_, md = r
    print(f"{day}: GATE e 0,30 vs bot f190c: {bd} of {bn} differ ({'PASS' if bd == 0 else 'FAIL'}); bot {gn} / shadow {sn} trades since T0; "
          f"keys (coin + signal ms) only in bot {ob} / only in shadow {os_} (e moves the signal time: informational); bin {md[:8]}")
    lines = {}
    for name in ("bot", "shadow"):
        rows = con.execute("SELECT sym, sig_ms, entry_ms, exit_ms, kind, net, usd FROM trade WHERE run_day = ? AND line = ?", (day, name)).fetchall()
        lines[name] = [dict(zip(("sym", "sig_ms", "entry_ms", "exit_ms", "kind", "net", "usd"), x)) for x in rows]
    lo = s926.day_ms(LO)
    print(f"\nsignal >= {LO} 00:00 UTC, months by exit (UTC); bot = K5N e 0,30, shadow = K5N e 0,25 (night skip is inside K5N); $ = 500 $ margin, lev 5, simple; "
          f"перехай = longest days without a new P&L high (line starts 0 at {LO}); Sharpe = daily P&L, sqrt(365); R:R = mean win / |mean minus|:\n")
    print(fmt(report(lines, lo, cut_ms)))


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "status"
    if cmd == "run":
        d = sys.argv[sys.argv.index("--day") + 1] if "--day" in sys.argv else dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d")
        run(d)
    else:
        status()
