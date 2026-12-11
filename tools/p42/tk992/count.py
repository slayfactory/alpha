#!/usr/bin/env python3
"""TK-992 step 3 (defs-v1 + v2): every Return exit of K0N + e / K5N + e (windows y08 … n1): stratum S1 / S2 by the price path (ticks, engine pierce tolerance),
later phase-1 signal of the same level key (P42_SIGSX dump), G-alive 2x2, the F6 stop rule numbers. Output: /data/tk992/out/count.json (per-trade rows) + printed tables.
Run on srv:  python3 tools/p42/tk992/count.py [out.json]"""
import csv, datetime as dt, json, os, statistics as st, sys, collections
sys.path.insert(0, "/data/tk990/code/tools/p42")
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from tk990.tape import Store   # noqa: E402

WINS = "y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1".split()
LINES = {"K0N": ("/data/tk960/b2/run", "x_e25_cn"), "K5N": ("/data/tk960/b3/run", "k5n_e25")}
ROWS = "/data/tk985/out/rows-%s.csv"        # fc = 1 trades (full tick coverage), pnl $ = 5 x the `net` of short-trades.csv (checked: ratio 5.0 on 615 trades)
DUMP = "/data/tk992/dump/run"
COOL_MS = 300_000
OUT = sys.argv[1] if len(sys.argv) > 1 else "/data/tk992/out/count.json"


def t0_ms(root, w):
    d = json.load(open(f"{root}/{w}/run-env.json"))["env"]["P42_T0"]
    return int(dt.datetime.strptime(d, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def load_setup(path):
    L, tol = {}, {}
    for r in csv.DictReader(open(path)):
        k = (r["sym"], r["level"], r["sig_ms"])
        if r["role"] == "level":
            L[k] = int(r["px_e8"])
        elif r["role"] == "tick":
            tol[k] = int(dict(x.split("=") for x in r["reason"].split(";"))["tol_e8"])
    return L, tol


def main():
    store = Store()
    rows, allpnl = [], collections.defaultdict(list)
    for line, (root, cell) in LINES.items():
        fcrows = {(r["w"], r["sym"], int(r["ent"])): float(r["pnl"]) for r in csv.DictReader(open(ROWS % cell))}
        for w in WINS:
            T0 = t0_ms(root, w)
            sigs = collections.defaultdict(list)
            for r in csv.DictReader(open(f"{DUMP}/{w}/x_e25_cn/short-sigsx.csv")):
                sigs[(r["sym"], r["level"])].append((int(r["sig_ms"]), int(r["end"])))
            L, tol = load_setup(f"{root}/{w}/{cell}/short-setup.csv")
            for r in csv.DictReader(open(f"{root}/{w}/{cell}/short-trades.csv")):
                key = (r["sym"], r["level"], r["sig_ms"])
                ent, ext, sig = int(r["entry_ms"]), int(r["exit_ms"]), int(r["sig_ms"])
                if (w, r["sym"], T0 + ent) not in fcrows:
                    continue                                   # fc = 0: not in the TK-985 / TK-990 population
                pnl = fcrows[(w, r["sym"], T0 + ent)]
                allpnl[line].append((T0 + ent, pnl, r["kind"]))
                if r["kind"] != "rt":
                    continue
                Lp, tl = L.get(key), tol.get(key, 0)
                if Lp is None:
                    rows.append(dict(line=line, w=w, sym=r["sym"], bad="no level row")); continue
                T, P, V, B, okd = store.span(r["sym"], T0 + ent, T0 + ext + 1)
                depth = (Lp - int(P.min())) if len(P) else None
                T2, P2, _v, _b, ok2 = store.span(r["sym"], T0 + ext + 1, T0 + ext + 3_600_000)
                post60 = ((Lp - int(P2.min())) / Lp * 1e4) if len(P2) else None      # deepest print beyond L in the 60 min AFTER our exit, bps
                later = sorted(s for s, e in sigs.get((r["sym"], r["level"]), []) if s > ext)
                gap = (later[0] - ext) if later else None
                l5 = [x for x in later if x - ext >= COOL_MS]
                gap5 = (l5[0] - ext) if l5 else None
                absx = T0 + ext
                rows.append(dict(line=line, w=w, sym=r["sym"], lvl=r["level"], sig=sig, ent=ent, ext=ext, mo=dt.datetime.fromtimestamp(absx / 1000, dt.timezone.utc).strftime("%Y-%m"),
                                 yr=dt.datetime.fromtimestamp(absx / 1000, dt.timezone.utc).strftime("%Y"), pnl=pnl, takes=int(r["takes"]), L=Lp, tol=tl, depth=depth,
                                 depth_bps=None if depth is None else depth / Lp * 1e4, tick_ok=all(okd.values()) if okd else False, n_ticks=len(P), gap=gap, gap5=gap5, sig_abs=T0 + sig, post60_bps=post60, post60_ok=all(ok2.values()) if ok2 else False, n_later=len(later),
                                 abs_ext=absx))
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    json.dump(dict(rows=rows, allpnl={k: v for k, v in allpnl.items()}), open(OUT, "w"))
    report(rows, allpnl)


def stratum(r):
    if r.get("depth") is None:
        return "NA"
    if r["depth"] <= r["tol"]:
        return "S1"
    return "S2a" if r["depth_bps"] <= 5 else "S2b"


def report(rows, allpnl):
    for line in LINES:
        rr = [r for r in rows if r["line"] == line and "bad" not in r]
        bad = [r for r in rows if r["line"] == line and "bad" in r]
        ap = allpnl[line]
        days = (max(a for a, _, _ in ap) - min(a for a, _, _ in ap)) / 86400000
        months = days / 30.4375
        base_pp = sum(p for _, p, _ in ap) / 2500 / months * 100
        wins = [p for _, p, k in ap if p > 0]
        print(f"\n=== {line}: trades {len(ap)} · Return exits {len(rr)} (no level row {len(bad)}) · months {months:.2f} · base {base_pp:.2f} pp a month · mean win ${statistics_mean(wins):.3f} (n {len(wins)}) · mean net/trade ${sum(p for _,p,_ in ap)/len(ap):.3f}")
        print("tick gaps (days not ok):", sum(1 for r in rr if not r["tick_ok"]), "of", len(rr), "· no ticks:", sum(1 for r in rr if r["n_ticks"] == 0))
        for yr in ("2025", "2026", "all"):
            sub = [r for r in rr if yr == "all" or r["yr"] == yr]
            print(f"-- G-alive 2x2 ({yr}): stratum × later signal  [none | only < 5 min | one >= 5 min exists]")
            for s in ("S1", "S2a", "S2b", "NA"):
                x = [r for r in sub if stratum(r) == s]
                n0 = sum(1 for r in x if r["gap"] is None); n1 = sum(1 for r in x if r["gap"] is not None and r["gap5"] is None); n2 = sum(1 for r in x if r["gap5"] is not None)
                print(f"   {s:4s} n {len(x):4d} | {n0:4d} | {n1:4d} | {n2:4d}   pnl Σ ${sum(r['pnl'] for r in x):8.2f}")
        s1a = [r for r in rr if stratum(r) == "S1" and r["gap5"] is not None]
        s2bad = [r for r in rr if stratum(r) != "S1" and r["gap5"] is not None]
        print(f"S1a R-eng (S1, later signal >= exit + 5 min): {len(s1a)}  (2025 {sum(1 for r in s1a if r['yr']=='2025')} / 2026 {sum(1 for r in s1a if r['yr']=='2026')})  · per month {len(s1a)/months:.2f}")
        print(f"G-alive cell (S2, signal >= exit + 5 min) = {len(s2bad)} (must be 0)")
        for r in s2bad[:12]:
            print("   ", r["w"], r["sym"], r["lvl"], f"depth {r['depth_bps']:.1f} bps tol {r['tol']}", "gap_s", r["gap"] // 1000)
        mw, mn = statistics_mean(wins), sum(p for _, p, _ in ap) / len(ap)
        for yr in ("2025", "2026"):
            sy = [r for r in s1a if r["yr"] == yr]
            ay = [a for a in ap if dt.datetime.fromtimestamp(a[0] / 1000, dt.timezone.utc).strftime("%Y") == yr]
            my = (max(a for a, _, _ in ay) - min(a for a, _, _ in ay)) / 86400000 / 30.4375 if ay else 1
            print(f"F6 {yr}: n S1a {len(sy)}, months {my:.2f}: (a) never errs {len(sy)/my*mw/2500*100:.2f} pp a month · (b) as a first entry {len(sy)/my*mn/2500*100:.2f} pp a month")
        print(f"F6 all: (a) {len(s1a)/months*mw/2500*100:.2f} pp a month · (b) {len(s1a)/months*mn/2500*100:.2f} pp a month")
        gaps = sorted(r["gap5"] for r in s1a)
        if gaps:
            print(f"S1a signal gap after the exit, s: median {gaps[len(gaps)//2]/1000:.0f}, within 10 s {sum(1 for g in gaps if g<=10000)}, within 60 s {sum(1 for g in gaps if g<=60000)} (the R-eng floor is 300 s: gap >= 300 s by definition)")
        s1_any = [r for r in rr if stratum(r) == "S1"]
        print(f"S1 all {len(s1_any)} ({len(s1_any)/max(1,len(rr))*100:.1f} % of Return exits); S1a any gap {sum(1 for r in s1_any if r['gap'] is not None)}; S1b {sum(1 for r in s1_any if r['gap'] is None)}")


def statistics_mean(x):
    return sum(x) / len(x) if x else 0.0


if __name__ == "__main__":
    main()
