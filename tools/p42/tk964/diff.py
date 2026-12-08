#!/usr/bin/env python3
"""TK-964 steps 1–2: 2025 vs 2026 on K0 and K5N — months (owner key metrics + cost lines), every setup property by bucket (share, stop %, small %,
win / stop / small size), shift-share of the stop-rate gap, and the 2025 flat stops (10.05–31.12) vs 2026 stops with the within-year separation.
  python3 diff.py <trades.csv> <out md> [<buckets json out>]   (srv; ../tk960/lib.py for the key metrics)
Buckets: fixed for age / hour / categorical; quartiles of the pooled K0 trades of both years for continuous properties (fixed before counting, PS-prereg of TK-964).
P = one-sided hypergeometric tail of the stop (small) count in the bucket given the year's (flat's) trades and stops."""
import csv, json, math, os, sys, collections
sys.path.insert(0, os.environ.get("TK960", "/data/tk960/code"))
import lib as L
import numpy as np

SRC, OUT = sys.argv[1], sys.argv[2]
JOUT = sys.argv[3] if len(sys.argv) > 3 else None
FLAT = (L.C.ms("2025-05-10"), L.C.ms("2026-01-01"))
NUM = ["pnl", "A1", "G3", "btc7", "btc30", "btcma", "br7", "med7", "med30", "c7", "nc24", "n60", "qv24", "natr30", "coin240", "m3", "btc24", "dist_bps",
       "hold_min", "mfund", "oi7", "cfund", "fneg", "p5", "sdist_bps", "sdist_rel", "setup_age", "members", "casc_w", "min_from_set", "consol", "close_gap",
       "pierce_min", "tick_pct"]


def fl(x):
    try:
        return float(x)
    except ValueError:
        return float("nan")


R = []
for r in csv.DictReader(open(SRC)):
    for k in NUM:
        r[k] = fl(r[k])
    for k in ("ent", "ext", "sig", "takes", "level", "stall", "hour"):
        r[k] = int(r[k])
    if r["btc30"] != r["btc30"]:
        r["btcma"] = float("nan")
    r["dmax_bps"] = r["sdist_bps"] / r["sdist_rel"] if r["sdist_rel"] and r["sdist_rel"] == r["sdist_rel"] else float("nan")
    r["h4"] = ((r["hour"] + 4) % 24) // 4
    r["lot2f"] = {"1": "filled", "0": "not", "": "?"}[r["lot2"]]
    r["oi"] = "down" if r["oidn"] == "True" else "up" if r["oiup"] == "True" else "flat" if r["oidn"] == "False" else "?"
    R.append(r)
B = {b: [r for r in R if r["base"] == b] for b in ("K0", "K5N")}

# property: (label, key, kind, causal?) — kind: "q" quartiles of pooled K0, list = fixed edges, "cat" = categorical
PROPS = [
    ("coin age A1, d", "A1", [30, 90, 365], "yes"),
    ("trades 24 h nc24 (liquidity)", "nc24", "q", "yes"), ("$ turnover 24 h", "qv24", "q", "yes"), ("trades last 60 min n60", "n60", "q", "yes"),
    ("NATR 30 (volatility) %", "natr30", "q", "yes"), ("coin 3-day move %", "m3", "q", "yes"), ("coin 7-d return", "c7", "q", "yes"),
    ("coin 240 h return (TK-906)", "coin240", "q", "yes"),
    ("signal distance / zone width", "sdist_rel", "q", "yes"), ("zone width bps", "dmax_bps", "q", "yes"), ("entry fill vs level bps", "dist_bps", "q", "yes"),
    ("stall 25–30 bps (no fill at e 0,25)", "stall", "cat", "no (path after the signal; the e 0,25 lever)"),
    ("setup age min", "setup_age", "q", "yes"), ("touches in the level", "members", [3, 4], "yes"), ("cascade width %", "casc_w", "q", "yes"),
    ("min from level set", "min_from_set", "q", "yes"), ("consolidation share % (120 min)", "consol", "q", "yes"), ("nearest close gap %", "close_gap", "q", "yes"),
    ("hour GMT+4 (4 h bins)", "h4", "cat", "yes"),
    ("BTC 7 d", "btc7", "q", "yes"), ("BTC 30 d", "btc30", "q", "yes"), ("BTC 24 h (TK-906)", "btc24", "q", "yes"), ("BTC / MA30", "btcma", "q", "yes"),
    ("alt median 7 d", "med7", "q", "yes"), ("alt median 30 d", "med30", "q", "yes"), ("share of coins up 7 d", "br7", "q", "yes"),
    ("listings 30 d", "G3", "q", "yes"),
    ("median funding (market)", "mfund", "q", "yes"), ("share of coins funding < 0,01 %", "fneg", "q", "yes"), ("coin funding", "cfund", "q", "yes"),
    ("premium class P5", "p5", "cat", "yes"), ("majors OI 7 d", "oi7", "q", "yes"), ("coin OI at entry", "oi", "cat", "yes"),
    ("lot 2 filled", "lot2f", "cat", "no (after entry)"),
]


def edges_of(key, kind):
    if kind == "q":
        xs = np.array([r[key] for r in B["K0"] if r[key] == r[key]])
        return [float(np.quantile(xs, q)) for q in (0.25, 0.5, 0.75)]
    return kind


EDGES = {k: edges_of(k, kd) for _, k, kd, _ in PROPS if kd != "cat"}


def fmt(x):
    a = abs(x)
    return f"{x:.0f}" if a >= 100 else f"{x:.1f}" if a >= 10 else f"{x:.2f}" if a >= 0.1 else f"{x:.3g}"


def bucket(r, key, kind):
    v = r[key]
    if kind == "cat":
        return str(v)
    if v != v:
        return "nan"
    e = EDGES[key]
    i = sum(v >= x for x in e)
    lo = "" if i == 0 else fmt(e[i - 1])
    hi = "" if i == len(e) else fmt(e[i])
    return f"{i}: " + (f"< {hi}" if i == 0 else f"≥ {lo}" if i == len(e) else f"{lo}…{hi}")


def hyp(k, n, K, N):
    """P(X ≥ k), X ~ Hypergeom(N, K successes, n draws)."""
    if N == 0 or n == 0:
        return 1.0
    tot = math.comb(N, n)
    return sum(math.comb(K, i) * math.comb(N - K, n - i) for i in range(k, min(n, K) + 1)) / tot


def cnt(rs):
    c = {x: [0, 0.0] for x in ("stop", "small", "win")}
    for r in rs:
        c[r["cl"]][0] += 1
        c[r["cl"]][1] += r["pnl"]
    return c


def avg(c, k):
    return c[k][1] / c[k][0] if c[k][0] else float("nan")


o = []
P = o.append
P("# TK-964 — 2025 vs 2026 difference tables (K0, K5N)\n\nMoney engine net × 5, p = 3, simple P&L. stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $. "
  "Years: 2025-01-01…12-31, 2026-01-01…12-04. Flat = K0's 2025 stretch without a new high (exit 10.05–31.12.2025). Quartile edges from the pooled K0 trades of both years.\n\n")

# ---------- months ----------
for b, rows in B.items():
    for y in ("2025", "2026"):
        m = L.metrics(rows, y)
        P(f"## {b} {y} — year: {L.line(m)} · {L.costs(m)} · dd {m['dd']:.0f} $\n\n")
        P("| month | n | max d | WR % | Sharpe | st× | −× | minuses | stops n · $ | small n · $ | wins n · $ | R:R | stop % | small % | young < 30 d % | stall % | alts up ≥ q3 % | listings ≥ q3 % |\n"
          "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
        for k, q in m["mon"].items():
            sub = [r for r in rows if r["y"] == y and int(r["day"][5:7]) == k]
            n = len(sub) or 1
            P(f"| {k:02d} | {q['n']} | {q['gap']:.0f} | {q['wr']:.0f} | {q['sh']:.2f} | {q['ss']} | {q['ms']} | {q['mn']} | {q['sn']} · {q['st']:+.0f} | {q['smn']} · {q['sm']:+.0f} | "
              f"{q['wn']} · {q['w']:+.0f} | {q['rr']:.2f} | {100 * q['sn'] / max(1, q['n']):.0f} | {100 * q['smn'] / max(1, q['n']):.0f} | "
              f"{100 * sum(r['A1'] < 30 for r in sub) / n:.0f} | {100 * sum(r['stall'] for r in sub) / n:.0f} | "
              f"{100 * sum(r['br7'] >= EDGES['br7'][2] for r in sub) / n:.0f} | {100 * sum(r['G3'] >= EDGES['G3'][2] for r in sub) / n:.0f} |\n")
        P("\n")

# ---------- properties ----------
SUMM = []
BK = {}
for lab, key, kind, causal in PROPS:
    kd = "cat" if kind == "cat" else "e"
    for b, rows in B.items():
        y25 = [r for r in rows if r["y"] == "2025"]
        y26 = [r for r in rows if r["y"] == "2026"]
        keys = sorted({bucket(r, key, kd) for r in rows})
        s25 = sum(r["cl"] == "stop" for r in y25) / len(y25)
        s26 = sum(r["cl"] == "stop" for r in y26) / len(y26)
        mix = rate = 0.0
        lines = []
        for k in keys:
            a = [r for r in y25 if bucket(r, key, kd) == k]
            c = [r for r in y26 if bucket(r, key, kd) == k]
            p25, p26 = len(a) / len(y25), len(c) / len(y26)
            ca, cc = cnt(a), cnt(c)
            st25 = ca["stop"][0] / len(a) if a else 0.0
            st26 = cc["stop"][0] / len(c) if c else 0.0
            mix += (p25 - p26) * (st25 + st26) / 2
            rate += (p25 + p26) / 2 * (st25 - st26)
            BK[(b, key, k)] = (len(a), ca["stop"][0], len(c), cc["stop"][0])
            lines.append(f"| {k} | {len(a)} ({100 * p25:.0f} %) · {len(c)} ({100 * p26:.0f} %) | {ca['stop'][0]} ({100 * st25:.0f} %) · {cc['stop'][0]} ({100 * st26:.0f} %) | "
                         f"{ca['small'][0]} ({100 * ca['small'][0] / max(1, len(a)):.0f} %) · {cc['small'][0]} ({100 * cc['small'][0] / max(1, len(c)):.0f} %) | "
                         f"{avg(ca, 'win'):+.1f} · {avg(cc, 'win'):+.1f} | {avg(ca, 'stop'):+.1f} · {avg(cc, 'stop'):+.1f} | {avg(ca, 'small'):+.1f} · {avg(cc, 'small'):+.1f} | "
                         f"{sum(r['pnl'] for r in a):+.0f} · {sum(r['pnl'] for r in c):+.0f} |\n")
        fl_ = [r for r in y25 if FLAT[0] <= r["ext"] < FLAT[1]]
        sf = sum(r["cl"] == "stop" for r in fl_) / len(fl_)
        fmix = 0.0
        for k in keys:
            a = [r for r in fl_ if bucket(r, key, kd) == k]
            c = [r for r in y26 if bucket(r, key, kd) == k]
            sa = sum(r["cl"] == "stop" for r in a) / len(a) if a else 0.0
            sc = sum(r["cl"] == "stop" for r in c) / len(c) if c else 0.0
            fmix += (len(a) / len(fl_) - len(c) / len(y26)) * (sa + sc) / 2
        SUMM.append((b, lab, key, causal, 100 * (s25 - s26), 100 * mix, 100 * rate, 100 * (sf - s26), 100 * fmix))
        if b == "K0" or True:
            P(f"### {b} · {lab} (causal: {causal}) — stop-rate gap {100 * (s25 - s26):+.1f} pp = mix {100 * mix:+.1f} + within-bucket {100 * rate:+.1f}\n\n"
              "| bucket | n 2025 · 2026 (share) | stops 2025 · 2026 (rate) | small 2025 · 2026 (rate) | avg win $ 25 · 26 | avg stop $ | avg small $ | Σ $ |\n|---|---|---|---|---|---|---|---|\n")
            o.extend(lines)
            P("\n")

P("## Shift-share summary — which property's mix explains the stop-rate gap (sorted by flat mix, K0 first)\n\n"
  "mix = Σ (share 2025 − share 2026) × mean stop rate of the bucket; within = the rest. lot 2: 2026 has no lot data for 70 % of trades — its mix is an artefact.\n\n"
  "| base | property | causal | 2025 − 2026 gap pp | mix pp | within pp | flat − 2026 gap pp | flat mix pp |\n|---|---|---|---|---|---|---|---|\n")
for s in sorted(SUMM, key=lambda s: (s[0], -s[8])):
    P(f"| {s[0]} | {s[1]} | {s[3][:3]} | {s[4]:+.1f} | {s[5]:+.1f} | {s[6]:+.1f} | {s[7]:+.1f} | {s[8]:+.1f} |\n")

# ---------- step 2: flat stops vs 2026 stops ----------
P("\n## Step 2 — the 2025 flat (exit 10.05–31.12.2025) stops vs 2026 stops, per bucket\n\n"
  "lift = bucket share of stops / bucket share of trades. exp = bucket trades × the period's stop rate. P = one-sided hypergeometric (more stops than chance). "
  "Separation inside a year: stop rate in the bucket vs the rest of the same year (2025 full, flat, 2026).\n\n")
CAND = []
for b, rows in B.items():
    fl_ = [r for r in rows if r["y"] == "2025" and FLAT[0] <= r["ext"] < FLAT[1]]
    y25 = [r for r in rows if r["y"] == "2025"]
    y26 = [r for r in rows if r["y"] == "2026"]
    per = (("flat", fl_), ("2025", y25), ("2026", y26))
    tot = {nm: (len(rs), sum(r["cl"] == "stop" for r in rs), sum(r["cl"] == "small" for r in rs)) for nm, rs in per}
    P(f"### {b}: flat {tot['flat'][0]} trades · {tot['flat'][1]} stops ({100 * tot['flat'][1] / tot['flat'][0]:.1f} %) · {tot['flat'][2]} small; "
      f"2025 {tot['2025'][0]} · {tot['2025'][1]} ({100 * tot['2025'][1] / tot['2025'][0]:.1f} %); 2026 {tot['2026'][0]} · {tot['2026'][1]} ({100 * tot['2026'][1] / tot['2026'][0]:.1f} %)\n\n")
    P("| property | bucket | causal | flat: n · stops (exp.) · P · lift | 2025: n · stops (exp.) · P | 2026: n · stops (exp.) · P · lift | small flat (exp.) · 2026 (exp.) |\n|---|---|---|---|---|---|---|\n")
    for lab, key, kind, causal in PROPS:
        kd = "cat" if kind == "cat" else "e"
        for k in sorted({bucket(r, key, kd) for r in rows}):
            cells, st = [], {}
            for nm, rs in per:
                N, K, S = tot[nm]
                sub = [r for r in rs if bucket(r, key, kd) == k]
                n = len(sub)
                ks = sum(r["cl"] == "stop" for r in sub)
                km = sum(r["cl"] == "small" for r in sub)
                pv = hyp(ks, n, K, N)
                lift = (ks / K) / (n / N) if n and K else float("nan")
                st[nm] = (n, ks, n * K / N if N else 0, pv, lift, km, n * S / N if N else 0)
            f, a, c = st["flat"], st["2025"], st["2026"]
            if f[0] < 5:
                continue
            mark = " **" if f[3] <= 0.05 and f[4] >= 1.3 else ""
            P(f"| {lab} | {k}{mark} | {causal[:3]} | {f[0]} · {f[1]} ({f[2]:.1f}) · {f[3]:.3f} · {f[4]:.2f} | {a[0]} · {a[1]} ({a[2]:.1f}) · {a[3]:.3f} | "
              f"{c[0]} · {c[1]} ({c[2]:.1f}) · {c[3]:.3f} · {c[4]:.2f} | {f[5]} ({f[6]:.1f}) · {c[5]} ({c[6]:.1f}) |\n")
            CAND.append(dict(base=b, prop=lab, key=key, bucket=k, causal=causal, flat=f, y25=a, y26=c))
    P("\n")

# candidate causes: stop-rich in the flat (P ≤ 0,05, lift ≥ 1,3)
P("## Step 2 — candidate causes (flat P ≤ 0,05 and lift ≥ 1,3): do they separate inside 2025 AND inside 2026, and how much of the year gap their mix explains\n\n"
  "| base | property · bucket | causal | flat n · stops (exp.) · lift | 2025 P | 2026 n · stops (exp.) · P · lift | share of trades 2025 → 2026 | verdict |\n|---|---|---|---|---|---|---|---|\n")
for c in CAND:
    f, a, z = c["flat"], c["y25"], c["y26"]
    if not (f[3] <= 0.05 and f[4] >= 1.3):
        continue
    n25 = sum(1 for r in B[c["base"]] if r["y"] == "2025")
    n26 = sum(1 for r in B[c["base"]] if r["y"] == "2026")
    sep26 = z[4] >= 1.3 and z[1] > z[2]
    v = ("both years" if sep26 and z[3] <= 0.10 else "2026 same sign, not sig." if sep26 else "2025 only")
    P(f"| {c['base']} | {c['prop']} · {c['bucket']} | {c['causal'][:3]} | {f[0]} · {f[1]} ({f[2]:.1f}) · {f[4]:.2f} | {a[3]:.3f} | {z[0]} · {z[1]} ({z[2]:.1f}) · {z[3]:.3f} · {z[4]:.2f} | "
      f"{100 * a[0] / n25:.0f} % → {100 * z[0] / n26:.0f} % | {v} |\n")
open(OUT, "w").write("".join(o))
if JOUT:
    json.dump({"edges": EDGES, "cand": [dict(c, flat=list(c["flat"]), y25=list(c["y25"]), y26=list(c["y26"])) for c in CAND]}, open(JOUT, "w"))
print("written", OUT, len(o))
