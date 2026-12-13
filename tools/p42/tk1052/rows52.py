#!/usr/bin/env python3
"""TK-1052 (PS no-burst exit protocol v2) R1: the label-blind row builder. Reads only the setup pool (sym, sig, entry ms, entry price) and the tick store; never joins a pnl / class.
Reuses `tools/p42/tk1044/probe_tape.py` (pinned at 9edfb0d27): `tape_scores`, `bt_first` (BURST(t), counts by print index <= the print: causal), `load_prints`, `cmd_scores` (with the forward span set to 121 s).

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1024/code:/data/tk1052/code /data/tk592/venv/bin/python rows52.py pool   <out dir>              -> rows_in.csv (the 626 setups of the base pool)
       ... rows52.py scores <out dir>                                                                    -> scores_tape.csv + prints.npz  ((D - 70 s, D + 121 s] per setup)
       ... rows52.py flags  <out dir> <cuts52.json>                                                      -> flags52.csv, xe52.csv (the P42_XE rows), cells_a.txt, cells_b.txt, R1 counts, sha256 (gate G2)

Definitions (protocol section 6; every count is of prints, taker side from the tick store):
  BURST(t) as TK-1044. t*_q = the first taker-sell print t in (D, D + 120 s] with BURST(t) >= cut_q, +inf if none; NB(N, q) = [t*_q > D + N]  (a burst at a print <= D + N counts: the exit moment is D + N).
  t*post_q30 = the first taker-sell print t in (D + 10 s, D + 120 s] with BURST(t) >= cut_q30; NBpost(N) = [t*post > D + N].
  TW(N) = [the last print <= D + N is at or above the entry fill price]  (the short is not in profit at D + N; prints <= D + N only: the state is causal, registration clarification).
  A setup whose tape span is not readable (tape_ok / fwd_ok = 0) gets NB = NBpost = TW = 0 (no exit row: unknown is never an exit), counted in the R1 print.
"""
import csv
import hashlib
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
for _p in (os.path.join(HERE, "..", "tk1044"), HERE):
    if os.path.isdir(_p):
        sys.path.insert(0, _p)
import probe_tape as PT  # noqa: E402

NS = (30, 60, 120)
QS = (20, 30, 40)
FWD_MS = 121_000                 # the forward span of the scores (covers N = 120 plus a 1-s margin)
W_MAX = 120_000                  # the longest exit moment
POST_LO = 10_000                 # PMpost: the strict window starts at D + 10 s
BASE = "x_e25_cn tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1"
EMPTY_XX, EMPTY_XBE = 900, 901


def cell_table():
    """[(name, engine key, P42_XE cell id, family, N, q)]: the 29 lines minus the 3 controls and 2 xp lines (added in cell_lines)."""
    T = []
    for i, n in enumerate(NS):
        T.append((f"p0_n{n}", "xx", 1 + i, "P0", n, None))
        T.append((f"p0b_n{n}", "xbe", 4 + i, "P0b", n, None))
    for qi, q in enumerate(QS):
        for i, n in enumerate(NS):
            T.append((f"pm_q{q}_n{n}", "xx", 11 + 3 * qi + i, "PM", n, q))
    for i, n in enumerate(NS):
        T.append((f"pmp_q30_n{n}", "xx", 21 + i, "PMpost", n, 30))
        T.append((f"pb_q30_n{n}", "xbe", 31 + i, "PB", n, 30))
        T.append((f"tw_n{n}", "xx", 41 + i, "TW", n, None))
    return T


def cell_lines():
    """(batch A lines, batch B lines): A = controls + P0 / P0b (the realized price at D + N first), B = controls + the tape cells + the xp = 2 pair."""
    T = cell_table()
    ctrl = [BASE, f"g0_empty {BASE.split(' ', 1)[1]} xx={EMPTY_XX}", f"g0_emptyb {BASE.split(' ', 1)[1]} xbe={EMPTY_XBE}"]
    body = BASE.split(" ", 1)[1]
    ln = lambda t: f"{t[0]} {body} {t[1]}={t[2]}"  # noqa: E731
    a = ctrl + [ln(t) for t in T if t[3] in ("P0", "P0b")]
    h1 = next(t for t in T if t[0] == "pm_q30_n60")
    b = ctrl[:2] + [ln(t) for t in T if t[3] not in ("P0", "P0b")] + [f"base_xp2 {body} xp=2", f"{h1[0]}_xp2 {body} {h1[1]}={h1[2]} xp=2"]
    return a, b


def first_burst(ts, D, cut, lo_ms=0):
    """t* = the first taker-sell print t in (D + lo_ms, D + 120 s] with BURST(t) >= cut (None if none); ts = sorted taker-sell print times covering (D - 70 s, D + 120 s]."""
    return PT.bt_first(ts, D + lo_ms, cut, W_MAX - lo_ms)


def is_nb(t1, D, n_ms):
    """NB(N): no burst at a print <= D + N (a burst AT D + N counts: the exit moment is D + N)."""
    return int(t1 is None or t1 > D + n_ms)


def state_px(t, p, at):
    """the last print price <= `at` (e8 int) or None."""
    e = int(np.searchsorted(t, at, "right"))
    return int(p[e - 1]) if e > 0 else None


def load_prints(path):
    """prints.npz -> {id: (t, p, b)}; the arrays are read once (probe_tape.load_prints re-reads the whole archive per row: minutes)."""
    z = np.load(path)
    ids, off, t, p, b = list(z["ids"]), z["off"], z["t"], z["p"], z["b"]
    return {i: (t[off[k]:off[k + 1]], p[off[k]:off[k + 1]], b[off[k]:off[k + 1]]) for k, i in enumerate(ids)}


def read_pool(path):
    R = list(csv.DictReader(open(path)))
    for r in R:
        for k in ("sig", "ent", "ext", "ent_px"):
            r[k] = int(r[k])
    return R


def cmd_pool(out):
    import rows45 as W
    R = W.light_rows("/data/tk1024/run", "x_e25_cn", fc_only=False)
    os.makedirs(out, exist_ok=True)
    keys = ["id", "sym", "sig", "ent", "mo", "w", "fc", "ent_px", "ext"]
    with open(f"{out}/rows_in.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(keys)
        for r in R:
            w.writerow([f"{r['sym']}_{r['sig']}", r["sym"], r["sig"], r["ent"], r["mo"], r["w"], r["fc"], r["ent_px"], r["ext"]])
    ids = [f"{r['sym']}_{r['sig']}" for r in R]
    assert len(set(ids)) == len(ids), "duplicate setup ids"
    print("pool", len(R), "first-come", sum(r["fc"] for r in R))


def cmd_scores(out):
    PT.POST_MS = FWD_MS
    PT.cmd_scores(f"{out}/rows_in.csv", out)


def cmd_flags(out, cuts_path):
    R = read_pool(f"{out}/rows_in.csv")
    cuts = json.load(open(cuts_path))
    cut = {q: cuts[f"q{q}"]["cut"] for q in QS}
    P = load_prints(f"{out}/prints.npz")
    sc = {r["id"]: r for r in csv.DictReader(open(f"{out}/scores_tape.csv"))}
    rows = []
    for r in R:
        i, D = r["id"], r["sig"]
        o = dict(id=i, sym=r["sym"], sig=D, mo=r["mo"], fc=r["fc"], ent=r["ent"], ent_px=r["ent_px"], ok=0, burst_D="", high_D=0)
        for q in QS:
            o[f"t_q{q}"] = ""
        o["tpost_q30"] = ""
        for n in NS:
            for q in QS:
                o[f"nb_q{q}_n{n}"] = 0
            o[f"nbp_n{n}"] = 0
            o[f"tw_n{n}"] = 0
            o[f"px_n{n}"] = ""
        ok = i in P and sc[i]["tape_ok"] == "1" and sc[i]["fwd_ok"] == "1"
        if ok:
            t, p, b = P[i]
            ts = t[~b]
            o["ok"] = 1
            o["burst_D"] = sc[i]["burst"]
            o["high_D"] = int(float(sc[i]["burst"]) >= cut[30])
            for q in QS:
                t1 = first_burst(ts, D, cut[q])
                o[f"t_q{q}"] = "" if t1 is None else t1
                for n in NS:
                    o[f"nb_q{q}_n{n}"] = is_nb(t1, D, 1000 * n)
            tp = first_burst(ts, D, cut[30], POST_LO)
            o["tpost_q30"] = "" if tp is None else tp
            for n in NS:
                o[f"nbp_n{n}"] = is_nb(tp, D, 1000 * n)
                px = state_px(t, p, D + 1000 * n)
                if px is not None:
                    o[f"px_n{n}"] = px
                    o[f"tw_n{n}"] = int(px >= r["ent_px"])
        rows.append(o)
    keys = list(rows[0])
    with open(f"{out}/flags52.csv", "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(rows)
    T = cell_table()
    xe = []
    for o in rows:
        D = o["sig"]
        for name, key, cid, fam, n, q in T:
            if fam in ("P0", "P0b"):
                on = 1
            elif fam == "PM":
                on = o[f"nb_q{q}_n{n}"]
            elif fam == "PMpost":
                on = o[f"nbp_n{n}"]
            elif fam == "PB":
                on = o[f"nb_q{q}_n{n}"]
            else:
                on = o[f"tw_n{n}"]
            if on:
                xe.append((cid, o["sym"], D, D + 1000 * n))
    with open(f"{out}/xe52.csv", "w", newline="\n") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for e in xe:
            f.write(",".join(str(x) for x in e) + "\n")
    a, b = cell_lines()
    open(f"{out}/cells_a.txt", "w", newline="\n").write("\n".join(a) + "\n")
    open(f"{out}/cells_b.txt", "w", newline="\n").write("\n".join(b) + "\n")
    print("R1 counts (rows per cell, by year of the setup; setups with an unreadable tape: %d of %d)" % (sum(1 for o in rows if not o["ok"]), len(rows)))
    for name, key, cid, fam, n, q in T:
        c25 = sum(1 for e in xe if e[0] == cid and PT.month_of(e[2])[:4] == "2025")
        c26 = sum(1 for e in xe if e[0] == cid and PT.month_of(e[2])[:4] == "2026")
        print(f"  {name:12s} cell {cid:3d} {key:3s} N {n:3d} rows 2025 {c25:3d} 2026 {c26:3d} all {c25 + c26}")
    for fn in ("xe52.csv", "flags52.csv", "cells_a.txt", "cells_b.txt"):
        print("sha256", fn, hashlib.sha256(open(f"{out}/{fn}", "rb").read()).hexdigest())


if __name__ == "__main__":
    m = sys.argv[1]
    if m == "pool":
        cmd_pool(sys.argv[2])
    elif m == "scores":
        cmd_scores(sys.argv[2])
    elif m == "flags":
        cmd_flags(sys.argv[2], sys.argv[3])
