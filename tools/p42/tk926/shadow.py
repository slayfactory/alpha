#!/usr/bin/env python3
"""TK-926 task B (В-262): forward shadow tracking of the trades the overheated-coin skip removes. srv, daily, NOT part of p42-fwdbot.

  python3 shadow.py run [--day YYYY-MM-DD]     one daily pass (the default cut = today 00:00 UTC, i.e. all closed UTC days)
  python3 shadow.py status                     the latest pass and the В-262 rule state, one line

What a pass does (the running bot `p42-fwdbot` and its files under /data/tk855/ are only READ):
1. tree ROOT/tree/{aggtrades,klines}/<SYM>/ = links to the bot's tree files (/data/tk855/bot/tree) of the CLOSED UTC days < cut (the live day's growing
   collector .csv is not linked) + the non-day files (funding.csv);
2. under the shared engine lock /data/p42-engine.lock (the bot skips its 5-min cycle while it is held): `breakout convert` into ROOT/cache, then the same
   engine as the bot (the bot's binary from its unit Environment BOT_BIN, graph 0221, `--ftab @hot`, the bot's tick-store args, window T0 05.11) with two
   variants: k0n = K0N (f190 + night skip `fa=s0004 fo=hi fv=0.5 fu=1`) and k5n = K5N (= the bot's line f190c, `fa=h3n fo=hi fv=0.5 fu=1`);
3. closed trades (kind ≠ forced) → DB ROOT/tk926.sqlite: every K0N trade with its flags (h3 / s0004 / n60 / nc24 from `ftab-live.csv`), shadow = a K0N trade
   that K5N does not have (the skip removed it; TK-923 definition), in_rule = signal ≥ RULE_FROM; table shadow_run = the running counts of the В-262 rule
   and the gate: k5n trades vs the bot's own run/f190c trades closed before the cut (should be 0 differing).
Money = engine net × 5 (500 $ margin, lev 5, p = 3, simple P&L), as TK-906 / TK-923.

В-262 (fixed 07.12.2026 before any forward number): after ≥ 60 shadow trades — shadow Σ > 0 and shadow stop share ≤ unflagged stop share → switch to K0N;
shadow Σ < 0 and shadow stop share ≥ 1,5 × unflagged → keep K5N; otherwise keep the current base. Unflagged = the traded K5N trades of the same window.
"""
from __future__ import annotations

import csv
import datetime as dt
import fcntl
import glob
import hashlib
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import time
from fractions import Fraction

ROOT = os.environ.get("SHADOW_ROOT", "/data/tk926/shadow")
BOT = os.environ.get("SHADOW_BOT", "/data/tk855/bot")
FWD = "/data/p42-tk803"
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
LOCK = "/data/p42-engine.lock"
T0 = "2026-11-05"                    # the bot's window start (tk855_fwdbot.T0)
RULE_FROM = "2026-12-07"             # В-262: shadow trades count from this UTC day (signal time)
MIN_N, STOP_X = 60, 1.5              # В-262
USD = 5.0                            # engine net × 5 = $ at 500 $ margin, lev 5
BASE = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5"
VARIANTS = {"k0n": BASE + " fa=s0004 fo=hi fv=0.5 fu=1", "k5n": BASE + " fa=h3n fo=hi fv=0.5 fu=1"}
TICKS = ["--tick-store", "/data/p42-tk599/tick-store", "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5"]
DAYRE = re.compile(r"(\d{4}-\d{2}-\d{2})")
DAY = 86_400_000


def log(*a):
    print(dt.datetime.now(dt.timezone.utc).strftime("%F %T"), *a, flush=True)


def day_ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def utc_day(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m-%d")


# ------------------------------------------------------------------ pure parts (unit-tested)

def rule_state(sh_n, sh_sum, sh_stops, un_n, un_stops):
    """В-262 state from the running counts."""
    if sh_n < MIN_N:
        return f"collecting {sh_n} of {MIN_N}"
    sh_r = Fraction(sh_stops, sh_n)                      # exact shares: the 1,5 × boundary is not lost to float rounding
    un_r = Fraction(un_stops, un_n) if un_n else None
    if un_r is None:
        return "keep current base (no traded trades)"
    if sh_sum > 0 and sh_r <= un_r:
        return "switch to K0N (owner's word needed)"
    if sh_sum < 0 and sh_r >= Fraction(STOP_X) * un_r:
        return "keep K5N"
    return "keep current base"


def read_trades(path, t0_ms, cut_ms):
    """closed trades of a variant: kind ≠ forced and exit before the cut; times absolute ms."""
    out = []
    if not os.path.exists(path):
        return out
    for r in csv.DictReader(open(path)):
        if r["kind"] == "forced":
            continue
        x = dict(sym=r["sym"], sig_ms=t0_ms + int(r["sig_ms"]), entry_ms=t0_ms + int(r["entry_ms"]), exit_ms=t0_ms + int(r["exit_ms"]),
                 kind=r["kind"], net=float(r["net"]))
        if x["exit_ms"] < cut_ms:
            out.append(x)
    return out


def read_ftab(path, t0_ms):
    tab = {}
    if os.path.exists(path):
        for r in csv.DictReader(open(path)):
            tab[(r["sym"], t0_ms + int(r["sig_ms"]))] = r
    return tab


def num(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return float("nan")


def build(k0, k5, ftab, rule_from_ms):
    """rows for every K0N trade + the K5N trades K0N does not have (added). shadow = K0N trade not in K5N."""
    keys5 = {(x["sym"], x["sig_ms"]) for x in k5}
    keys0 = {(x["sym"], x["sig_ms"]) for x in k0}
    rows = []
    for x in k0:
        f = ftab.get((x["sym"], x["sig_ms"]), {})
        n60, nc24 = num(f.get("n60")), num(f.get("nc24"))
        rows.append(dict(x, usd=x["net"] * USD, entry_day=utc_day(x["entry_ms"]), h3=num(f.get("h3")), s0004=num(f.get("s0004")), n60=n60, nc24=nc24,
                         heat=n60 * 24 / nc24 if nc24 and nc24 == nc24 and nc24 > 0 else float("nan"),
                         in_k5n=int((x["sym"], x["sig_ms"]) in keys5), shadow=int((x["sym"], x["sig_ms"]) not in keys5),
                         in_rule=int(x["sig_ms"] >= rule_from_ms)))
    added = [x for x in k5 if (x["sym"], x["sig_ms"]) not in keys0]
    return rows, added


def totals(rows, k5, rule_from_ms):
    sh = [r for r in rows if r["shadow"] and r["in_rule"]]
    un = [x for x in k5 if x["sig_ms"] >= rule_from_ms]
    t = dict(shadow_n=len(sh), shadow_sum=sum(r["usd"] for r in sh), shadow_stops=sum(r["kind"] == "stop" for r in sh),
             unflag_n=len(un), unflag_sum=sum(x["net"] * USD for x in un), unflag_stops=sum(x["kind"] == "stop" for x in un),
             shadow_h3_not1=sum(1 for r in sh if r["h3"] != 1))
    t["shadow_stop_share"] = t["shadow_stops"] / t["shadow_n"] if t["shadow_n"] else None
    t["unflag_stop_share"] = t["unflag_stops"] / t["unflag_n"] if t["unflag_n"] else None
    t["state"] = rule_state(t["shadow_n"], t["shadow_sum"], t["shadow_stops"], t["unflag_n"], t["unflag_stops"])
    return t


SCHEMA = """
CREATE TABLE IF NOT EXISTS shadow_trade (run_day TEXT, sym TEXT, sig_ms INTEGER, entry_ms INTEGER, exit_ms INTEGER, entry_day TEXT, kind TEXT, net REAL, usd REAL,
  h3 REAL, s0004 REAL, n60 REAL, nc24 REAL, heat REAL, in_k5n INTEGER, shadow INTEGER, in_rule INTEGER, PRIMARY KEY (run_day, sym, sig_ms));
CREATE TABLE IF NOT EXISTS shadow_run (run_day TEXT PRIMARY KEY, cut_ms INTEGER, bin TEXT, bin_md5 TEXT, k0n_n INTEGER, k5n_n INTEGER, added_n INTEGER,
  gate_bot_n INTEGER, gate_bot_diff INTEGER, shadow_n INTEGER, shadow_sum REAL, shadow_stops INTEGER, shadow_stop_share REAL, shadow_h3_not1 INTEGER,
  unflag_n INTEGER, unflag_sum REAL, unflag_stops INTEGER, unflag_stop_share REAL, state TEXT, created TEXT);
CREATE VIEW IF NOT EXISTS shadow_latest AS SELECT * FROM shadow_trade WHERE run_day = (SELECT max(run_day) FROM shadow_run);
"""
TCOLS = ["run_day", "sym", "sig_ms", "entry_ms", "exit_ms", "entry_day", "kind", "net", "usd", "h3", "s0004", "n60", "nc24", "heat", "in_k5n", "shadow", "in_rule"]
RCOLS = ["run_day", "cut_ms", "bin", "bin_md5", "k0n_n", "k5n_n", "added_n", "gate_bot_n", "gate_bot_diff", "shadow_n", "shadow_sum", "shadow_stops",
         "shadow_stop_share", "shadow_h3_not1", "unflag_n", "unflag_sum", "unflag_stops", "unflag_stop_share", "state", "created"]


def nan_none(v):
    return None if isinstance(v, float) and v != v else v


def store(db, run_day, rows, run):
    """one pass → the DB; a re-run of the same day replaces that day's rows (idempotent)."""
    con = sqlite3.connect(db)
    con.executescript(SCHEMA)
    with con:
        con.execute("DELETE FROM shadow_trade WHERE run_day = ?", (run_day,))
        con.executemany(f"INSERT INTO shadow_trade VALUES ({','.join('?' * len(TCOLS))})",
                        [[run_day] + [nan_none(r[c]) for c in TCOLS[1:]] for r in rows])
        con.execute(f"INSERT OR REPLACE INTO shadow_run VALUES ({','.join('?' * len(RCOLS))})", [nan_none(run.get(c)) for c in RCOLS])
    con.close()


def gate_bot(k5, bot_trades):
    """k5n trades vs the bot's f190c trades closed before the same cut: (n bot, n differing keys or values)."""
    a = {(x["sym"], x["sig_ms"]): (x["exit_ms"], x["kind"], round(x["net"], 6)) for x in k5}
    b = {(x["sym"], x["sig_ms"]): (x["exit_ms"], x["kind"], round(x["net"], 6)) for x in bot_trades}
    return len(b), sum(1 for k in set(a) | set(b) if a.get(k) != b.get(k))


# ------------------------------------------------------------------ srv parts

def bot_bin():
    r = subprocess.run(["systemctl", "show", "-p", "Environment", "p42-fwdbot"], capture_output=True, text=True)
    m = re.search(r"BOT_BIN=(\S+)", r.stdout)
    return os.environ.get("SHADOW_BIN") or (m.group(1) if m else "/data/tk855/bin/alpha-live.417ab984")


def universe():
    for w in sorted(glob.glob(FWD + "/w-*"), reverse=True):
        u = os.path.join(w, "universe", "symbols-crypto.txt")
        if os.path.exists(u) and os.path.isdir(os.path.join(w, "n2", "tree")):
            return open(u).read().strip().split(",")
    raise SystemExit("no forward universe")


def link_tree(cut_day):
    """ROOT/tree = links to the bot's tree files of days < cut_day (+ non-day files). Rebuilt every pass."""
    dst = os.path.join(ROOT, "tree")
    shutil.rmtree(dst, ignore_errors=True)
    n = 0
    for kind in ("aggtrades", "klines"):
        for sd in sorted(glob.glob(os.path.join(BOT, "tree", kind, "*"))):
            if not os.path.isdir(sd):
                continue
            od = os.path.join(dst, kind, os.path.basename(sd))
            os.makedirs(od, exist_ok=True)
            for f in os.listdir(sd):
                m = DAYRE.search(f)
                if m and m.group(1) >= cut_day:
                    continue
                os.symlink(os.path.realpath(os.path.join(sd, f)), os.path.join(od, f))
                n += 1
    return n


def other_engine():
    r = subprocess.run(["pgrep", "-af", "breakout tick"], capture_output=True, text=True)
    return [ln for ln in r.stdout.splitlines() if "/data/tk855/bot/" not in ln and "pgrep" not in ln]


def md5(p):
    h = hashlib.md5()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 22), b""):
            h.update(b)
    return h.hexdigest()


def run(cut_day):
    t = time.time()
    os.makedirs(ROOT, exist_ok=True)
    cut_ms, t0_ms = day_ms(cut_day), day_ms(T0)
    bn = bot_bin()
    syms = universe()
    n = link_tree(cut_day)
    log(f"cut {cut_day}: tree {n} links, {len(syms)} coins, bin {bn}")
    with open(os.path.join(ROOT, "variants.txt"), "w") as f:
        f.write("".join(f"{k} {v}\n" for k, v in VARIANTS.items()))
    env = dict(os.environ, P42_T0=T0, P42_SIDES="short")
    out = os.path.join(ROOT, "run.new")
    with open(LOCK, "a") as lk:
        for _ in range(180):                  # ≤ 30 min for the lock (the bot holds it ~1 min per 5-min cycle)
            try:
                fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
                break
            except BlockingIOError:
                time.sleep(10)
        else:
            raise SystemExit("engine lock busy > 30 min")
        if other_engine():
            raise SystemExit("another breakout tick runs: one engine at a time")
        subprocess.run([bn, "breakout", "convert", "--src", f"{ROOT}/tree/klines", "--out", f"{ROOT}/cache", "--threads", "4"], check=True, env=env,
                       stdout=open(f"{ROOT}/convert.log", "w"), stderr=subprocess.STDOUT)
        shutil.rmtree(out, ignore_errors=True)
        subprocess.run([bn, "breakout", "tick", "--cache", f"{ROOT}/cache", "--trades", f"{ROOT}/tree/aggtrades", "--variants", f"{ROOT}/variants.txt",
                        "--out", out, "--symbols", ",".join(syms), "--threads", "4", "--cap-gb", "6", "--graph", GRAPH, "--ftab", "@hot"] + TICKS,
                       check=True, env=env, stdout=open(f"{ROOT}/run.log", "w"), stderr=subprocess.STDOUT)
        bot_tr = read_trades(os.path.join(BOT, "run", "f190c", "short-trades.csv"), t0_ms, cut_ms)   # read while the bot cannot swap its run dir
    shutil.rmtree(os.path.join(ROOT, "run"), ignore_errors=True)
    os.rename(out, os.path.join(ROOT, "run"))
    k0 = read_trades(f"{ROOT}/run/k0n/short-trades.csv", t0_ms, cut_ms)
    k5 = read_trades(f"{ROOT}/run/k5n/short-trades.csv", t0_ms, cut_ms)
    ftab = read_ftab(f"{ROOT}/run/ftab-live.csv", t0_ms)
    rows, added = build(k0, k5, ftab, day_ms(RULE_FROM))
    gn, gd = gate_bot(k5, bot_tr)
    tot = totals(rows, k5, day_ms(RULE_FROM))
    run_day = utc_day(cut_ms - DAY)
    rec = dict(tot, run_day=run_day, cut_ms=cut_ms, bin=bn, bin_md5=md5(bn), k0n_n=len(k0), k5n_n=len(k5), added_n=len(added), gate_bot_n=gn, gate_bot_diff=gd,
               created=dt.datetime.now(dt.timezone.utc).strftime("%F %T"))
    store(os.path.join(ROOT, "tk926.sqlite"), run_day, rows, rec)
    log(json.dumps({k: rec[k] for k in RCOLS if k not in ("bin",)}, ensure_ascii=False))
    log(f"done ({time.time() - t:.0f} s)")
    if gd:
        log(f"WARN gate: k5n differs from the bot's f190c in {gd} trades (bot {gn})")


def status():
    con = sqlite3.connect(os.path.join(ROOT, "tk926.sqlite"))
    r = con.execute(f"SELECT {','.join(RCOLS)} FROM shadow_run ORDER BY run_day DESC LIMIT 1").fetchone()
    if not r:
        print("no pass yet")
        return
    d = dict(zip(RCOLS, r))
    sh = f"{d['shadow_stop_share'] * 100:.1f} %" if d["shadow_stop_share"] is not None else "–"
    un = f"{d['unflag_stop_share'] * 100:.1f} %" if d["unflag_stop_share"] is not None else "–"
    print(f"{d['run_day']}: shadow {d['shadow_n']} tr Σ {d['shadow_sum']:+.1f} $ stops {d['shadow_stops']} ({sh}); traded K5N {d['unflag_n']} tr Σ {d['unflag_sum']:+.1f} $ "
          f"stops {d['unflag_stops']} ({un}); state: {d['state']}; gate vs bot {d['gate_bot_diff']} of {d['gate_bot_n']}; added {d['added_n']}")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else "status"
    if cmd == "run":
        d = sys.argv[sys.argv.index("--day") + 1] if "--day" in sys.argv else dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d")
        run(d)
    else:
        status()
