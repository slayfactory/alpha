#!/usr/bin/env python3
"""TK-975: the fixed rule on shorter extremes (owner 10.12 «интервалы мельче. не 30м уровни, НО в том числе и они»), descriptive.

Extreme windows 30 d / 14 d / 7 d / 3 d / 1 d / 12 h / 4 h, level age ≥ 10 % of the window (30 d = the original 4 320 min), everything
else unchanged: first entry into the 10-bps zone (`tk975.x_events`), previous-minute move ≤ 38 bps, taker entry zone + slip (3,39 bps
ranks ≤ 100; 5,86 / 6,45 for 101–250 / 251+ from `slip.json`), take +200 beyond the level, stop 150, 30 min, one position per (coin,
direction, window) for 1 830 s; minute-bar model of `pools.py bars` / `bars24` for all three years (2026 on bars too).
Universe: 2024 all archive USDT symbols (ranks24.csv), 2025 / 2026 c539 (ranks_all.csv). Each row also carries NATR(30) 1-m at the entry
minute (`natr7.natr30`) and pre15 (15-min run toward the zone, bps).

  python3 ext.py run <pool_dir> <c539> <out_dir>      per-coin rows (3 workers)
  python3 ext.py report <out_dir> <out.md>
"""
import datetime as dt
import glob
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import natr7 as N7  # noqa: E402
import pools as PL  # noqa: E402
import tk975 as T  # noqa: E402

D = T.D
WINS = (("30 d", 43_200), ("14 d", 20_160), ("7 d", 10_080), ("3 d", 4_320), ("1 d", 1_440), ("12 h", 720), ("4 h", 240))
EDGES = (0.10, 0.20, 0.30, 0.45, 0.65, 1.00)
_W = ("мертвец", "полумертвец", "среднячок", "бодряк", "быстрый", "турбо", "скорость света")
NAMES = tuple([f"{_W[0]} < {EDGES[0]:.2f}"] + [f"{_W[i]} {EDGES[i - 1]:.2f}–{EDGES[i]:.2f}" for i in range(1, 6)] + [f"{_W[6]} ≥ {EDGES[5]:.2f}"])
HOT = 118.3
YW = N7.YW
COLS = ("w", "d", "ms", "xms", "kind", "g", "sp", "rk", "natr", "pre15")


def sim_coin(m0, o, h, l, c, ok, ranks, slip, lo, hi):
    """-> rows for all windows over entry days lo … hi (dates)."""
    n = len(o)
    m_lo, m_hi = T.aday(lo) * D - m0, (T.aday(hi) + 1) * D - m0
    na = N7.natr30(h, l, c, ok)
    rows = []
    for wi, (_, w) in enumerate(WINS):
        ev = T.x_events(o, h, l, ok, m_lo, m_hi, w, w // 10)[PL.Z]
        busy = {}
        for m, d, px, _ in sorted(ev):
            if m + PL.HOLD_MIN >= n or m < 16:
                continue
            ms = (m0 + m) * 60_000
            rk = ranks.get(T.ym_of_ms(ms), 99_999)
            if not ok[m - 1:m + PL.HOLD_MIN + 1].all() or c[m + PL.HOLD_MIN] <= 0:
                continue
            lq = float(d * px)
            if lq == 0:
                continue
            zq = lq - abs(lq) * PL.Z / 1e4
            sp = (zq - d * o[m - 1]) / abs(zq) * 1e4
            if sp > PL.CAP or ms < busy.get(d, -1):
                continue
            sl = 3.39 if rk <= 100 else slip[PL.bucket_slip(rk)]
            qe = zq + abs(zq) * sl / 1e4
            qt = lq + abs(lq) * PL.TAKE / 1e4
            qs = qe - abs(qe) * PL.STOP / 1e4
            kind, g, kx = 3, None, m + PL.HOLD_MIN
            for k in range(m + 1, m + PL.HOLD_MIN + 1):
                fav, adv = (h[k], l[k]) if d == 1 else (-l[k], -h[k])
                if adv <= qs:
                    kind, g, kx = 2, -PL.STOP, k
                    break
                if fav >= qt:
                    kind, g, kx = 1, (qt - qe) / abs(qe) * 1e4, k
                    break
            if g is None:
                g = (d * c[m + PL.HOLD_MIN] - qe) / abs(qe) * 1e4
            busy[d] = ms + PL.BUSY_MS
            pre = (zq - d * o[m - 15]) / abs(zq) * 1e4 if ok[m - 15] else np.nan
            rows.append((wi, d, ms, (m0 + kx) * 60_000, kind, g, sp, rk, na[m], pre))
    return rows


def job(arg):
    src, sym, ranks, slip, out = arg
    dst = f"{out}/{src}-{sym}.npy"
    if os.path.exists(dst):
        return sym, -1
    if src == "k24":
        x = PL.load_k24(sym)
        m0, o, h, l, c, _, ok = x
        ok = ok & (c > 0)
        rows = sim_coin(m0, o, h, l, c, ok, ranks, slip, *YW["2024"])
    else:
        f = f"{T.M42}/{sym}.m42"
        if not os.path.exists(f):
            return sym, 0
        b, days, _ = T.B.read_store(f)
        a0, a1 = T.aday(dt.date(2024, 11, 1)), T.aday(T.EV1)
        n = (a1 - a0 + 1) * D
        o, h, l, c = (np.zeros(n) for _ in range(4))
        ok = np.zeros(n, bool)
        for dd, off, ln in days:
            if a0 <= dd <= a1:
                xx = T.B.decode_day(b[off:off + ln])
                k = (dd - a0) * D
                o[k:k + D], h[k:k + D], l[k:k + D], c[k:k + D] = xx[0], xx[1], xx[2], xx[3]
                ok[k:k + D] = True
        ok &= (h > 0) & (c > 0)
        rows = sim_coin(a0 * D, o, h, l, c, ok, ranks, slip, YW["2025"][0], YW["2026"][1])
    np.save(dst, np.array(rows, np.float64).reshape(-1, len(COLS)))
    return sym, len(rows)


def read_ranks(path):
    r = {}
    with open(path) as f:
        next(f)
        for line in f:
            m, k, s, _ = line.strip().split(",")
            r.setdefault(s, {})[m] = int(k)
    return r


def cmd_run(pool, c539, out):
    os.makedirs(out, exist_ok=True)
    slip = {int(k): v["mean"] for k, v in json.load(open(f"{pool}/slip.json")).items()}
    r24, r25 = read_ranks(f"{pool}/ranks24.csv"), read_ranks(f"{pool}/ranks_all.csv")
    cs = sorted(s.strip() for s in open(c539) if s.strip())
    jobs = [("m42", s, r25.get(s, {}), slip, out) for s in cs] + [("k24", s, r24.get(s, {}), slip, out) for s in PL.k24_syms()]
    with Pool(3) as p:
        for sym, k in p.imap_unordered(job, jobs):
            print(sym, k, flush=True)
    print("ALLDONE", flush=True)


# ---------------------------------------------------------------- report
def year_of(ms):
    day = ms // T.DAY_MS
    for y, (a, b) in YW.items():
        if T.aday(a) <= day <= T.aday(b):
            return y
    return None


def cmd_report(out, md):
    A = []
    for f in sorted(glob.glob(f"{out}/*.npy")):
        a = np.load(f)
        if len(a):
            sym = os.path.basename(f)[4:-4]
            A += [(sym,) + tuple(r) for r in a]
    YS = ("2024", "2025", "2026")
    R = {}   # (wi, year) -> list of pool-style rows (sym, d, ms, xms, kind, g, rk) + natr, pre15
    for r in A:
        sym, wi, d, ms, xms, kind, g, sp, rk, na, pre = r
        y = year_of(int(ms))
        if y is None:
            continue
        R.setdefault((int(wi), y), []).append(((sym, int(d), int(ms), int(xms), int(kind), float(g), int(rk)), na, pre))
    nn = lambda rows: "—" if not rows else (  # noqa: E731
        f"{PL.DD.net_of(np.array([r[4] for r in rows]), np.array([r[5] for r in rows]), 'VIP3').mean():+.1f} ({len(rows)})")
    bk = lambda na: 7 if not np.isfinite(na) else int(np.digitize(na, EDGES))  # noqa: E731
    P = ["# The fixed rule on shorter extremes × NATR(30) 1-m buckets (descriptive; bars all three years)\n",
         "Net VIP 3 bps (n), 500 $ per trade. NATR edges % (owner 10.12): " + " · ".join(NAMES) + ". Hot = 15-min run toward the zone "
         "≥ 118,3 bps.\n"]
    head = ("| extreme | n | net VIP 3 bps [95 %] | win | R:R | stops n · $ | small losses n · $ | Sharpe | max days to a new high | months + | "
            "max minuses / stops in a row |\n|---|---|---|---|---|---|---|---|---|---|---|")
    P.append("## 1. Per extreme length — key metrics by year\n")
    for y in YS:
        P.append(f"### {y}\n\n{head}")
        for wi, (wn, _) in enumerate(WINS):
            P.append(PL.fmt_row(wn, PL.stats([x[0] for x in R.get((wi, y), [])], "")))
        P.append("")
    P.append("## 2. Extreme length × NATR bucket — net bps (n), three years pooled; by year below\n")
    P.append("| extreme | " + " | ".join(NAMES) + " | no NATR |\n|---|" + "---|" * 8)
    for wi, (wn, _) in enumerate(WINS):
        allr = [x for y in YS for x in R.get((wi, y), [])]
        P.append(f"| {wn} | " + " | ".join(nn([x[0] for x in allr if bk(x[1]) == b]) for b in range(8)) + " |")
    for y in YS:
        P.append(f"\n{y}\n\n| extreme | " + " | ".join(NAMES) + " | no NATR |\n|---|" + "---|" * 8)
        for wi, (wn, _) in enumerate(WINS):
            rr = R.get((wi, y), [])
            P.append(f"| {wn} | " + " | ".join(nn([x[0] for x in rr if bk(x[1]) == b]) for b in range(8)) + " |")
    P.append("\n## 3. Extreme length × hot / rest — net bps (n)\n")
    P.append("| extreme | 2024 hot | 2024 rest | 2025 hot | 2025 rest | 2026 hot | 2026 rest | all hot | all rest |\n|---|---|---|---|---|---|---|---|---|")
    for wi, (wn, _) in enumerate(WINS):
        cells, ah, ar = [], [], []
        for y in YS:
            rr = R.get((wi, y), [])
            hh = [x[0] for x in rr if x[2] >= HOT]
            re_ = [x[0] for x in rr if not x[2] >= HOT]
            ah += hh
            ar += re_
            cells += [nn(hh), nn(re_)]
        P.append(f"| {wn} | " + " | ".join(cells) + f" | {nn(ah)} | {nn(ar)} |")
    P.append("\n## 4. Extreme length × NATR bucket × hot / rest — net bps (n), three years pooled\n")
    P.append("| extreme | entry | " + " | ".join(NAMES) + " |\n|---|---|" + "---|" * 7)
    for wi, (wn, _) in enumerate(WINS):
        allr = [x for y in YS for x in R.get((wi, y), [])]
        for lab, f in (("hot", lambda x: x[2] >= HOT), ("rest", lambda x: not x[2] >= HOT)):
            P.append(f"| {wn} | {lab} | " + " | ".join(nn([x[0] for x in allr if f(x) and bk(x[1]) == b]) for b in range(7)) + " |")
    open(md, "w").write("\n".join(P) + "\n")
    print("ALLDONE", flush=True)


if __name__ == "__main__":
    c, a = sys.argv[1], sys.argv[2:]
    {"run": lambda: cmd_run(*a), "report": lambda: cmd_report(*a)}[c]()
