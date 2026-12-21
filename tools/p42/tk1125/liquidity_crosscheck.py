"""TK-1125 liquidity labels (В-352): an INDEPENDENT recount of the Rust measures (`alpha-wickentry retune liquidity`) on chosen lots, with the Python day reader `ev_tape.read_day_file` and numpy.

Not a source of numbers: it reads `lots-turnover.tsv` (written by the Rust pass), recomputes every column of N lots (every K-th lot plus all lots of the focus coin that fall on the grid, plus the longest holds) and prints the largest relative difference per column.
Run on srv:  /data/tk592/venv/bin/python liquidity_crosscheck.py <lots-turnover.tsv> [N=40]
"""
import csv
import datetime
import sys

import numpy as np

sys.path.insert(0, "/data/tk1125/code-lev2")
import ev_tape  # noqa: E402

ROOT = "/data/p42-tk599/tick-store"
DAY_MS = 86_400_000
MIN = 60_000
WINS = [("1m", 1), ("5m", 5), ("15m", 15)]


def day(sym, d):
    date = (datetime.date(1970, 1, 1) + datetime.timedelta(days=d)).isoformat()
    return ev_tape.read_day_file(f"{ROOT}/{sym}/{sym}-{date}.tk", d)


def prints(sym, a, b):
    ts, ps, vs = [], [], []
    for d in range(a // DAY_MS, (b - 1) // DAY_MS + 1):
        r = day(sym, d)
        if r is None:
            continue
        t, p, v, _ = r
        i, j = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "left")
        ts.append(t[i:j])
        ps.append(p[i:j])
        vs.append(v[i:j])
    return np.concatenate(ts), np.concatenate(ps), np.concatenate(vs)


def tick_pe8(sym, d):
    t, p, v, _ = day(sym, d)
    head = p[:200_000]
    g = int(np.gcd.reduce(np.abs(head - head[0]))) if len(head) else 1
    return float(max(g, 1))


def q(x, f):
    return float(np.quantile(x, f)) if len(x) else float("nan")


def ragged(t, p, a, mins, tk):
    n_s = mins * 60
    out = {"e1s": (n_s - len(np.unique((t - a) // 1000))) / n_s}
    mb = (t - a) // MIN
    empty = with_p = flat = 0
    dist = []
    for k in range(mins):
        m = mb == k
        if not m.any():
            empty += 1
            dist.append(0)
            continue
        with_p += 1
        pp = p[m]
        flat += int(pp.max() == pp.min())
        dist.append(len(np.unique(pp)))
    out["e1m"] = empty / mins
    out["flat"] = flat / with_p if with_p else float("nan")
    out["dist"] = q(dist, 0.5)
    ch = p[1:] != p[:-1]
    prev = p[:-1][ch].astype(np.float64)
    d = np.abs(p[1:][ch] - p[:-1][ch]).astype(np.float64)
    pct = d / prev * 100.0
    ticks = d / tk
    out["jmed_pct"], out["jp90_pct"] = q(pct, 0.5), q(pct, 0.9)
    out["jmed_tk"], out["jp90_tk"] = q(ticks, 0.5), q(ticks, 0.9)
    return out


def main():
    path = sys.argv[1]
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 40
    rows = list(csv.DictReader(open(path), delimiter="\t"))
    lyn = [i for i, r in enumerate(rows) if r["coin"] == "LYNUSDT"][::5]
    pick = sorted(set(range(0, len(rows), max(1, len(rows) // n))) | set(lyn))
    longest = sorted(range(len(rows)), key=lambda i: int(rows[i]["t_out_ms"]) - int(rows[i]["t_in_ms"]))[-3:]
    pick = sorted(set(pick) | set(longest))
    worst = {}
    bad = 0

    def cmp(col, want, got):
        nonlocal bad
        if got == "" or got is None:
            ok = np.isnan(want)
            diff = 0.0 if ok else float("inf")
        elif np.isnan(want):
            diff = float("inf")
        else:
            got = float(got)
            diff = abs(got - want) / max(1.0, abs(want))
        worst[col] = max(worst.get(col, 0.0), diff)
        if diff > 1e-8:
            bad += 1

    for i in pick:
        r = rows[i]
        sym, t_in, t_out, p_in = r["coin"], int(r["t_in_ms"]), int(r["t_out_ms"]), float(r["p_in"])
        tk = tick_pe8(sym, t_in // DAY_MS)
        for name, m in WINS:
            a = t_in - m * MIN
            t, p, v = prints(sym, a, t_in)
            cmp(f"to_{name}", float(v.sum()), r[f"to_{name}"])
            for k, x in ragged(t, p, a, m, tk).items():
                cmp(f"{k}_{name}", x, r[f"{k}_{name}"])
        t, p, v = prints(sym, t_in, max(t_in, t_out))
        cmp("to_hold", float(v.sum()), r["to_hold"])
        cmp("tick_pct", tk / 1e8 / p_in * 100.0, r["tick_pct"])
    print(f"lots rechecked: {len(pick)} of {len(rows)}; columns: {len(worst)}; values off by more than 1e-8 (relative to max(1, |x|)): {bad}")
    for c in sorted(worst):
        print(f"{c}\t{worst[c]:.3g}")


main()
