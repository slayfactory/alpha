"""TK-1107 Q0: join the TK-984 p 1 K0N+e trades (the 628 of object T) to the TK-1003 rows (object K) on (sym, ent).

stdlib only.  usage: q0_join.py <trades-p1.jsonl> <rows.csv> [out.md]
T = trades-p1.jsonl lines of cell K0N+e, day 2025-08-01 .. 2026-11-30, one per (sym, sig).
K = rows.csv cell K0N, fc = 1 (the engine's one-position-at-a-time trades) and fc = 0 (the rest).
"""
import csv
import json
import sys
from collections import Counter


def load_t(path):
    t = {}
    for line in open(path, encoding="utf-8"):
        r = json.loads(line)
        if r["cell"] != "K0N+e" or not ("2025-08-01" <= r["day"] <= "2026-11-30"):
            continue
        t.setdefault((r["sym"], r["ent"]), r)
    for r in t.values():
        r["pct"] = r["net"] / 5.0  # jsonl net is $ on a 500 $ deposit
    return t


def load_k(path):
    k = {}
    for r in csv.DictReader(open(path, encoding="utf-8")):
        if r["cell"] != "K0N":
            continue
        r["ent"] = int(r["ent"])
        r["sig"] = int(r["sig"])
        k[(r["sym"], r["ent"])] = r
    return k


def main(tp, kp, out=None):
    t = load_t(tp)
    k = load_k(kp)
    kfc1 = {a: r for a, r in k.items() if r["fc"] == "1"}
    kfc0 = {a: r for a, r in k.items() if r["fc"] == "0"}
    L = []
    P = L.append
    P(f"T (trades-p1.jsonl, K0N+e, 2025-08-01..2026-11-30, unique (sym, ent)): {len(t)}")
    P(f"K rows.csv cell K0N: {len(k)} = fc=1 {len(kfc1)} + fc=0 {len(kfc0)}; days {min(r['day'] for r in k.values())} .. {max(r['day'] for r in k.values())}")
    k30 = {a: r for a, r in kfc1.items() if r["day"] <= "2026-11-30"}
    P(f"K fc=1 to 30.11: {len(k30)}; fc=1 after 30.11: {len(kfc1) - len(k30)}")
    m1 = [a for a in t if a in kfc1]
    m0 = [a for a in t if a in kfc0]
    tonly = [a for a in t if a not in k]
    konly = [a for a in k30 if a not in t]
    P(f"T matched to K fc=1: {len(m1)}; T matched to K fc=0: {len(m0)}; T not in K at all: {len(tonly)}; K fc=1 (to 30.11) not in T: {len(konly)}")
    P("")
    P("T rows with no (sym, ent) match in K (the replacement trades), looked up by (sym, sig) and by (sym, day) among the K rows:")
    for a in tonly:
        tr = t[a]
        P(f"  T {a[0]} {tr['day']} sig {tr['sig']} ent {a[1]} {tr['kind']}: net {tr['net']:+.3f} $ at 500 = {tr['pct']:+.3f} % of the deposit (= {tr['net']*5:+.2f} $ at 2500)")
        for kr in k.values():
            if kr["sym"] == a[0] and (kr["sig"] == tr["sig"] or kr["day"] == tr["day"]):
                P(f"    K row: fc={kr['fc']} ent {kr['ent']} sig {kr['sig']} {kr['kind']} pct {float(kr['pct']):+.3f} % (pnl {float(kr['pnl']):+.2f} $ at 2500)")
    P("K fc=1 rows (to 30.11) not in T:")
    for a in konly:
        kr = k30[a]
        P(f"  {a[0]} {kr['day']} ent {a[1]} {kr['kind']} {float(kr['pct']):+.3f} %")
    # which of the matched fc=1 rows differ in pnl
    d = [abs(t[a]["pct"] - float(kfc1[a]["pct"])) for a in m1]
    big = [(a, t[a]["pct"], float(kfc1[a]["pct"])) for a in m1 if abs(t[a]["pct"] - float(kfc1[a]["pct"])) > 0.001]
    P(f"matched fc=1: n {len(m1)}; max |T pct - K pct| {max(d):.4f} pp; rows differing > 0.001 pp: {len(big)}")
    for a, x, y in big[:10]:
        P(f"  {a[0]} {t[a]['day']} T {x:+.4f} % K {y:+.4f} %")
    # the 11 trades 14-30.11 in T
    late = [a for a in t if t[a]["day"] >= "2026-11-14"]
    P(f"T trades 14.11-30.11: {len(late)}; of them K fc=1: {sum(1 for a in late if a in kfc1)}")
    # closure
    ok = (len(tonly) == 2 and len(konly) == 0 and len(late) == 11 and len(m1) == 626)
    P(f"Q0 closes D1 exactly (626 matched = 615 + 11 of 14-30.11; 2 extras in T; nothing in K missing from T): {ok}")
    txt = "\n".join(L)
    print(txt)
    if out:
        open(out, "w", encoding="utf-8").write(txt + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
