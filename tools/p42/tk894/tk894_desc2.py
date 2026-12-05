#!/usr/bin/env python3
"""TK-894 step 2b: descriptive extras — the 19 stops row by row, d24h x lvl7 crosstab, overlap with the TK-884 S1 flag (3-day rise), monthly Σ by 24 h OI sign.
  python3 tk894_desc2.py /data/tk886/gate /data/tk894/out/c5n-oi.csv > desc2.md
"""
import os, sys
import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__))))
import tk894_desc as D  # noqa: E402  (sets argv for report.py: ARGV[1] = gate root)

R = D.R


def line(label, rs, K):
    n = len(rs)
    k = sum(r["kind"] == "stop" for r in rs)
    a1 = [r for r in rs if r["half"] == "A1"]
    a2 = [r for r in rs if r["half"] == "A2"]
    return (f"| {label} | {n} | {k} of {K} | {sum(r['pnl'] for r in rs):+.1f} | {(sum(r['pnl'] for r in rs) / n if n else 0):+.2f} | {len(a1)} · {sum(r['pnl'] for r in a1):+.1f} · {sum(r['kind'] == 'stop' for r in a1)}st | "
            f"{len(a2)} · {sum(r['pnl'] for r in a2):+.1f} · {sum(r['kind'] == 'stop' for r in a2)}st |")


def main():
    rows = D.join(R.load_at(R.GATE, "c5n"), D.ARGV[2])
    rows = R.flags(rows)
    K = sum(r["kind"] == "stop" for r in rows)
    H = "| bucket | n | stops | Σ $ | mean $/tr | A1 n · Σ · st | A2 n · Σ · st |\n|---|---|---|---|---|---|---|"
    print("### The 19 stops (entry UTC day, sym, half, pnl $, dur min, d5 / d15 / d60 / d4h / d24h / lvl7 bp)\n")
    print("| day | sym | half | pnl | dur | d5 | d15 | d60 | d4h | d24h | lvl7 |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted((r for r in rows if r["kind"] == "stop"), key=lambda r: r["ent"]):
        print(f"| {r['day']} | {r['sym']} | {r['half']} | {r['pnl']:+.1f} | {r['dur_min']:.0f} | " + " | ".join(f"{r[f]:+.0f}" for f in ("d5", "d15", "d60", "d4h", "d24h", "lvl7")) + " |")
    print(f"\n### d24h sign × lvl7 sign\n\n{H}")
    for a, fa in (("d24h ≥ 0", lambda r: r["d24h"] >= 0), ("d24h < 0", lambda r: r["d24h"] < 0)):
        for b, fb in (("lvl7 ≥ 0", lambda r: r["lvl7"] >= 0), ("lvl7 < 0", lambda r: r["lvl7"] < 0), ("lvl7 undef", lambda r: r["lvl7"] != r["lvl7"])):
            print(line(f"{a} & {b}", [r for r in rows if fa(r) and fb(r)], K))
    print(f"\n### Overlap with S1 (TK-884 3-day rise 13,5…33,8 %, ×1,5 in the candidate line)\n\n{H}")
    for a, fa in (("S1 = 1", lambda r: r["s1"] == 1), ("S1 = 0", lambda r: r["s1"] != 1)):
        for b, fb in (("d24h ≥ 0", lambda r: r["d24h"] >= 0), ("d24h < 0", lambda r: r["d24h"] < 0)):
            print(line(f"{a} & {b}", [r for r in rows if fa(r) and fb(r)], K))
    print(f"\n### Monthly Σ $ by 24 h OI sign (entry UTC month)\n\n| month | n | Σ all | n up | Σ up (d24h ≥ 0) | stops up | n down | Σ down (d24h < 0) | stops down |\n|---|---|---|---|---|---|---|---|---|")
    for m in sorted({r["day"][:7] for r in rows}):
        x = [r for r in rows if r["day"][:7] == m]
        up = [r for r in x if r["d24h"] >= 0]
        dn = [r for r in x if r["d24h"] < 0]
        print(f"| {m} | {len(x)} | {sum(r['pnl'] for r in x):+.1f} | {len(up)} | {sum(r['pnl'] for r in up):+.1f} | {sum(r['kind'] == 'stop' for r in up)} | {len(dn)} | {sum(r['pnl'] for r in dn):+.1f} | {sum(r['kind'] == 'stop' for r in dn)} |")
    print("\n### Same by lvl7 sign\n\n| month | n up (lvl7 ≥ 0) | Σ up | stops up | n down (< 0) | Σ down | stops down |\n|---|---|---|---|---|---|---|")
    for m in sorted({r["day"][:7] for r in rows}):
        x = [r for r in rows if r["day"][:7] == m]
        up = [r for r in x if r["lvl7"] >= 0]
        dn = [r for r in x if r["lvl7"] < 0]
        print(f"| {m} | {len(up)} | {sum(r['pnl'] for r in up):+.1f} | {sum(r['kind'] == 'stop' for r in up)} | {len(dn)} | {sum(r['pnl'] for r in dn):+.1f} | {sum(r['kind'] == 'stop' for r in dn)} |")
    print("\n### Win/loss/stop split (separate, п. «win/loss separate») for d24h up vs down\n\n| bucket | wins n · avg | non-stop losses n · avg | stops n · avg |\n|---|---|---|---|")
    for lab, fn in (("d24h ≥ 0", lambda r: r["d24h"] >= 0), ("d24h < 0", lambda r: r["d24h"] < 0)):
        x = [r for r in rows if fn(r)]
        w = [r["pnl"] for r in x if r["pnl"] > 0 and r["kind"] != "stop"]
        l = [r["pnl"] for r in x if r["pnl"] <= 0 and r["kind"] != "stop"]
        s = [r["pnl"] for r in x if r["kind"] == "stop"]
        print(f"| {lab} | {len(w)} · {np.mean(w):+.2f} | {len(l)} · {np.mean(l):+.2f} | {len(s)} · {np.mean(s):+.1f} |")


if __name__ == "__main__":
    main()
