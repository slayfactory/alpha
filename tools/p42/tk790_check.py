#!/usr/bin/env python3
"""TK-790: проверка отобранных клеток сетки обычным движком (`breakout tick`): Σ $, просадка ($, % маржи), перехай, Шарп — по месяцам и за период, рядом с базой v787.
  python3 tk790_check.py <bin> <sqlite> <каталог> <ls,e,e2,natr,t1h,t24,w> [...]
Метрики — `tk684_metrics` (суточный ряд по дню входа, маржа 250 $ на линию, Шарп × √365, перехай — самый длинный зазор между новыми максимумами с хвостом, сутки).
Сутки — от 01.09 (окно wc); n1 (T0 25.10) сдвинут на 54. Период 25.09–24.11: сутки 24…84; М1 = 24…53, М2 = 54…84. Только srv."""
import csv
import itertools
import os
import sqlite3
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk684_metrics as M  # noqa: E402

E = [0.05, 0.1, 0.15, 0.2, 0.3]
E2 = [0.0, 0.03, 0.05, 0.1]
NATR = [0.1, 0.2, 0.3, 0.4]
T1H = [0.3, 0.4, 0.5, 0.6, 0.7]
T24 = [20, 50, 100]
FW = [30, 60, 120]
FX = [240, 300, 400, 600, 900]
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
BASE = "/data/p42-review/fx300rk-jw33-0221-v787/trades"
WIN = {"wc": ("2026-09-01", 0, [(24, 73)]), "n1": ("2026-10-25", 54, [(20, 30)])}
LO, M1HI, HI = 24, 53, 84
LEVELS = "/data/p42-tk790/levels384.txt"


def cell_keys(e, e2, n, t, t24, w):
    s = f"e={E[e]} e2={E2[e2]} natr_min={NATR[n]} t1h={T1H[t]} t24={T24[t24]}"
    return s + (" fw=0 fx=0 ft=1 fc=1" if w == 0 else f" fw={FW[(w - 1) // 5]} fx={FX[(w - 1) % 5]}")


def read_trades(path, shift, segs):
    out = []
    for r in csv.DictReader(open(path)):
        d = int(r["entry_ms"]) // 86_400_000
        if any(lo <= d <= hi for lo, hi in segs):
            out.append((d + shift, float(r["net"]), int(r["takes"])))
    return out


def stats(tr):
    res = {}
    for name, lo, hi in (("M1", LO, M1HI), ("M2", M1HI + 1, HI), ("all", LO, HI)):
        t = [x for x in tr if lo <= x[0] <= hi]
        m = M.metrics([x[0] - lo for x in t], [x[1] for x in t], hi - lo + 1)
        m["nt"] = sum(1 for x in t if x[2] >= 1)
        nets = [x[1] for x in t]                       # PS-1096: Шарп по сделкам (среднее / станд. откл. net, ddof = 1, не годовой)
        mu = sum(nets) / len(nets) if nets else 0.0
        sd = (sum((v - mu) ** 2 for v in nets) / (len(nets) - 1)) ** 0.5 if len(nets) > 1 else 0.0
        m["tsharpe"] = mu / sd if sd > 1e-9 else None
        res[name] = m
    return res


def line(label, st):
    out = [label]
    for k in ("M1", "M2", "all"):
        m = st[k]
        sh = "—" if m["sharpe"] is None else f"{m['sharpe']:.1f}"
        ts = "—" if m["tsharpe"] is None else f"{m['tsharpe']:.3f}"
        out.append(f"{k}: N {m['n']} целевых {m['nt']} Σ {m['sum']:.1f} $ Шарп {sh} (по сделкам {ts}) просадка {m['dd']:.1f} $ ({m['ddp']:.0f} % маржи) перехай {m['gap']} сут.")
    return "\n  ".join(out)


def main(binp, db, out, cells):
    levels = {l.split()[0]: " ".join(l.split()[1:]) for l in open(LEVELS) if l.strip()}
    os.makedirs(out, exist_ok=True)
    labels, vlines = [], []
    for c in cells:
        ls, e, e2, n, t, t24, w = c
        lab = "x" + "_".join(str(v) for v in c)
        labels.append((lab, c))
        vlines.append(f"{lab} {levels['L%03d' % ls]} {cell_keys(e, e2, n, t, t24, w)}")
    vf = f"{out}/variants.txt"
    open(vf, "w").write("\n".join(vlines) + "\n")
    allt = {lab: [] for lab, _ in labels}
    for w, (t0, shift, segs) in WIN.items():
        syms = open(f"/data/p42-tk790/syms-{w}.txt").read().strip()
        env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
        cmd = [binp, "breakout", "tick", "--cache", f"/data/p42-tk621/{w}/cache", "--trades", f"/data/p42-tk621/{w}/aggtrades", "--variants", vf, "--out", f"{out}/{w}",
               "--symbols", syms, "--threads", "7", "--cap-gb", "20", "--tick-store", "/data/p42-tk599/tick-store", "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5",
               "--graph", GRAPH]
        subprocess.run(cmd, env=env, check=True, stdout=open(f"{out}/{w}.log", "w"), stderr=subprocess.STDOUT)
        for lab, _ in labels:
            allt[lab] += read_trades(f"{out}/{w}/{lab}/short-trades.csv", shift, segs)
    base = []
    for w, p, segs in (("wc", "fx300rk-jw33-0221-v787-sel/wc/7450001-trades.csv", WIN["wc"][2]), ("n1", "fx300rk-jw33-0221-v787-n1/n1/7450001-trades.csv", WIN["n1"][2])):
        base += read_trades(f"{BASE}/{p}", WIN[w][1], segs)
    con = sqlite3.connect(db)
    con.execute("drop table if exists checks")
    con.execute("create table checks(label text, cell text, period text, n int, nt int, sum real, sharpe real, dd real, ddp real, gap int)")
    rep = []
    for lab, c in [("base_v787", None)] + labels:
        st = stats(base if c is None else allt[lab])
        rep.append(line(lab if c is None else f"{lab} ({c})", st))
        for k, m in st.items():
            con.execute("insert into checks values(?,?,?,?,?,?,?,?,?,?)", (lab, "" if c is None else ",".join(map(str, c)), k, m["n"], m["nt"], m["sum"], m["sharpe"], m["dd"], m["ddp"], m["gap"]))
    con.commit()
    print("\n".join(rep))


if __name__ == "__main__":
    if len(sys.argv) < 5:
        print(__doc__)
        sys.exit(2)
    main(sys.argv[1], sys.argv[2], sys.argv[3], [tuple(int(v) for v in a.split(",")) for a in sys.argv[4:]])
