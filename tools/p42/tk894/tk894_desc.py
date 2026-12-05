#!/usr/bin/env python3
"""TK-894 step 2: descriptive OI table on the K5N (engine c5n) trades — features of tk894_oi.py joined to the engine rows.
  python3 tk894_desc.py /data/tk886/gate /data/tk894/out/c5n-oi.csv > desc.md     (srv; reuses /data/tk886/code report.py helpers)
Terciles = cut points of the pooled 327 trades (descriptive, found on this data); every bin shows n, stops k of 19 (enrichment), Σ $, mean $ / trade, A1 / A2 (n, Σ).
"""
import csv, os, sys
import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk886"))
ARGV = sys.argv[:]
sys.argv = [sys.argv[0], ARGV[1], "/data/tk886/batch"]
import report as R  # noqa: E402

C = R.C
FEAT = ["d5", "d15", "d60", "d4h", "d24h", "lvl7", "oi_c1_701"]
INT = ["dtr", "d15in", "d60in", "dur_min"]


def num(x):
    return float(x) if x not in ("", None) else float("nan")


def join(rows, path):
    f = {(r["sym"], int(r["entry_ms"])): r for r in csv.DictReader(open(path, newline=""))}
    out = []
    for r in rows:
        o = f[(r["sym"], r["ent"])]
        out.append(dict(r, **{c: num(o[c]) for c in FEAT + INT}))
    return out


def cls(r):
    return "stop" if r["kind"] == "stop" else ("win" if r["pnl"] > 0 else "loss")


def row(label, rs, N, K, base_mean):
    n = len(rs)
    if not n:
        return f"| {label} | 0 |"
    k = sum(r["kind"] == "stop" for r in rs)
    s = sum(r["pnl"] for r in rs)
    a1 = [r for r in rs if r["half"] == "A1"]
    a2 = [r for r in rs if r["half"] == "A2"]
    enr = (k / K) / (n / N) if K else float("nan")
    return (f"| {label} | {n} | {k} of {K} ({k / K * 100:.0f} %) · {enr:.2f}× | {s:+.1f} | {s / n:+.2f} | {len(a1)} · {sum(r['pnl'] for r in a1):+.1f} · {sum(r['kind'] == 'stop' for r in a1)}st | "
            f"{len(a2)} · {sum(r['pnl'] for r in a2):+.1f} · {sum(r['kind'] == 'stop' for r in a2)}st |")


def main():
    rows = R.load_at(R.GATE, "c5n")
    rows = join(rows, ARGV[2])
    N = len(rows)
    K = sum(r["kind"] == "stop" for r in rows)
    KH = {h: sum(r["kind"] == "stop" for r in rows if r["half"] == h) for h in ("A1", "A2", "F")}
    print(f"K5N rows {N}, Σ {sum(r['pnl'] for r in rows):+.1f} $, stops {K} (A1 {KH['A1']} · A2 {KH['A2']} · F {KH['F']}); halves n: " + ", ".join(f"{h} {sum(r['half'] == h for r in rows)}" for h in ("A1", "A2", "F")))
    print("\nBase (report.py fmt_row, ALL):\n\n" + R.HEAD)
    print(R.fmt_row("K5N", rows, rows)[0])
    dur = {c: [r["dur_min"] for r in rows if cls(r) == c] for c in ("stop", "win", "loss")}
    print("\nDuration min (mean / max) by class: " + "; ".join(f"{c} n {len(v)} mean {np.mean(v):.0f} max {max(v):.0f}" for c, v in dur.items()))
    HD = "| bin | n | stops (enrichment) | Σ $ | mean $/tr | A1 n · Σ · stops | A2 n · Σ · stops |\n|---|---|---|---|---|---|---|"
    for f in FEAT:
        v = np.array([r[f] for r in rows])
        ok = v[~np.isnan(v)]
        c1, c2 = np.percentile(ok, [100 / 3, 200 / 3])
        print(f"\n### {f} — defined {len(ok)}/{N}; terciles cut at {c1:+.1f} / {c2:+.1f} bp ({c1 / 100:+.3f} % / {c2 / 100:+.3f} %); pooled\n\n{HD}")
        sel = lambda r: r[f] == r[f]
        for lab, fn in ((f"low (< {c1:+.1f})", lambda r: r[f] < c1), (f"mid", lambda r: c1 <= r[f] < c2), (f"high (≥ {c2:+.1f})", lambda r: r[f] >= c2), ("undefined", lambda r: r[f] != r[f])):
            print(row(lab, [r for r in rows if fn(r)], N, K, 0))
        print(row("falling (< 0)", [r for r in rows if r[f] < 0], N, K, 0))
        print(row("rising (≥ 0)", [r for r in rows if r[f] >= 0], N, K, 0))
        # class means per half
        print("\n| class | A1 n · mean f · share falling | A2 n · mean f · share falling |\n|---|---|---|")
        for c in ("stop", "loss", "win"):
            cells = []
            for h in ("A1", "A2"):
                q = [r[f] for r in rows if cls(r) == c and r["half"] == h and r[f] == r[f]]
                cells.append(f"{len(q)} · {np.mean(q):+.1f} · {sum(x < 0 for x in q) / len(q) * 100:.0f} %" if q else "0")
            print(f"| {c} | {cells[0]} | {cells[1]} |")
    print("\n### In the trade (OI change entry → exit / +15 min / +60 min, bp) by class and half\n\n| feature | class | A1 n · mean · share < 0 | A2 n · mean · share < 0 |\n|---|---|---|---|")
    for f in ("dtr", "d15in", "d60in"):
        for c in ("stop", "loss", "win"):
            cells = []
            for h in ("A1", "A2"):
                q = [r[f] for r in rows if cls(r) == c and r["half"] == h and r[f] == r[f]]
                cells.append(f"{len(q)} · {np.mean(q):+.1f} · {sum(x < 0 for x in q) / len(q) * 100:.0f} %" if q else "0")
            print(f"| {f} | {c} | {cells[0]} | {cells[1]} |")
    print("\n### By kind (rt / trail / stop): mean of d60 and dtr\n\n| kind | n | mean d60 | mean d24h | mean dtr |\n|---|---|---|---|---|")
    for k in ("rt", "trail", "stop"):
        q = [r for r in rows if r["kind"] == k]
        print(f"| {k} | {len(q)} | {np.nanmean([r['d60'] for r in q]):+.1f} | {np.nanmean([r['d24h'] for r in q]):+.1f} | {np.nanmean([r['dtr'] for r in q]):+.1f} |")
    print("\n### L-403 replica: oi_c1_701 ≤ −2.9 bp (kept) / > −2.9 (cut)\n\n" + HD)
    print(row("oi_c1_701 ≤ −2.9", [r for r in rows if r["oi_c1_701"] <= -2.9], N, K, 0))
    print(row("oi_c1_701 > −2.9", [r for r in rows if r["oi_c1_701"] > -2.9], N, K, 0))
    print(row("oi_c1_701 ≥ +69 (TK-701 top tercile of pool)", [r for r in rows if r["oi_c1_701"] >= 69], N, K, 0))


if __name__ == "__main__":
    main()
