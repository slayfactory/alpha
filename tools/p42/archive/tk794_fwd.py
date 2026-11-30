#!/usr/bin/env python3
"""TK-794: наблюдение за замороженной R2 (L-567) на сутках после 24.11 (окно n2). Только srv, stdlib. Наблюдение, мало суток — вердикта нет.

  python3 tk794_fwd.py run <бинарь> <каталог> [T0]       # base и r2 одним вызовом `breakout tick --graph`, окно n2 (дерево /data/p42-tk794/n2)
  python3 tk794_fwd.py report <каталог> <первые сутки> <последние сутки> [<sqlite>]   # по суткам: N, Σ $, Σ накопленная, просадка до этих суток; итог за окно

Ключи R2 — ровно из L-567 / TK-793 (`tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240`), база — граф 0221 без ключей.
Сутки входа — T0 + entry_ms // сутки; сделки только с суток [первые; последние]. Σ $ = Σ net (после комиссий и фандинга); просадка суточного ряда — `tk684_metrics` (маржа 250 $),
по сделкам — по порядку времени входа."""
from __future__ import annotations

import csv
import datetime
import math
import os
import sqlite3
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))
import tk684_metrics as M  # noqa: E402

D = datetime.date
DAY_MS = 86_400_000
ROOT = "/data/p42-tk794"
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
VARIANTS = [
    ("base", ""),
    ("r2", "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"),
]


def cmd_run(binp, out, t0="2026-11-05"):
    os.makedirs(out, exist_ok=True)
    vf = f"{out}/variants.txt"
    open(vf, "w").write("".join(f"{lab} {keys}".rstrip() + "\n" for lab, keys in VARIANTS))
    syms = open(f"{ROOT}/universe/symbols-crypto.txt").read().strip()
    env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
    import subprocess
    cmd = [binp, "breakout", "tick", "--cache", f"{ROOT}/n2/cache", "--trades", f"{ROOT}/n2/tree/aggtrades", "--variants", vf, "--out", f"{out}/n2",
           "--symbols", syms, "--threads", "7", "--cap-gb", "20", "--tick-store", "/data/p42-tk599/tick-store", "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5",
           "--graph", GRAPH]
    t = datetime.datetime.now()
    rc = subprocess.run(cmd, env=env, stdout=open(f"{out}/n2.log", "w"), stderr=subprocess.STDOUT).returncode
    with open(f"{out}/run.time", "a") as f:
        f.write(f"n2 T0={t0} symbols={len(syms.split(','))} rc={rc} {(datetime.datetime.now() - t).total_seconds():.0f}s\n")
    if rc != 0:
        raise SystemExit(f"engine rc={rc}")


def read_trades(out, t0, lo, hi):
    """{метка: [(дата входа, entry_ms абс., net, takes)]} — сутки входа [lo; hi]."""
    d0 = D.fromisoformat(t0)
    res = {}
    for lab, _ in VARIANTS:
        res[lab] = []
        for r in csv.DictReader(open(f"{out}/n2/{lab}/short-trades.csv")):
            ems = int(r["entry_ms"])
            day = d0 + datetime.timedelta(days=ems // DAY_MS)
            if lo <= day <= hi:
                res[lab].append((day, ems, float(r["net"]), int(r["takes"])))
    return res


def sharpe_trade(nets):
    n = len(nets)
    if n < 2:
        return None
    mu = sum(nets) / n
    sd = math.sqrt(sum((v - mu) ** 2 for v in nets) / (n - 1))
    return mu / sd if sd > 1e-12 else None


def dd_trades(trs):
    c = pk = dd = 0.0
    for _, _, net, _ in sorted(trs, key=lambda x: x[1]):
        c += net
        pk = max(pk, c)
        dd = max(dd, pk - c)
    return dd


def gap_stats(s):
    """Сутки между новыми максимумами накопленного ряда: самый длинный, хвост (после последнего максимума)."""
    c = pk = 0.0
    last, gaps = -1, []
    for i, x in enumerate(s):
        c += x
        if c > pk + M.EPS:
            gaps.append(i - last)
            last, pk = i, c
    tail = len(s) - 1 - last
    gaps.append(tail)
    return max(gaps), tail


def f(x, p=2):
    return "—" if x is None else f"{x:.{p}f}"


def table(lab, trs, lo, hi):
    nd = (hi - lo).days + 1
    rows = []
    for i in range(nd):
        day = lo + datetime.timedelta(days=i)
        today = [t for t in trs if t[0] == day]
        upto = [t for t in trs if t[0] <= day]
        s = M.daily([(t[0] - lo).days for t in upto], [t[2] for t in upto], i + 1)
        rows.append({"day": day.isoformat(), "n": len(today), "sum": sum(t[2] for t in today), "cum": sum(t[2] for t in upto), "dd": M.maxdd(s), "dd_trade": dd_trades(upto),
                     "wins": sum(1 for t in today if t[2] > 0)})
    s = M.daily([(t[0] - lo).days for t in trs], [t[2] for t in trs], nd)
    nets = [t[2] for t in trs]
    gl, gt = gap_stats(s)
    tot = {"n": len(trs), "sum": sum(nets), "sh_trade": sharpe_trade(nets), "dd": M.maxdd(s), "ddp": M.maxdd(s) / M.MARGIN * 100.0, "dd_trade": dd_trades(trs), "gap": gl, "gap_tail": gt,
           "wins": sum(1 for v in nets if v > 0), "days_pos": sum(1 for x in s if x > 0), "nd": nd}
    return rows, tot


def cmd_report(out, lo_s, hi_s, db=None):
    lo, hi = D.fromisoformat(lo_s), D.fromisoformat(hi_s)
    tr = read_trades(out, "2026-11-05", lo, hi)
    lines, res = [], {}
    for lab, _ in VARIANTS:
        rows, tot = table(lab, tr[lab], lo, hi)
        res[lab] = (rows, tot)
        lines.append(f"\n### {lab}\n\n| сутки | N | Σ $ | Σ накопл. $ | просадка до суток $ | % маржи | просадка по сделкам $ | плюсовых сделок |\n|---|---|---|---|---|---|---|---|")
        for r in rows:
            lines.append(f"| {r['day']} | {r['n']} | {f(r['sum'])} | {f(r['cum'])} | {f(r['dd'])} | {f(r['dd'] / M.MARGIN * 100, 0)} | {f(r['dd_trade'])} | {r['wins']} |")
        lines.append(f"| **итого** | {tot['n']} | {f(tot['sum'])} | {f(tot['sum'])} | {f(tot['dd'])} | {f(tot['ddp'], 0)} | {f(tot['dd_trade'])} | {tot['wins']} |")
        lines.append(f"\nШарп по сделкам {f(tot['sh_trade'], 3)}; суток с Σ > 0: {tot['days_pos']} из {tot['nd']}; перехай (сутки между новыми максимумами): самый длинный {tot['gap']}, хвост {tot['gap_tail']}.")
    b, r2 = res["base"][1], res["r2"][1]
    lines.append(f"\nR2 − база: N {r2['n'] - b['n']:+d}, Σ {r2['sum'] - b['sum']:+.2f} $; $ на сделку: база {f(b['sum'] / max(b['n'], 1))}, R2 {f(r2['sum'] / max(r2['n'], 1))}.")
    text = "\n".join(lines)
    print(text)
    open(f"{out}/report.md", "w").write(text + "\n")
    if db:
        con = sqlite3.connect(db)
        con.execute("drop table if exists tk794_day")
        con.execute("create table tk794_day(cand text, day text, n int, sum real, cum real, dd real, dd_trade real, wins int)")
        con.execute("drop table if exists tk794_tot")
        con.execute("create table tk794_tot(cand text, n int, sum real, sh_trade real, dd real, ddp real, dd_trade real, gap int, gap_tail int, wins int, days_pos int, nd int)")
        for lab, (rows, tot) in res.items():
            for r in rows:
                con.execute("insert into tk794_day values(?,?,?,?,?,?,?,?)", (lab, r["day"], r["n"], r["sum"], r["cum"], r["dd"], r["dd_trade"], r["wins"]))
            con.execute("insert into tk794_tot values(?,?,?,?,?,?,?,?,?,?,?,?)", (lab, tot["n"], tot["sum"], tot["sh_trade"], tot["dd"], tot["ddp"], tot["dd_trade"], tot["gap"], tot["gap_tail"], tot["wins"], tot["days_pos"], tot["nd"]))
        con.commit()


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) in (3, 4) and a[0] == "run":
        cmd_run(a[1], a[2], *a[3:])
    elif len(a) in (4, 5) and a[0] == "report":
        cmd_report(a[1], a[2], a[3], a[4] if len(a) == 5 else None)
    else:
        print(__doc__)
        sys.exit(2)
