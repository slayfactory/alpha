#!/usr/bin/env python3
"""TK-946 (P-42, prereg PS-1218): causes and causal regime versions of the small-loss pause (A) and the OI-down skip (B), the lever
«stop on the coin ≤ 90 d → ×1,5» through В-261 stages 2–3 (C), the pause after a stop by all three cost lines (D). No engine run.

  python analyze.py <rows-2025.csv> <rows-2026.csv> <tk906 trades.csv> <hourly.npz> <fund dir> <metrics dir> <out.md>

Trades = TK-917 dumps (K0 / K5N / K0N, cell none, $ at 500 $ margin, lev 5, p = 3). Classes: st = stop exit, sm = non-stop ≤ 0 $, w > 0 $.
Every regime feature uses data closed before the entry: hour index H = the last closed hour; funding = last print ≤ end of H (8-h equivalent);
majors OI = last 5-min metrics row ≤ end of H. Coin history = shadow history of the same base (TK-945).
"""
import csv
import io
import itertools
import math
import os
import sys
import zipfile
from collections import defaultdict
from datetime import datetime, timezone

import numpy as np

DAY, HMS = 86400000, 3600000
SPAN = {"2025": ("2025-01-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-05")}
BASES = ["K0", "K5N", "K0N"]
VB = ["K0", "K5N"]
CELL = {"c0": "K0", "c5n": "K5N", "cn": "K0N"}
MAJ = ["BTCUSDT", "ETHUSDT", "SOLUSDT", "XRPUSDT", "DOGEUSDT"]
RNG = np.random.default_rng(946)
ND = 10000


def ms(d):
    return int(datetime.fromisoformat(d).replace(tzinfo=timezone.utc).timestamp() * 1000)


def f1(x):
    return f"{x:+.1f}".replace(".", ",").replace("-", "−")


def f0(x):
    return f"{x:+.0f}".replace("-", "−")


def cls(r):
    return "st" if r["kind"] == "stop" else ("sm" if r["pnl"] <= 0 else "w")


# ---------------------------------------------------------------- inputs
def load(p25, p26, p906):
    rows = []
    for p in (p25, p26):
        for r in csv.DictReader(open(p, encoding="utf-8")):
            if r["cell"] != "none":
                continue
            rows.append(dict(year=r["year"], base=r["base"], sym=r["sym"], day=r["day"], ent=int(r["ent"]), ext=int(r["ext"]), kind=r["kind"],
                             pnl=float(r["pnl"]), s1=r["s1"] == "1", rep=r["rep"] == "1", oiup=r["oiup"] == "1", oidn=r["oidn"] == "1", p5=float(r["p5"]),
                             p60=float(r["p60"]) if r["p60"] not in ("", "nan") else float("nan")))
    j = {}
    for r in csv.DictReader(open(p906, encoding="utf-8")):
        if r["cell"] in CELL:
            j[(CELL[r["cell"]], r["sym"], int(r["ent"]))] = r
    miss = 0
    for r in rows:
        x = j.get((r["base"], r["sym"], r["ent"]))
        if x is None:
            miss += 1
            x = {}

        def num(k):
            try:
                return float(x.get(k, ""))
            except ValueError:
                return float("nan")
        r["lot2"] = x.get("lot2", "")
        r["age_d"], r["h3"], r["l685"], r["m3"] = num("age_d"), num("h3"), num("l685_n"), num("m3")
    return rows, miss


def hourly(path):
    z = np.load(path)
    syms = [str(s) for s in z["syms"]]
    C = z["close"].astype(np.float64)
    t0 = int(z["t0"])
    # forward fill along hours (a coin's last close stays valid until a new bar)
    for i in range(C.shape[0]):
        row = C[i]
        ok = np.isfinite(row)
        idx = np.where(ok, np.arange(len(row)), 0)
        np.maximum.accumulate(idx, out=idx)
        f = row[idx]
        f[(np.arange(len(row)) - idx > 24) | (np.cumsum(ok) == 0)] = np.nan  # stale > 24 h (delisted / halted) → undefined
        C[i] = f
    return syms, C, t0


def fund_grid(fdir, syms, nh, t0):
    """coins × hours: last funding print (8-h equivalent rate) with time ≤ end of the hour; NaN if none in the last 24 h."""
    F = np.full((len(syms), nh), np.nan)
    for i, s in enumerate(syms):
        p = f"{fdir}/{s}.tsv"
        if not os.path.exists(p):
            continue
        pr = [ln.split("\t") for ln in open(p) if ln.strip()]
        ts = np.array([int(a) for a, _ in pr], np.int64)
        rt = np.array([float(b) for _, b in pr])
        if len(ts) < 2:
            continue
        iv = np.diff(ts, prepend=ts[0] - 8 * HMS) / HMS
        iv = np.clip(np.round(iv), 1, 8)
        r8 = rt * 8 / iv
        hend = t0 + (np.arange(nh) + 1) * HMS
        k = np.searchsorted(ts, hend, side="right") - 1
        ok = (k >= 0) & (hend - ts[np.maximum(k, 0)] <= DAY)
        F[i] = np.where(ok, r8[np.maximum(k, 0)], np.nan)
    return F


def majors_oi(mdir, nh, t0):
    """hours → Σ OI value of the 5 majors at the last 5-min row ≤ end of the hour (NaN if a major is missing)."""
    tot = np.zeros(nh)
    have = np.zeros(nh, int)
    for s in MAJ:
        v = np.full(nh, np.nan)
        d = f"{mdir}/{s}"
        if not os.path.isdir(d):
            continue
        pts = []
        for fn in sorted(os.listdir(d)):
            if not fn.endswith(".zip"):
                continue
            with zipfile.ZipFile(f"{d}/{fn}") as zf:
                for nm in zf.namelist():
                    for r in csv.DictReader(io.TextIOWrapper(zf.open(nm), encoding="utf-8")):
                        try:
                            t = int(datetime.strptime(r["create_time"], "%Y-%m-%d %H:%M:%S").replace(tzinfo=timezone.utc).timestamp() * 1000)
                            pts.append((t, float(r["sum_open_interest_value"])))
                        except (ValueError, KeyError):
                            pass
        pts.sort()
        ts = np.array([a for a, _ in pts], np.int64)
        vv = np.array([b for _, b in pts])
        hend = t0 + (np.arange(nh) + 1) * HMS
        k = np.searchsorted(ts, hend, side="right") - 1
        ok = (k >= 0) & (hend - ts[np.maximum(k, 0)] <= 6 * HMS)
        v = np.where(ok, vv[np.maximum(k, 0)], np.nan)
        tot += np.nan_to_num(v)
        have += np.isfinite(v)
    return np.where(have == len(MAJ), tot, np.nan)


def regime(rows, syms, C, t0, F, OI):
    si = {s: i for i, s in enumerate(syms)}
    nh = C.shape[1]

    def ret(k):
        out = np.full_like(C, np.nan)
        out[:, k:] = C[:, k:] / C[:, :-k] - 1
        return out
    r7, r30 = ret(168), ret(720)
    with np.errstate(all="ignore"):
        br7 = np.nanmean(np.where(np.isfinite(r7), (r7 > 0).astype(float), np.nan), axis=0)
        med7 = np.nanmedian(r7, axis=0)
        med30 = np.nanmedian(r30, axis=0)
        mfund = np.nanmedian(F, axis=0)
        fneg = np.nanmean(np.where(np.isfinite(F), (F < 0.0001 - 1e-12).astype(float), np.nan), axis=0)  # PS-1222 R10
    b = si["BTCUSDT"]
    bc = C[b]
    bma30 = np.full(nh, np.nan)
    cs = np.concatenate([[0], np.cumsum(np.nan_to_num(bc))])
    bma30[719:] = (cs[720:] - cs[:-720]) / 720
    oi7 = np.full(nh, np.nan)
    oi7[168:] = OI[168:] / OI[:-168] - 1
    for r in rows:
        H = r["ent"] // HMS - t0 // HMS - 1
        r["H"] = H
        i = si.get(r["sym"])
        r["btc7"] = bc[H] / bc[H - 168] - 1
        r["btc30"] = bc[H] / bc[H - 720] - 1
        r["btcma"] = bc[H] / bma30[H] - 1
        r["br7"], r["med7"], r["med30"], r["mfund"], r["oi7"] = br7[H], med7[H], med30[H], mfund[H], oi7[H]
        r["fneg"] = fneg[H]
        r["c7"] = r7[i, H] if i is not None else float("nan")
        r["cfund"] = F[i, H] if i is not None else float("nan")
    # R9: share of OI-down entries among the K0 entries of the previous 7 days
    k0 = sorted((r["ent"], r["oidn"]) for r in rows if r["base"] == "K0")
    ts = np.array([a for a, _ in k0], np.int64)
    od = np.concatenate([[0], np.cumsum([1 if b_ else 0 for _, b_ in k0])])
    for r in rows:
        a, e = np.searchsorted(ts, r["ent"] - 7 * DAY, "left"), np.searchsorted(ts, r["ent"], "left")
        r["odshare"] = (od[e] - od[a]) / (e - a) if e > a else float("nan")
    med9 = float(np.nanmedian([r["odshare"] for r in rows if r["base"] == "K0"]))
    for r in rows:
        r["R1"], r["R2"], r["R3"] = r["btc7"] > 0, r["btc30"] > 0, r["btcma"] > 0
        r["R4"], r["R5"], r["R6"] = r["br7"] > 0.5, r["med7"] > 0, r["med30"] > 0
        r["R7"], r["R8"], r["R9"] = r["mfund"] > 0.0001, r["oi7"] > 0, r["odshare"] > med9
    med10 = float(np.nanmedian([r["fneg"] for r in rows if r["base"] == "K0"]))
    for r in rows:
        r["R10"] = r["fneg"] > med10
    return med9, med10


def history(rs):
    rs.sort(key=lambda r: r["ent"])
    byc = defaultdict(list)
    for r in rs:
        byc[r["sym"]].append(r)
    for r in rs:
        e = r["ent"]
        hs = sorted((x for x in byc[r["sym"]] if x["ext"] < e), key=lambda x: x["ext"])
        st = [x for x in hs if x["kind"] == "stop"]
        r["st7"] = any(e - x["ext"] <= 7 * DAY for x in st)
        r["st30"] = any(e - x["ext"] <= 30 * DAY for x in st)
        r["st90"] = any(e - x["ext"] <= 90 * DAY for x in st)
        r["st8_90"] = any(7 * DAY < e - x["ext"] <= 90 * DAY for x in st)
        r["stever"] = bool(st)
        last = hs[-1] if hs else None
        r["c7sm"] = last is not None and last["kind"] != "stop" and last["pnl"] <= 0 and e - last["ext"] <= 7 * DAY
        r["L_lot2"] = last["lot2"] if last is not None else ""
        r["L_h"] = (e - last["ext"]) / HMS if last is not None else float("nan")
        r["L_usd"] = last["pnl"] if last is not None else float("nan")
        r["L_kind"] = last["kind"] if last is not None else ""
    return rs


# ---------------------------------------------------------------- metrics
def curve(rs, fac, y):
    a, b = (ms(x) for x in SPAN[y])
    cum = peak = dd = 0.0
    last, gap, nh = a, 0, 0
    hm = defaultdict(int)
    pk_t, ep = a, (a, a, 0.0)
    for r, f in sorted(zip(rs, fac), key=lambda z: z[0]["ext"]):
        if f == 0:
            continue
        cum += r["pnl"] * f
        if cum > peak + 1e-9:
            gap = max(gap, r["ext"] - last)
            peak, last, pk_t = cum, r["ext"], r["ext"]
            nh += 1
            hm[datetime.fromtimestamp(r["ext"] / 1000, timezone.utc).strftime("%m")] += 1
        if peak - cum > dd:
            dd = peak - cum
            ep = (pk_t, r["ext"], dd)
    gap = max(gap, b - last)
    return nh, gap / DAY, dd, hm, ep


def lines(rs, fac):
    o = {"st": [0, 0.0], "sm": [0, 0.0], "w": [0, 0.0]}
    for r, f in zip(rs, fac):
        if f == 0:
            continue
        c = o[cls(r)]
        c[0] += 1
        c[1] += r["pnl"] * f
    return o


def stat(rs, fac, y):
    L = lines(rs, fac)
    nh, gap, dd, hm, ep = curve(rs, fac, y)
    return dict(L=L, S=sum(v[1] for v in L.values()), nh=nh, gap=gap, dd=dd, hm=hm, ep=ep, n=sum(1 for f in fac if f != 0))


def months(rs, fac):
    m = defaultdict(lambda: {"st": [0, 0.0], "sm": [0, 0.0], "w": [0, 0.0]})
    for r, f in zip(rs, fac):
        if f == 0:
            continue
        c = m[r["day"][5:7]][cls(r)]
        c[0] += 1
        c[1] += r["pnl"] * f
    return m


def rand_skip(rs, mask):
    """random removal of the same count: expected st / sm / w cut, mean ΔΣ, P(random ΔΣ ≥ actual)."""
    pn = np.array([r["pnl"] for r in rs])
    k = int(mask.sum())
    n = len(pn)
    if k == 0:
        return dict(k=0, d=0.0, rd=0.0, ex=0.0, P=1.0, est=0.0, esm=0.0, ew=0.0)
    d = -pn[mask].sum()
    keys = RNG.random((ND, n))
    sel = np.argpartition(keys, k, axis=1)[:, :k]
    rd = -pn[sel].sum(axis=1)
    c = [cls(r) for r in rs]
    fr = {x: sum(1 for q in c if q == x) / n for x in ("st", "sm", "w")}
    return dict(k=k, d=d, rd=rd.mean(), ex=d - rd.mean(), P=float((rd >= d).mean()), est=fr["st"] * k, esm=fr["sm"] * k, ew=fr["w"] * k)


def rand_boost(rs, fac, mask, mult=1.5):
    """random ×mult of the same count among the trades the factor keeps; Δ vs the factor alone."""
    pn = np.array([r["pnl"] for r in rs]) * np.array(fac)
    kept = np.where(np.array(fac) != 0)[0]
    bm = mask & (np.array(fac) != 0)
    k = int(bm.sum())
    d = (mult - 1) * pn[bm].sum()
    if k == 0:
        return dict(k=0, d=0.0, ex=0.0, P=1.0)
    keys = RNG.random((ND, len(kept)))
    sel = kept[np.argpartition(keys, k, axis=1)[:, :k]]
    rd = (mult - 1) * pn[sel].sum(axis=1)
    return dict(k=k, d=d, ex=d - rd.mean(), P=float((rd >= d).mean()))


def ln3(s):
    L = s["L"]
    return f"{L['st'][0]} · {f1(L['st'][1])} | {L['sm'][0]} · {f1(L['sm'][1])} | {L['w'][0]} · {f1(L['w'][1])}"


def cmp_row(lab, y, s0, s1):
    L0, L1 = s0["L"], s1["L"]
    return (f"| {lab} | {y} | {s1['n']} | {L1['st'][0]} · {f1(L1['st'][1])} ({L1['st'][0] - L0['st'][0]:+d}) | {L1['sm'][0]} · {f1(L1['sm'][1])} ({L1['sm'][0] - L0['sm'][0]:+d}) | "
            f"{L1['w'][0]} · {f1(L1['w'][1])} ({L1['w'][0] - L0['w'][0]:+d}) | {f1(s1['S'])} ({f1(s1['S'] - s0['S'])}) | {s0['nh']} → {s1['nh']} | {s0['gap']:.0f} → {s1['gap']:.0f} | {s0['dd']:.0f} → {s1['dd']:.0f} |")


HDR = ("| variant | year | trades | stops n · $ (Δn) | small losses n · $ (Δn) | wins n · $ (Δn) | Σ $ (Δ) | new highs | longest d w/o high | dd $ |\n"
       "|---|---|---|---|---|---|---|---|---|---|")


def month_table(W, rs, f0_, f1_, title):
    m0, m1 = months(rs, f0_), months(rs, f1_)
    y = rs[0]["year"]
    h0, h1 = curve(rs, f0_, y)[3], curve(rs, f1_, y)[3]
    W.append(f"\n{title}\n")
    W.append("| month | stops n · $ base → var | small losses n · $ base → var | wins n · $ base → var | Σ $ base → var | new highs base → var |")
    W.append("|---|---|---|---|---|---|")
    pos = neg = 0
    for mo in sorted(m0):
        a, b = m0[mo], m1.get(mo, {"st": [0, 0.0], "sm": [0, 0.0], "w": [0, 0.0]})
        sa, sb = sum(v[1] for v in a.values()), sum(v[1] for v in b.values())
        pos += sb - sa > 0.05
        neg += sb - sa < -0.05
        W.append(f"| {mo} | {a['st'][0]} · {f0(a['st'][1])} → {b['st'][0]} · {f0(b['st'][1])} | {a['sm'][0]} · {f0(a['sm'][1])} → {b['sm'][0]} · {f0(b['sm'][1])} | "
                 f"{a['w'][0]} · {f0(a['w'][1])} → {b['w'][0]} · {f0(b['w'][1])} | {f0(sa)} → {f0(sb)} | {h0.get(mo, 0)} → {h1.get(mo, 0)} |")
    W.append(f"\nmonths Δ$ > 0 / < 0: {pos} / {neg}")
    return pos, neg


def trade_list(W, rs, mask, lab, extra=lambda r: ""):
    xs = [r for r, m in zip(rs, mask) if m]
    W.append(f"\n{lab} ({len(xs)}): " + "; ".join(f"{r['day'][5:]} {r['sym'][:-4]} {r['kind']} {f1(r['pnl'])}{extra(r)}" for r in sorted(xs, key=lambda r: r["ent"])))


# ---------------------------------------------------------------- main
def main():
    p25, p26, p906, phr, fdir, mdir, out = sys.argv[1:8]
    rows, miss = load(p25, p26, p906)
    syms, C, t0 = hourly(phr)
    F = fund_grid(fdir, syms, C.shape[1], t0)
    OI = majors_oi(mdir, C.shape[1], t0)
    med9, med10 = regime(rows, syms, C, t0, F, OI)
    W = []
    w = W.append
    w(f"# TK-946 tables (prereg PS-1218)\n\nJoin: {len(rows)} trade rows, TK-906 missing {miss}. R9 cut (pooled K0 median share of OI-down entries, prev 7 d) = {med9:.3f}; R10 cut (PS-1222, share of coins with funding < 0,01 %) = {med10:.3f}.")
    nanc = {k: sum(1 for r in rows if not (r[k] == r[k])) for k in ("btc7", "btc30", "btcma", "br7", "med7", "med30", "mfund", "oi7", "odshare", "c7", "age_d")}
    w(f"Undefined features (rows): {nanc}")
    D = {}
    for b in BASES:
        rs = history([r for r in rows if r["base"] == b])
        for y in ("2025", "2026"):
            D[(b, y)] = [r for r in rs if r["year"] == y]
    base = {k: stat(v, [1.0] * len(v), k[1]) for k, v in D.items()}
    w("\n## Gates: base Σ = TK-904 / TK-903 / TK-945\n")
    for (b, y), exp in {("K0", "2025"): 539.7, ("K0", "2026"): 666.5, ("K5N", "2025"): 346.9, ("K5N", "2026"): 1014.5, ("K0N", "2025"): 744.5, ("K0N", "2026"): 724.4}.items():
        s = base[(b, y)]["S"]
        w(f"- {b} {y} Σ {f1(s)} (expected {f1(exp)}) {'PASS' if abs(s - exp) < 0.1 else 'FAIL'}; stops {base[(b, y)]['L']['st'][0]}, small {base[(b, y)]['L']['sm'][0]}, wins {base[(b, y)]['L']['w'][0]}")
    for (b, y), exp in {("K0", "2025"): (10, 62), ("K5N", "2025"): (6, 44)}.items():
        rs = D[(b, y)]
        cut = sum(1 for r in rs if r["c7sm"] and r["kind"] == "stop")
        w(f"- C7 {b} {y}: stops cut {cut} of {base[(b, y)]['L']['st'][0]} (TK-945 {exp[0]} of {exp[1]}) {'PASS' if (cut, base[(b, y)]['L']['st'][0]) == exp else 'FAIL'}")

    # ------------------------------------------------ D. pause after a stop, all three lines
    w("\n## D. Pause after a stop — stops / small losses / wins per year (and month below), vs random removal of the same count\n")
    DV = [("D7", "stop on the coin ≤ 7 d → skip", "st7"), ("D30", "≤ 30 d", "st30"), ("D90", "≤ 90 d", "st90"), ("Dever", "ever (permanent)", "stever")]
    for b in VB:
        w(f"\n### {b}\n")
        w(HDR)
        for y in ("2025", "2026"):
            w(cmp_row("base", y, base[(b, y)], base[(b, y)]))
            for k, lab, fk in DV:
                rs = D[(b, y)]
                fac = [0.0 if r[fk] else 1.0 for r in rs]
                w(cmp_row(f"{k} {lab}", y, base[(b, y)], stat(rs, fac, y)))
        w("\nRemoved vs random removal of the same count (expected stops / small losses / wins removed; excess $ = ΔΣ − random ΔΣ; P = share of random ≥ actual):\n")
        w("| variant | year | removed | stops removed (exp) | small removed (exp) | wins removed (exp) | ΔΣ | random ΔΣ | excess | P |")
        w("|---|---|---|---|---|---|---|---|---|---|")
        for y in ("2025", "2026"):
            rs = D[(b, y)]
            for k, lab, fk in DV:
                m = np.array([r[fk] for r in rs])
                q = rand_skip(rs, m)
                rm = [r for r, x in zip(rs, m) if x]
                w(f"| {k} | {y} | {q['k']} | {sum(cls(r) == 'st' for r in rm)} ({q['est']:.1f}) | {sum(cls(r) == 'sm' for r in rm)} ({q['esm']:.1f}) | {sum(cls(r) == 'w' for r in rm)} ({q['ew']:.1f}) | "
                  f"{f1(q['d'])} | {f1(q['rd'])} | **{f1(q['ex'])}** | {q['P']:.3f} |")
    for b in VB:
        for y in ("2025", "2026"):
            rs = D[(b, y)]
            for k, lab, fk in DV[:3]:
                month_table(W, rs, [1.0] * len(rs), [0.0 if r[fk] else 1.0 for r in rs], f"#### D months {b} {y} {k} ({lab})")

    # ------------------------------------------------ A. small-loss pause: causes
    w("\n## A. Small-loss pause (C7) — causes: the C7 trades split by each attribute (n · stops (expected at base rate) · small · wins · Σ $)\n")
    condA = [("lossLot2", "loss trade had lot 2 filled", lambda r: r["L_lot2"] == "1"), ("lossLot1", "loss trade lot 2 not filled", lambda r: r["L_lot2"] == "0"),
             ("h24", "≤ 24 h since the loss", lambda r: r["L_h"] <= 24), ("h24+", "> 24 h since the loss", lambda r: r["L_h"] > 24),
             ("big", "loss ≤ −3 $", lambda r: r["L_usd"] <= -3), ("tiny", "loss > −3 $", lambda r: r["L_usd"] > -3),
             ("oidn", "OI down at entry", lambda r: r["oidn"]), ("oiup", "OI up at entry", lambda r: r["oiup"]),
             ("p5cs", "premium crowded short (P5 ×1,5)", lambda r: r["p5"] == 1.5), ("p5n", "premium not crowded short", lambda r: r["p5"] != 1.5),
             ("young", "coin age ≤ 90 d", lambda r: r["age_d"] <= 90), ("old", "coin age > 90 d", lambda r: r["age_d"] > 90),
             ("c7up", "coin 7-d return > 0", lambda r: r["c7"] > 0), ("c7dn", "coin 7-d return ≤ 0", lambda r: r["c7"] <= 0)]
    for k in range(1, 10):
        condA.append((f"R{k}", f"R{k}", lambda r, k=k: r[f"R{k}"]))
        condA.append((f"¬R{k}", f"not R{k}", lambda r, k=k: not r[f"R{k}"]))
    w("R1 BTC 7-d > 0 · R2 BTC 30-d > 0 · R3 BTC > 30-d mean · R4 alt breadth 7-d > 0,5 · R5 median coin 7-d > 0 · R6 median coin 30-d > 0 · R7 median funding (8-h eq.) > 0,01 % · R8 majors OI 7-d > 0 · R9 OI-down share of prev-7-d K0 entries > median\n")
    w("| attribute | K0 2025 | K0 2026 | K5N 2025 | K5N 2026 |")
    w("|---|---|---|---|---|")

    def grp(rs, sel):
        br = sum(r["kind"] == "stop" for r in rs) / len(rs)
        g = [r for r in rs if sel(r)]
        return f"{len(g)} · {sum(cls(r) == 'st' for r in g)} ({br * len(g):.1f}) · {sum(cls(r) == 'sm' for r in g)} · {sum(cls(r) == 'w' for r in g)} · {f0(sum(r['pnl'] for r in g))}"
    w("| all C7 | " + " | ".join(grp(D[(b, y)], lambda r: r["c7sm"]) for b in VB for y in ("2025", "2026")) + " |")
    for k, lab, fn in condA:
        w(f"| {lab} | " + " | ".join(grp(D[(b, y)], lambda r, fn=fn: r["c7sm"] and fn(r)) for b in VB for y in ("2025", "2026")) + " |")
    w("\nShare of all K0 trades with the attribute (regime prevalence by year): " + "; ".join(
        f"{lab} {sum(fn(r) for r in D[('K0', '2025')]) / len(D[('K0', '2025')]) * 100:.0f} % / {sum(fn(r) for r in D[('K0', '2026')]) / len(D[('K0', '2026')]) * 100:.0f} %"
        for k, lab, fn in condA if k.startswith("R") or k in ("oidn", "oiup", "young", "c7up", "p5cs")))
    for b in VB:
        for y in ("2025", "2026"):
            rs = D[(b, y)]
            trade_list(W, rs, [r["c7sm"] and r["kind"] == "stop" for r in rs], f"\nC7 stops {b} {y}",
                       lambda r: f" [loss {f1(r['L_usd'])} {r['L_h']:.0f} h lot2 {r['L_lot2'] or '?'}; oi{'↓' if r['oidn'] else ('↑' if r['oiup'] else '·')} p5 {r['p5']} age {r['age_d']:.0f} c7 {r['c7'] * 100:+.0f} % btc7 {r['btc7'] * 100:+.1f} % br {r['br7']:.2f}]")

    # A selection
    def sweep(trig, conds, sel_b, sel_y, W, title):
        W.append(f"\n{title}\n")
        W.append("| variant | K0 2025 removed · st (exp) · sm (exp) · w (exp) · excess $ · P | K0 2026 … | K5N 2025 … | K5N 2026 … |")
        W.append("|---|---|---|---|---|")
        res = {}
        for k, lab, fn in conds:
            cells = []
            for b in VB:
                for y in ("2025", "2026"):
                    rs = D[(b, y)]
                    m = np.array([bool(trig(r) and fn(r)) for r in rs])
                    q = rand_skip(rs, m)
                    rm = [r for r, x in zip(rs, m) if x]
                    q["st"], q["sm"], q["w"] = (sum(cls(r) == c for r in rm) for c in ("st", "sm", "w"))
                    res[(k, b, y)] = q
                    cells.append(f"{q['k']} · {q['st']} ({q['est']:.1f}) · {q['sm']} ({q['esm']:.1f}) · {q['w']} ({q['ew']:.1f}) · {f1(q['ex'])} · {q['P']:.2f}")
            W.append(f"| {lab} | " + " | ".join(cells) + " |")
        best = max(conds, key=lambda c: res[(c[0], sel_b, sel_y)]["ex"])
        return best, res

    condA_all = [("all", "C7 plain", lambda r: True)] + condA
    bestA, resA = sweep(lambda r: r["c7sm"], condA_all, "K0", "2025", W, "### A. Sweep: skip if C7 AND attribute (selection year 2025 K0 by excess $)")
    oy = "2026"
    passA = (resA[(bestA[0], "K0", oy)]["ex"] >= 0 and resA[(bestA[0], "K5N", oy)]["ex"] >= 0 and resA[(bestA[0], "K0", oy)]["st"] >= resA[(bestA[0], "K0", oy)]["est"]
             and resA[(bestA[0], "K5N", "2025")]["ex"] > 0)
    w(f"\n**A selected on 2025 K0: «{bestA[1]}»; check 2026 → {'PASS' if passA else 'FAIL'}** (rule PS-1218 A).")
    bestA2 = max(condA_all, key=lambda c: resA[(c[0], "K0", "2026")]["ex"])
    w(f"Reverse: selected on 2026 K0: «{bestA2[1]}» → 2025 K0 excess {f1(resA[(bestA2[0], 'K0', '2025')]['ex'])}, K5N {f1(resA[(bestA2[0], 'K5N', '2025')]['ex'])}.")
    for sel in (bestA, bestA2):
        w(f"\n### A. «{sel[1]}» per year\n")
        w(HDR)
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                fac = [0.0 if (r["c7sm"] and sel[2](r)) else 1.0 for r in rs]
                w(cmp_row(f"{b} C7 ∧ {sel[0]}", y, base[(b, y)], stat(rs, fac, y)))
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                month_table(W, rs, [1.0] * len(rs), [0.0 if (r["c7sm"] and sel[2](r)) else 1.0 for r in rs], f"#### A months {b} {y} C7 ∧ {sel[0]}")

    # ------------------------------------------------ B. OI-down skip by regime
    w("\n## B. OI-down skip (L4) — causes: OI-down trades split by regime flag (n · stops (exp) · small · wins · Σ $)\n")
    w("| flag | K0 2025 | K0 2026 | K5N 2025 | K5N 2026 |")
    w("|---|---|---|---|---|")
    w("| all OI-down | " + " | ".join(grp(D[(b, y)], lambda r: r["oidn"]) for b in VB for y in ("2025", "2026")) + " |")
    condB = [c for c in condA if c[0].startswith("R") or c[0].startswith("¬R")]
    for k, lab, fn in condB:
        w(f"| {lab} | " + " | ".join(grp(D[(b, y)], lambda r, fn=fn: r["oidn"] and fn(r)) for b in VB for y in ("2025", "2026")) + " |")
    condB_all = [("all", "L4 plain", lambda r: True)] + condB
    bestB, resB = sweep(lambda r: r["oidn"], condB_all, "K0", "2026", W, "### B. Sweep: skip if OI-down AND flag (selection year 2026 K0 by excess $)")
    plain26 = resB[("all", "K5N", "2026")]["st"]
    passB = resB[(bestB[0], "K0", "2025")]["ex"] >= 0 and resB[(bestB[0], "K5N", "2025")]["ex"] >= 0 and resB[(bestB[0], "K5N", "2026")]["st"] >= plain26 / 2
    w(f"\n**B selected on 2026 K0: «{bestB[1]}»; check 2025 → {'PASS' if passB else 'FAIL'}** (rule PS-1218 B; plain L4 K5N 2026 stops cut {plain26}).")
    bestB2 = max(condB_all, key=lambda c: resB[(c[0], "K0", "2025")]["ex"])
    w(f"Reverse: selected on 2025 K0: «{bestB2[1]}» → 2026 K0 excess {f1(resB[(bestB2[0], 'K0', '2026')]['ex'])}, K5N {f1(resB[(bestB2[0], 'K5N', '2026')]['ex'])}.")
    for sel in (bestB, bestB2):
        w(f"\n### B. «{sel[1]}» per year\n")
        w(HDR)
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                fac = [0.0 if (r["oidn"] and sel[2](r)) else 1.0 for r in rs]
                w(cmp_row(f"{b} OI↓ ∧ {sel[0]}", y, base[(b, y)], stat(rs, fac, y)))
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                month_table(W, rs, [1.0] * len(rs), [0.0 if (r["oidn"] and sel[2](r)) else 1.0 for r in rs], f"#### B months {b} {y} OI↓ ∧ {sel[0]}")

    # ------------------------------------------------ C. L9 stages 2–3
    w("\n## C. «Stop on the coin ≤ 90 d → ×1,5» (L9): dd mechanism, fixes, В-261 stages 2–3\n")
    LEV = [("S1", lambda r: 1.5 if r["s1"] else 1.0), ("R30", lambda r: 1.5 if r["rep"] else 1.0), ("O3skip", lambda r: 0.0 if r["oidn"] else 1.0),
           ("O3up", lambda r: 1.5 if r["oiup"] else 1.0), ("P5", lambda r: r["p5"])]

    def l9c_mask(rs, base_mask):
        out = []
        boosted = [r for r, m in zip(rs, base_mask) if m]
        for r, m in zip(rs, base_mask):
            out.append(bool(m) and not any(x is not r and x["ent"] < r["ent"] < x["ext"] for x in boosted))
        return out
    L9V = [("L9", 1.5, lambda rs: [r["st90"] for r in rs]), ("L9a ×1,25", 1.25, lambda rs: [r["st90"] for r in rs]),
           ("L9b 8–90 d", 1.5, lambda rs: [r["st8_90"] for r in rs]), ("L9c no other boosted open", 1.5, lambda rs: l9c_mask(rs, [r["st90"] for r in rs]))]
    w("### C1. dd episode of K0 2025 / each base-year with L9: boosted trades inside the worst dd (peak → trough)\n")
    for b in VB:
        for y in ("2025", "2026"):
            rs = D[(b, y)]
            m = [r["st90"] for r in rs]
            fac = [1.5 if x else 1.0 for x in m]
            s = stat(rs, fac, y)
            a, z, dd = s["ep"]
            ins = [r for r, x in zip(rs, m) if x and a < r["ext"] <= z]
            w(f"- {b} {y}: dd {base[(b, y)]['dd']:.0f} → {dd:.0f}, episode {datetime.fromtimestamp(a / 1000, timezone.utc):%d.%m} → {datetime.fromtimestamp(z / 1000, timezone.utc):%d.%m}; boosted inside {len(ins)}: "
              + "; ".join(f"{r['day'][5:]} {r['sym'][:-4]} {r['kind']} {f1(r['pnl'])} (+{f1(0.5 * r['pnl'])})" for r in ins))
    w("\n### C2. Stage 1 recap + fixes (alone): per year\n")
    w(HDR)
    for b in VB:
        for y in ("2025", "2026"):
            rs = D[(b, y)]
            for nm, mult, mk in L9V:
                m = mk(rs)
                w(cmp_row(f"{b} {nm}", y, base[(b, y)], stat(rs, [mult if x else 1.0 for x in m], y)))
    w("\n### C3. Stage 2 — L9 (and fixes) on top of each single lever: ΔΣ of adding L9 · dd lever → lever+L9 · Δ stops $ / small $ / wins $ · excess over random ×1,5 (P)\n")
    w("| lever | variant | K0 2025 | K0 2026 | K5N 2025 | K5N 2026 | pass |")
    w("|---|---|---|---|---|---|---|")
    stage2 = defaultdict(lambda: True)
    for li in range(len(LEV)):
        ln_, lf = LEV[li]
        for nm, mult, mk in L9V:
            cells, ok = [], True
            for b in VB:
                for y in ("2025", "2026"):
                    rs = D[(b, y)]
                    f0_ = [lf(r) for r in rs]
                    m = mk(rs)
                    f1_ = [a * (mult if x else 1.0) for a, x in zip(f0_, m)]
                    s0, s1 = stat(rs, f0_, y), stat(rs, f1_, y)
                    q = rand_boost(rs, f0_, np.array(m), mult)
                    d = s1["S"] - s0["S"]
                    ok = ok and d > 0 and s1["dd"] <= 1.2 * s0["dd"]
                    cells.append(f"{f1(d)} · dd {s0['dd']:.0f}→{s1['dd']:.0f} · st {f0(s1['L']['st'][1] - s0['L']['st'][1])} sm {f0(s1['L']['sm'][1] - s0['L']['sm'][1])} w {f0(s1['L']['w'][1] - s0['L']['w'][1])} · ex {f0(q['ex'])} ({q['P']:.2f})")
            stage2[nm] &= ok
            w(f"| {ln_} | {nm} | " + " | ".join(cells) + f" | {'pass' if ok else 'fail'} |")
    w("\nStage-2 verdict (ΔΣ > 0 on top of every single lever, both years, K0 and K5N, dd ≤ 1,2 ×): " + "; ".join(f"{k} {'PASS' if v else 'FAIL'}" for k, v in stage2.items()))
    w("\n### C4. Stage 3 — L9 (and fixes) × all 32 lever combinations: count of combos with ΔΣ > 0 and with dd ≤ 1,2 × (of 32), per base-year\n")
    w("| variant | K0 2025 ΔΣ>0 / dd ok | K0 2026 | K5N 2025 | K5N 2026 | min ΔΣ (combo) | max ΔΣ (combo) |")
    w("|---|---|---|---|---|---|---|")
    combos = [c for k in range(len(LEV) + 1) for c in itertools.combinations(range(len(LEV)), k)]
    for nm, mult, mk in L9V:
        cells, mn, mx = [], (1e9, ""), (-1e9, "")
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                m = mk(rs)
                pos = ddok = 0
                for c in combos:
                    f0_ = [math.prod(LEV[i][1](r) for i in c) for r in rs]
                    f1_ = [a * (mult if x else 1.0) for a, x in zip(f0_, m)]
                    s0, s1 = stat(rs, f0_, y), stat(rs, f1_, y)
                    d = s1["S"] - s0["S"]
                    pos += d > 0
                    ddok += s1["dd"] <= 1.2 * s0["dd"]
                    lab = f"{b} {y} {'+'.join(LEV[i][0] for i in c) or 'none'}"
                    if d < mn[0]:
                        mn = (d, lab)
                    if d > mx[0]:
                        mx = (d, lab)
                cells.append(f"{pos} / {ddok}")
        w(f"| {nm} | " + " | ".join(cells) + f" | {f1(mn[0])} ({mn[1]}) | {f1(mx[0])} ({mx[1]}) |")
    for b in VB:
        for y in ("2025", "2026"):
            rs = D[(b, y)]
            month_table(W, rs, [1.0] * len(rs), [1.5 if r["st90"] else 1.0 for r in rs], f"#### C months {b} {y} L9 alone")
            trade_list(W, rs, [r["st90"] and r["kind"] == "stop" for r in rs], f"L9 boosted stops {b} {y}")
    # ------------------------------------------------ E. post hoc (PS-1219): coin age
    w("\n## E. Post hoc (PS-1219): split by coin age ≤ 90 d / > 90 d\n")
    w("| group | K0 2025 | K0 2026 | K5N 2025 | K5N 2026 |")
    w("|---|---|---|---|---|")
    for nm, fn in [("all trades, age ≤ 90", lambda r: r["age_d"] <= 90), ("all trades, age > 90", lambda r: r["age_d"] > 90),
                   ("C7, age ≤ 90", lambda r: r["c7sm"] and r["age_d"] <= 90), ("C7, age > 90", lambda r: r["c7sm"] and r["age_d"] > 90),
                   ("OI-down, age ≤ 90", lambda r: r["oidn"] and r["age_d"] <= 90), ("OI-down, age > 90", lambda r: r["oidn"] and r["age_d"] > 90),
                   ("C7, R10 (post hoc)", lambda r: r["c7sm"] and r["R10"]), ("C7, ¬R10", lambda r: r["c7sm"] and not r["R10"]),
                   ("OI-down, R10 (post hoc)", lambda r: r["oidn"] and r["R10"]), ("OI-down, ¬R10", lambda r: r["oidn"] and not r["R10"]),
                   ("all trades, R10", lambda r: r["R10"]),
                   ("stop ≤ 90 d (L9), age ≤ 90", lambda r: r["st90"] and r["age_d"] <= 90), ("stop ≤ 90 d (L9), age > 90", lambda r: r["st90"] and r["age_d"] > 90)]:
        w(f"| {nm} | " + " | ".join(grp(D[(b, y)], fn) for b in VB for y in ("2025", "2026")) + " |")
    EV = [("C7 ∧ age ≤ 90", lambda r: r["c7sm"] and r["age_d"] <= 90), ("OI-down ∧ age ≤ 90", lambda r: r["oidn"] and r["age_d"] <= 90),
          ("OI-down ∧ age > 90", lambda r: r["oidn"] and r["age_d"] > 90),
          ("C7 ∧ R10", lambda r: r["c7sm"] and r["R10"]), ("C7 ∧ ¬R10", lambda r: r["c7sm"] and not r["R10"]),
          ("OI-down ∧ R10", lambda r: r["oidn"] and r["R10"]), ("OI-down ∧ ¬R10", lambda r: r["oidn"] and not r["R10"])]
    w("\nSkip vs random removal (removed · st (exp) · sm (exp) · w (exp) · excess $ · P):\n")
    w("| skip | K0 2025 | K0 2026 | K5N 2025 | K5N 2026 |")
    w("|---|---|---|---|---|")
    for nm, fn in EV:
        cells = []
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                m = np.array([bool(fn(r)) for r in rs])
                q = rand_skip(rs, m)
                rm = [r for r, x in zip(rs, m) if x]
                cells.append(f"{q['k']} · {sum(cls(r) == 'st' for r in rm)} ({q['est']:.1f}) · {sum(cls(r) == 'sm' for r in rm)} ({q['esm']:.1f}) · {sum(cls(r) == 'w' for r in rm)} ({q['ew']:.1f}) · {f1(q['ex'])} · {q['P']:.2f}")
        w(f"| {nm} | " + " | ".join(cells) + " |")
    w("")
    w(HDR)
    for nm, fn in EV:
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                w(cmp_row(f"{b} {nm}", y, base[(b, y)], stat(rs, [0.0 if fn(r) else 1.0 for r in rs], y)))
    for nm, fn in EV:
        for b in VB:
            for y in ("2025", "2026"):
                rs = D[(b, y)]
                month_table(W, rs, [1.0] * len(rs), [0.0 if fn(r) else 1.0 for r in rs], f"#### E months {b} {y} skip {nm}")
    open(out, "w", encoding="utf-8").write("\n".join(W) + "\n")
    # per-trade feature dump for the card's data dir
    with open(out.replace(".md", "-trades.csv"), "w", newline="", encoding="utf-8") as fo:
        cols = ["year", "base", "sym", "day", "ent", "ext", "kind", "pnl", "oidn", "oiup", "p5", "s1", "rep", "lot2", "age_d", "c7sm", "L_usd", "L_h", "L_lot2", "st90",
                "btc7", "btc30", "btcma", "br7", "med7", "med30", "mfund", "oi7", "odshare", "fneg", "c7", "cfund"] + [f"R{k}" for k in range(1, 11)]
        wr = csv.writer(fo)
        wr.writerow(cols)
        for b in VB:
            for y in ("2025", "2026"):
                for r in D[(b, y)]:
                    wr.writerow([r[c] for c in cols])


if __name__ == "__main__":
    main()
