#!/usr/bin/env python3
"""TK-1040 reader (protocol PS-1383, kb/task/TK-1040/protocol-draft.md): gates G0 / G1 / G5 / G6, stage 0, the quintile table, the 23 cells, twins, the family null, labels, monthly tables + robustness (В-299).
Trades = the TK-1024 reader rows of the stored cells (`ev_tape.load_cell`, all owned rows, entries <= 13.11.2026); a list is known at 00:00 UTC of the 1st of the SIGNAL month; the table month = the ENTRY month.
Size cells = post-hoc: pnl x s on the same rows; skip = s 0 and the first-come set recomputed. Twins use the first-come rows of the line (no knock-on; the real cells keep it, printed).
  srv: PYTHONPATH=/data/tk1040/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python -I read40.py <out dir> [--quick]
"""
import csv
import json
import os
import sys

import numpy as np

sys.path[:0] = ["/data/tk1040/code", "/data/tk1024/code", "/data/tk985/code-s1b-a3"]   # python -I ignores PYTHONPATH
import affected as A  # noqa: E402
import ev_tape as T  # noqa: E402
import lib as L  # noqa: E402
import lists40 as LS  # noqa: E402
import robust40 as RB  # noqa: E402

OUT = sys.argv[1]
QUICK = "--quick" in sys.argv
ROOT = {"L1": ("/data/tk1024/run", "x_e25_cn"), "A8": ("/data/tk1036/batch1/run", "a8_l1")}
K0, WARM = "/data/tk1040/p/main/run", "/data/tk1040/p/warm/run"
D = "/data/tk1040/out"
MON = LS.MONTHS
NM = len(MON)
MY = {0: 5.0, 1: 11.0}
ACT = {"skip": (0.0, 1.0), "tilt": (0.5, 1.5), "U": (1.5, 1.0)}
ND, NDR = (400, 200) if not QUICK else (40, 20)


def P(*a, **k):
    print(*a, flush=True, **k)


def owned(root, cell, wins=None):
    rr = [r for r in T.load_cell(root, cell, wins) if r["day"] <= L.LAST_DAY]
    for r in rr:
        r["sm"] = LS.month_of(r["sig"])
    return rr


# ---------------------------------------------------------------- data
T.WINDOWS.setdefault("y06", ("2025-05-12", "2025-06-01", "2025-06-30"))
T.WINDOWS.setdefault("y07", ("2025-06-11", "2025-07-01", "2025-07-31"))
MAIN_W = ["y08", "y09", "y10", "y11", "y12", "m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc"]
OWN = {ln: owned(*ROOT[ln]) for ln in ROOT}
FC = {ln: [r for r in OWN[ln] if r["fc"]] for ln in OWN}
CAND = owned(K0, "x_e25_k0", MAIN_W) if os.path.isdir(K0) else []
WARMUP = owned(WARM, "x_e25_k0", ["y06", "y07"]) if os.path.isdir(WARM) else []
F = LS.load_feats(f"{D}/coinfeat_main.csv")
FH = LS.load_feats(f"{D}/coinfeat_hind.csv")
RT = {(r["sym"], int(r["sig"])): float(r["rng24"]) for r in csv.DictReader(open("/data/tk1040/in/rows1003.csv")) if r["cell"] == "K0N" and r["rng24"] not in ("", "nan")}
REC, S1B = LS.records(CAND + WARMUP, FC["L1"])
REC_NW, _ = LS.records(CAND, FC["L1"])                      # without the warm-up windows (coverage print)
COINS = sorted({s for m in F for s in F[m]} | {r["sym"] for ln in OWN for r in OWN[ln]} | {r["sym"] for r in CAND})
CI = {s: i for i, s in enumerate(COINS)}
NC = len(COINS)
SCORES = ["S6", "S5", "C", "S3", "S4", "S1", "S2", "V30", "AGE"]


def line_arrays(ln):
    fc = FC[ln]
    sm = np.array([MON.index(r["sm"]) if r["sm"] in MON else -1 for r in fc])
    a = dict(fc=fc, n=len(fc), ci=np.array([CI[r["sym"]] for r in fc]), sm=np.clip(sm, 0, None), ok=sm >= 0, pn=np.array([r["pnl"] / 25.0 for r in fc]),
             y0=np.array([r["mo"] < "2026" for r in fc]), kd=np.array([r["kind"] == "stop" for r in fc]), lw=np.array([r["kind"] == "trail" for r in fc]),
             rng=np.array([RT.get((r["sym"], r["sig"]), -1.0) for r in fc]))
    a["y1"] = ~a["y0"]
    a["cnt"] = np.zeros((NM, NC), int)
    for i in range(a["n"]):
        if a["ok"][i]:
            a["cnt"][a["sm"][i], a["ci"][i]] += 1
    return a


LA = {ln: line_arrays(ln) for ln in OWN}


# ---------------------------------------------------------------- the cell machinery
def size_of(r, Ls, act):
    e = Ls.get(r["sm"])
    if not e:
        return 1.0
    a, b = ACT[act]
    return a if r["sym"] in e[0] else b if r["sym"] in e[1] else 1.0


def run_cell(rows, Ls, act):
    """trades of a cell: s = 0 rows dropped, first-come recomputed, pnl x s (rows sorted by (entry, sym))."""
    busy, out = -1, []
    for r in rows:
        s = size_of(r, Ls, act)
        if s == 0.0:
            continue
        if r["ent"] >= busy:
            out.append(dict(r, pnl=r["pnl"] * s, s=s))
            busy = r["ext"]
    return out


def memb(sets):
    M = np.zeros((NM, NC), bool)
    for mi, m in enumerate(MON):
        for s in sets.get(m, ()):
            M[mi, CI[s]] = True
    return M


def vec_eval(ln, mT, mB, act):
    a, b = ACT[act]
    x = LA[ln]
    inT = x["ok"] & mT[x["sm"], x["ci"]]
    inB = x["ok"] & mB[x["sm"], x["ci"]] & ~inT
    s = np.ones(x["n"])
    s[inT], s[inB] = a, b
    d = (s - 1) * x["pn"]
    return dict(d25=d[x["y0"]].sum() / 5, d26=d[x["y1"]].sum() / 11, s=s, inT=inT, st=[int((inT & x["kd"] & x["y0"]).sum()), int((inT & x["kd"] & x["y1"]).sum())])


class Cell:
    def __init__(self, name, ln, score, act, q, Ls, pool_score, group, known=False, ref=False):
        self.name, self.ln, self.score, self.act, self.q, self.Ls, self.group, self.known, self.ref = name, ln, score, act, q, Ls, group, known, ref
        FF = FH if ref else F
        self.pool = [np.array([CI[s] for s in LS.order(pool_score, m, FF, REC)], int) for m in MON]
        self.kT = [len(Ls[m][0]) for m in MON]
        self.kB = [len(Ls[m][1]) for m in MON]
        x = LA[ln]
        self.mT, self.mB = memb({m: Ls[m][0] for m in MON}), memb({m: Ls[m][1] for m in MON})
        self.cutT = [int(x["cnt"][mi][self.mT[mi]].sum()) for mi in range(NM)]
        self.cutB = [int(x["cnt"][mi][self.mB[mi]].sum()) for mi in range(NM)]


def draw_match(rng, c):
    """T-match: coins in random order from the cell's own pool until that month's trades cut reach the real list's."""
    x = LA[c.ln]
    mT, mB = np.zeros((NM, NC), bool), np.zeros((NM, NC), bool)
    for mi in range(NM):
        Pm = c.pool[mi]
        if len(Pm) == 0:
            continue
        perm = rng.permutation(Pm)
        if c.cutT[mi] > 0:
            j = int(np.searchsorted(np.cumsum(x["cnt"][mi][perm]), c.cutT[mi]))
            mT[mi, perm[:j + 1]] = True
        if c.cutB[mi] > 0 and c.act == "tilt":
            rest = perm[~mT[mi, perm]]
            j = int(np.searchsorted(np.cumsum(x["cnt"][mi][rest]), c.cutB[mi]))
            mB[mi, rest[:j + 1]] = True
    return mT, mB


def draw_rand(rng, c):
    """T-rand: random lists of the same coin count from the same pool."""
    mT, mB = np.zeros((NM, NC), bool), np.zeros((NM, NC), bool)
    for mi in range(NM):
        perm = rng.permutation(c.pool[mi])
        mT[mi, perm[:c.kT[mi]]] = True
        if c.act == "tilt":
            mB[mi, perm[c.kT[mi]:c.kT[mi] + c.kB[mi]]] = True
    return mT, mB


def persist_u(rng, rho):
    """a random persistent coin score: every month each coin keeps last month's value with probability rho."""
    U = np.zeros((NM, NC))
    U[0] = rng.random(NC)
    for mi in range(1, NM):
        U[mi] = np.where(rng.random(NC) < rho, U[mi - 1], rng.random(NC))
    return U


def lists_from_u(U, c):
    mT, mB = np.zeros((NM, NC), bool), np.zeros((NM, NC), bool)
    for mi in range(NM):
        Pm = c.pool[mi]
        if len(Pm) == 0:
            continue
        o = Pm[np.argsort(-U[mi][Pm])]
        mT[mi, o[:c.kT[mi]]] = True
        if c.kB[mi] and c.act == "tilt":
            mB[mi, o[len(o) - c.kB[mi]:]] = True
    return mT, mB


def draw_shuf(rng, c, s):
    """T-shuf: the month's size vector permuted across that month's trades."""
    x = LA[c.ln]
    s = s.copy()
    for mi in range(NM):
        idx = np.where(x["ok"] & (x["sm"] == mi))[0]
        s[idx] = rng.permutation(s[idx])
    d = (s - 1) * x["pn"]
    return d[x["y0"]].sum() / 5, d[x["y1"]].sum() / 11


def state_val(c, real):
    """T-state: per signal month the same number of trades with the highest rng24 at entry get the T size, the lowest the B size."""
    x = LA[c.ln]
    a, b = ACT[c.act]
    s = np.ones(x["n"])
    for mi in range(NM):
        idx = np.where(x["ok"] & (x["sm"] == mi))[0]
        nt = int((real["s"][idx] == a).sum()) if a != 1.0 else 0
        nb = int((real["s"][idx] == b).sum()) if b != 1.0 else 0
        o = idx[np.argsort(-x["rng"][idx], kind="stable")]
        s[o[:nt]] = a
        if nb:
            s[o[len(o) - nb:]] = b
    d = (s - 1) * x["pn"]
    return d[x["y0"]].sum() / 5, d[x["y1"]].sum() / 11


def pq(v):
    return [float(np.percentile(v, p)) for p in (5, 50, 95)]


# ---------------------------------------------------------------- cells (23, protocol 6.5)
def mk(name, ln, score, act, q, group, pool_score=None, known=False):
    return Cell(name, ln, score, act, q, LS.lists(score, q, F, REC, S1B), pool_score or score, group, known)


CELLS = []
for sc in ("S6", "S5", "C", "S3", "S4"):
    for act in ("skip", "tilt", "U"):
        CELLS.append(mk(f"{sc} {act}", "L1", sc, act, 0.2, sc))
CELLS += [mk("S1 skip", "L1", "S1", "skip", 0.2, "S1", known=True), mk("S1b skip", "L1", "S1b", "skip", 0.2, "S1b", "S3", known=True),
          mk("S1b ×1.5", "L1", "S1b", "U", 0.2, "S1b", "S3", known=True), mk("C skip q10", "L1", "C", "skip", 0.1, "C"), mk("C skip q30", "L1", "C", "skip", 0.3, "C"),
          mk("C skip (A8)", "A8", "C", "skip", 0.2, "C"), mk("C tilt (A8)", "A8", "C", "tilt", 0.2, "C")]
HIND = Cell("hindsight C skip (same-month tape)", "L1", "C", "skip", 0.2, LS.lists("C", 0.2, FH, REC, S1B), "C", "ref", ref=True)
ALL = CELLS + [HIND]
assert len(CELLS) == 22


def s6_cov3():
    """share of the base trades whose coin has >= 3 prior candidates (exit < the signal month start) in the dump (G6)."""
    n = 0
    for r in FC["L1"]:
        m0 = LS.mstart(r["sm"]) if r["sm"] in MON else LS.mstart("2025-08")
        n += sum(1 for c_ in CAND + WARMUP if c_["sym"] == r["sym"] and c_["ext"] < m0) >= 3
    return n / len(FC["L1"])


COV3 = s6_cov3()


# ---------------------------------------------------------------- gates and descriptive blocks
def g_blocks():
    P("# TK-1040 run report (reader read40.py; protocol PS-1383; seen data 2025-08-01 .. 2026-11-13; % of the deposit, position = deposit, no leverage; $ on $500 = pp × 5)\n")
    b = FC["L1"]
    pp = lambda rr: sum(r["pnl"] for r in rr) / 25 / 16
    P("## Gates\n")
    P(f"- **G0 reader:** base `x_e25_cn` {len(b)} trades, {sum(1 for r in b if r['kind'] == 'stop')} stops, Σ {sum(r['pnl'] for r in b) / 25:+.2f} %, {pp(b):+.2f} pp a month; "
      f"monthly n {[len([r for r in b if r['mo'] == m]) for m in MON]}; A8 {len(FC['A8'])} trades, Δ vs base {pp(FC['A8']) - pp(b):+.2f} pp a month (TK-1036: +2.98).")
    ok = len(b) == 615 and sum(1 for r in b if r["kind"] == "stop") == 42 and abs(sum(r["pnl"] for r in b) / 25 - 50.47) < 0.006 and abs(pp(FC["A8"]) - pp(b) - 2.98) < 0.006
    P(f"  G0 {'PASS' if ok else 'FAIL'}.")
    md = "/data/tk1040/in/monthly-robust.md"
    if os.path.exists(md):
        exp = {}
        for ln in open(md):
            p = [x.strip() for x in ln.split("|")]
            if len(p) > 8 and p[1] in MON and p[1] not in exp and p[3] == "—":
                exp[p[1]] = (float(p[2]), int(p[5]), int(p[6]), int(p[7]), float(p[8]))
        mon = RB.monthly(b, MON)
        bad = [m for m in MON if m in exp and (round(mon[m]["pnl"], 1), mon[m]["n"], mon[m]["stops"], mon[m]["minus"], round(mon[m]["dd"], 1)) != exp[m]]
        P(f"  G0 monthly base block vs TK-1036 `monthly-robust.md` (first table, {len(exp)} months): {'identical' if not bad and len(exp) == 16 else 'DIFFER ' + str(bad)}.")
    mask_f = f"{D}/coinfeat_mask.csv"
    if os.path.exists(mask_f):
        FM = LS.load_feats(mask_f)
        diff = 0
        for m in F:
            for s in F[m]:
                for k, v in F[m][s].items():
                    w = FM.get(m, {}).get(s, {}).get(k)
                    diff += not (v == w or (v != v and w != w))
        P(f"- **G1 no look-ahead (features):** the table rebuilt with every bar from the month start on masked: {sum(len(F[m]) for m in F)} (month, coin) rows, differing values {diff}.  G1a {'PASS' if diff == 0 else 'FAIL'}.")
    rm = {}
    for m in MON:
        sub = [r for r in CAND + WARMUP if r["ent"] < LS.mstart(m)]
        rm[m] = LS.records(sub, FC["L1"])[0]["S6"][m] if sub else {}
    d6 = sum(1 for m in MON if rm[m] != REC["S6"][m])
    P(f"- **G1 (S6):** rebuilt from the candidates with entry < month start only: months that differ {d6} of {NM}.  G1b {'PASS' if d6 == 0 else 'FAIL'}.")
    P("- **G5 pools and counts** (month: pool coins · valid S3 · valid C · coins with an S6 record · with an S1 record · k of C at q 20 % · base trades by signal month · trades in C-T20 · in S6-T20):\n")
    P("| month | pool | S3 | C | S6 | S1 | k(C) | base trades | in C-T20 | in S6-T20 |\n|---|---|---|---|---|---|---|---|---|---|")
    cC = [c for c in CELLS if c.name == "C skip"][0]
    c6 = [c for c in CELLS if c.name == "S6 skip"][0]
    x = LA["L1"]
    for mi, m in enumerate(MON):
        pool = sum(1 for d in F.get(m, {}).values() if d["in_pool"] >= 1)
        P(f"| {m} | {pool} | {len(LS.raw('S3', m, F, REC))} | {len(LS.raw('C', m, F, REC))} | {len(REC['S6'][m])} | {len(REC['S1'][m])} | {cC.kT[mi]} | {int(x['cnt'][mi].sum())} | {cC.cutT[mi]} | {c6.cutT[mi]} |")
    for lab, cands in (("with the warm-up windows y06 / y07", CAND + WARMUP), ("without them", CAND)):
        cov = {k: 0 for k in (2, 3, 5)}
        for r in b:
            m0 = LS.mstart(r["sm"]) if r["sm"] in MON else LS.mstart("2025-08")
            n = sum(1 for c_ in cands if c_["sym"] == r["sym"] and c_["ext"] < m0)
            for k in cov:
                cov[k] += n >= k
        P(f"\n- **G6 S6 coverage ({lab}; {len(cands)} candidates read):** trades whose coin has ≥ 2 / 3 / 5 prior candidates (exit < month start): {cov[2]} / {cov[3]} / {cov[5]} of {len(b)} "
          f"({100 * cov[2] / len(b):.0f} / {100 * cov[3] / len(b):.0f} / {100 * cov[5] / len(b):.0f} %); S6 sees < 40 % at ≥ 3 → its cells read «unclear: blind».")


def stage0():
    from scipy.stats import rankdata
    P("\n## Stage 0 (descriptive): persistence of the rank, month m − 1 → m, mean over months\n")
    P("| score | mean Spearman ρ | share of T20(m−1) still in T20(m) | share of B20(m−1) still in B20(m) | months |\n|---|---|---|---|---|")
    rho = {}
    for sc in SCORES:
        rs, st, sb = [], [], []
        for mi in range(1, NM):
            a, b = LS.raw(sc, MON[mi - 1], F, REC), LS.raw(sc, MON[mi], F, REC)
            com = sorted(set(a) & set(b))
            if len(com) >= 10:
                rs.append(float(np.corrcoef(rankdata([a[s] for s in com]), rankdata([b[s] for s in com]))[0, 1]))
            oa, ob = LS.order(sc, MON[mi - 1], F, REC), LS.order(sc, MON[mi], F, REC)
            ka, kb = LS.klist(len(oa), 0.2), LS.klist(len(ob), 0.2)
            if ka and kb:
                st.append(len(set(oa[:ka]) & set(ob[:kb])) / ka)
                sb.append(len(set(oa[len(oa) - ka:]) & set(ob[len(ob) - kb:])) / ka)
        rho[sc] = float(np.mean(rs)) if rs else 0.0
        P(f"| {sc} | {rho[sc]:+.2f} | {np.mean(st) if st else float('nan'):.2f} | {np.mean(sb) if sb else float('nan'):.2f} | {len(rs)} |")
    return rho


def quintiles():
    P("\n## Quintile table (measurement, not trials): the base trades sorted by the coin's risk quintile known before the signal month (5 = riskiest by the thesis)\n")
    for ln in ("L1", "A8"):
        P(f"\n**Line {ln}** (n = {len(FC[ln])}; per quintile: trades · stops n · small minuses n · long wins n · Σ % · 2025 Σ % · 2026 Σ %)\n")
        P("| score | quintile | trades | stops | small minuses | long wins | Σ % | 2025 Σ % | 2026 Σ % |\n|---|---|---|---|---|---|---|---|---|")
        for sc in SCORES:
            g = {}
            for r in FC[ln]:
                q = LS.quintile(sc, r["sm"], r["sym"], F, REC) if r["sm"] in MON else None
                g.setdefault(q or 0, []).append(r)
            for q in sorted(g, reverse=True):
                rr = g[q]
                P(f"| {sc} | {q or 'n/a'} | {len(rr)} | {sum(1 for r in rr if r['kind'] == 'stop')} | {sum(1 for r in rr if r['kind'] != 'stop' and r['pnl'] <= 0)} | {sum(1 for r in rr if r['kind'] == 'trail')} | "
                  f"{sum(r['pnl'] for r in rr) / 25:+.1f} | {sum(r['pnl'] for r in rr if r['mo'] < '2026') / 25:+.1f} | {sum(r['pnl'] for r in rr if r['mo'] >= '2026') / 25:+.1f} |")
        young = [r for r in FC[ln] if r["sm"] in MON and F[r["sm"]].get(r["sym"], {}).get("age", 1e9) < 60]
        P(f"| AGE < 60 d | — | {len(young)} | {sum(1 for r in young if r['kind'] == 'stop')} | {sum(1 for r in young if r['kind'] != 'stop' and r['pnl'] <= 0)} | {sum(1 for r in young if r['kind'] == 'trail')} | "
          f"{sum(r['pnl'] for r in young) / 25:+.1f} | {sum(r['pnl'] for r in young if r['mo'] < '2026') / 25:+.1f} | {sum(r['pnl'] for r in young if r['mo'] >= '2026') / 25:+.1f} |")


# ---------------------------------------------------------------- evaluate cells
def twin_arr(rng, c, fn, rho=None):
    out = []
    for _ in range(ND):
        mT, mB = fn(rng, c) if rho is None else lists_from_u(persist_u(rng, rho), c)
        v = vec_eval(c.ln, mT, mB, c.act)
        out.append((v["d25"], v["d26"], v["st"][0], v["st"][1]))
    return np.array(out)


def evaluate(rho):
    res = {}
    for ci, c in enumerate(ALL):
        rng = np.random.default_rng(1040 + ci)
        cell, base = run_cell(OWN[c.ln], c.Ls, c.act), FC[c.ln]
        real = vec_eval(c.ln, c.mT, c.mB, c.act)
        by = lambda rr, y: sum(r["pnl"] for r in rr if (r["mo"] < "2026") == (y == 0)) / 25 / MY[y]
        r_ = dict(c=c, cell=cell, base=base, d25=by(cell, 0) - by(base, 0), d26=by(cell, 1) - by(base, 1), real=real)
        r_["dp"] = (r_["d25"] * 5 + r_["d26"] * 11) / 16
        bk, ck = {RB.skey(r): r for r in base}, {RB.skey(r): r for r in cell}
        chg = [k for k in set(bk) | set(ck) if (k in bk) != (k in ck) or (k in ck and ck[k]["s"] != 1.0)]
        r_["aff"] = [sum(1 for k in chg if ((bk.get(k) or ck.get(k))["mo"] < "2026") == (y == 0)) for y in (0, 1)]
        r_["stops_aff"] = sum(1 for k in chg if k in bk and bk[k]["kind"] == "stop")
        r_["knock"] = [k for k in ck if k not in bk]
        dk = {k: ((ck[k]["pnl"] if k in ck else 0.0) - (bk[k]["pnl"] if k in bk else 0.0)) / 25 for k in set(bk) | set(ck)}
        dc, dmn = {}, {}
        for k, v in dk.items():
            r0 = bk.get(k) or ck.get(k)
            dc[r0["sym"]] = dc.get(r0["sym"], 0) + v
            dmn[r0["mo"]] = dmn.get(r0["mo"], 0) + v
        tot = sum(dk.values())
        top5 = sum(sorted(dk.values(), reverse=True)[:5])
        r_["wo"] = dict(month=(tot - max(dmn.values())) / 16, coin=(tot - max(dc.values())) / 16, top5=(tot - top5) / 16)
        mm = RB.paired_month(cell, base, MON)
        affm = {m: sum(1 for k in chg if (bk.get(k) or ck.get(k))["mo"] == m) for m in MON}
        el = [m for m in MON if affm[m] >= 3]
        r_["mo_ok"] = (sum(1 for m in el if mm[m] >= 0) / len(el) >= 0.5) if el else False
        d = RB.daily(cell) - RB.daily(base)
        brng = np.random.default_rng(1040)
        lo, hi = A.boot_ci(d, brng, 7, 4000, (5, 95))
        r_["ci"] = (lo / 16, hi / 16)
        r_["sees"] = (hi - lo) / 16 / 2 * 2.8 / 1.645
        rc = float(np.clip(rho.get(c.score, rho["C"]), 0, 1))
        tw = {"match": twin_arr(rng, c, draw_match), "rand": twin_arr(rng, c, draw_rand), "persist1": twin_arr(rng, c, None, 1.0), "persistρ": twin_arr(rng, c, None, rc),
              "shuf": np.array([draw_shuf(rng, c, real["s"]) for _ in range(ND)])}
        r_["tw"] = {k: dict(p25=pq(v[:, 0]), p26=pq(v[:, 1]), pp=pq((v[:, 0] * 5 + v[:, 1] * 11) / 16), st=pq(v[:, 2] + v[:, 3]) if v.shape[1] > 2 else None) for k, v in tw.items()}
        rngC = np.random.default_rng(1040 + 5000 + ci)   # separate stream: the other twins keep their draws
        vC = twin_arr(rngC, c, None, float(np.clip(rho["C"], 0, 1)))   # T-persist at the family null's own rho (rho of C), for every cell
        r_["tw"]["persistC"] = dict(p25=pq(vC[:, 0]), p26=pq(vC[:, 1]), pp=pq((vC[:, 0] * 5 + vC[:, 1] * 11) / 16), st=pq(vC[:, 2] + vC[:, 3]))
        if c.score in ("S3", "S5", "C"):
            r_["state"] = state_val(c, real)
        x = LA[c.ln]
        th = []
        for yy in (x["y0"], x["y1"]):
            nT = int((real["inT"] & yy).sum())
            if nT == 0:
                th.append(None)
                continue
            fcut = nT / int(yy.sum())
            th.append((float((real["inT"] & x["kd"] & yy).sum() / max(1, (x["kd"] & yy).sum()) / fcut), float((real["inT"] & x["lw"] & yy).sum() / max(1, (x["lw"] & yy).sum()) / fcut), nT))
        r_["th"] = th
        r_["expo"] = (sum(r["s"] for r in cell) / len(cell), sum(r["s"] for r in cell))
        res[c.name] = r_
    return res


def family_null(res, rho):
    """random persistent coin scores (one per SCORE group per draw, two persistences); the 22 cells read against the T-persist bar of the SAME draw type
    (v2, critic FIX 1: the v1 reading used the T-match bar = trades-matched random lists, but the null lists are k COINS, so risky lists cut more trades and sat above that bar by construction)."""
    P("\n## Family null (v2): every score replaced by a random persistent coin score; the 22 cells read against the T-persist bar of the same draw type (per year p50 / p95)\n")
    cs = list(CELLS)

    def stats(vals, bk):
        cand = works = 0
        best = -9.0
        for c in cs:
            d25, d26 = vals[c.name]
            b = res[c.name]["tw"][bk]
            best = max(best, (d25 * 5 + d26 * 11) / 16 - b["pp"][1])
            cand += d25 > 0 and d26 > 0 and ((d25 > b["p25"][2] and d26 > b["p26"][1]) or (d26 > b["p26"][2] and d25 > b["p25"][1]))
            works += d25 > b["p25"][2] and d26 > b["p26"][2]
        return cand, works, best

    realv = {c.name: (res[c.name]["d25"], res[c.name]["d26"]) for c in cs}
    rng = np.random.default_rng(10400)
    P("| persistence of the random score | bar | draws | E[cand-like cells] / p95 | E[works-like cells] / p95 | best Δ − bar p50: p5 / p50 / p95 / max | real: cand-like · works-like · best |\n|---|---|---|---|---|---|---|")
    fam = {}
    for lab, rr_, bk in (("ρ = 1 (fixed list)", 1.0, "persist1"), (f"ρ = {np.clip(rho['C'], 0, 1):.2f} (measured rank persistence of C)", float(np.clip(rho["C"], 0, 1)), "persistC")):
        out, out_old = [], []
        for _ in range(NDR):
            vals = {}
            for g in sorted({c.group for c in cs}):
                U = persist_u(rng, rr_)
                for c in [c for c in cs if c.group == g]:
                    v = vec_eval(c.ln, *lists_from_u(U, c), c.act)
                    vals[c.name] = (v["d25"], v["d26"])
            out.append(stats(vals, bk))
            out_old.append(stats(vals, "match"))
        o, oo = np.array(out), np.array(out_old)
        rc, rw, rb = stats(realv, bk)
        _, _, rb_old = stats(realv, "match")
        b5, b5o = pq(o[:, 2]), pq(oo[:, 2])
        fam[lab] = dict(bar=bk, cand=float(o[:, 0].mean()), cand95=float(np.percentile(o[:, 0], 95)), works=float(o[:, 1].mean()), works95=float(np.percentile(o[:, 1], 95)), best=b5, bmax=float(o[:, 2].max()),
                        real=dict(cand=int(rc), works=int(rw), best=float(rb)), v1_biased=dict(best=b5o, real_best=float(rb_old), cand=float(oo[:, 0].mean()), works=float(oo[:, 1].mean())))
        P(f"| {lab} | T-persist | {len(o)} | {o[:, 0].mean():.2f} / {np.percentile(o[:, 0], 95):.0f} | {o[:, 1].mean():.2f} / {np.percentile(o[:, 1], 95):.0f} | {b5[0]:+.2f} / {b5[1]:+.2f} / {b5[2]:+.2f} / {o[:, 2].max():+.2f} | {rc} · {rw} · {rb:+.2f} |")
        P(f"| {lab} — v1 reading, SUPERSEDED (biased: T-match bar) | T-match | {len(oo)} | {oo[:, 0].mean():.2f} / {np.percentile(oo[:, 0], 95):.0f} | {oo[:, 1].mean():.2f} / {np.percentile(oo[:, 1], 95):.0f} | {b5o[0]:+.2f} / {b5o[1]:+.2f} / {b5o[2]:+.2f} / {oo[:, 2].max():+.2f} | — · — · {rb_old:+.2f} |")
    json.dump(fam, open(f"{OUT}/fam40.json", "w"), indent=1, default=float)
    return fam


def label(r, fam, base_blk):
    c = r["c"]
    tm, tp = r["tw"]["match"], r["tw"]["persistρ"]
    if c.known:
        return "known outcome: reproduction line (rule 7), cannot reach candidate"
    if c.score == "S6" and COV3 < 0.4:
        return f"unclear: blind (S6 sees {100 * COV3:.0f} % of the trades at ≥ 3 prior candidates; G6)"
    if min(r["aff"]) < 20:
        return "few trades (< 20 affected setups in a year)"
    thesis_ok = c.act == "U" or all(t is not None and t[0] > t[1] for t in r["th"])
    beat95 = r["d25"] > tm["p25"][2] and r["d26"] > tm["p26"][2] and r["d25"] > tp["p25"][2] and r["d26"] > tp["p26"][2]
    b = RB.block(r["cell"], r["base"], MON)
    robust = b["gap"] <= 1.25 * base_blk[c.ln]["gap"] and b["run_stop"] <= base_blk[c.ln]["run_stop"] + 1
    famok = all(r["dp"] - r["tw"][f["bar"]]["pp"][1] > f["best"][2] for f in fam.values())   # v2: each null read against its own T-persist bar
    works = r["d25"] > 0 and r["d26"] > 0 and beat95 and r["ci"][0] > 0 and r["mo_ok"] and min(r["wo"].values()) > 0 and robust and thesis_ok and famok
    cand = r["d25"] > 0 and r["d26"] > 0 and ((r["d25"] > tm["p25"][2] and r["d26"] > tm["p26"][1]) or (r["d26"] > tm["p26"][2] and r["d25"] > tm["p25"][1]))
    tag = " [leverage]" if c.act in ("tilt", "U") else ""
    if works:
        return "works at this definition" + tag
    if cand:
        return "candidate (forward days after 10.12, not a decision)" + tag
    if r["d25"] < 0 and r["d26"] < 0 and r["ci"][1] < 0:
        return "no money at this definition" + tag
    if r["ci"][0] <= 0 <= r["ci"][1]:
        return f"unclear (sees ≥ {r['sees']:.2f} pp a month)" + tag
    sg = lambda v: "+" if v > 0 else "−"
    if r["d25"] > 0 and r["d26"] > 0 and r["ci"][0] > 0:
        return "plus, not distinguishable from random lists" + tag
    # v2 (critic FIX 2): the label reads Δ (cell − base), not the cell's own net; opposite-sign years or a pooled Δ below 0 = mixed
    return f"mixed: Δ 2025 {sg(r['d25'])}, 2026 {sg(r['d26'])}, pooled Δ {'below' if r['dp'] < 0 else 'above'} 0" + tag


def report(res, fam):
    base_blk = {ln: RB.block(FC[ln], FC[ln], MON) for ln in FC}
    P("\n## The 23 cells (Δ = cell − base of the SAME line, pp of the deposit a month; first-come set recomputed after skip; knock-on rows kept in the real cell, not in the twins)\n")
    P("| cell | line | Δ 2025 | Δ 2026 | Δ pooled | affected 25 / 26 | interval pooled (90 %) | T-match 2025 p5/p50/p95 | T-match 2026 p5/p50/p95 | T-match pooled p50 | T-persist(ρ) p95 25 / 26 | T-shuf p95 25 / 26 | T-state 25 / 26 | mean size · uniform-scale Δ at the same Σ s | stops in T 25 / 26 (T-match p95 pooled) | stops share : long-win share of the cut (25 / 26) | label |\n"
      "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    labs = {}
    for c in ALL:
        r = res[c.name]
        tm, tp, ts = r["tw"]["match"], r["tw"]["persistρ"], r["tw"]["shuf"]
        labs[c.name] = "reference (look-ahead by construction; printed, never a result)" if c.ref else label(r, fam, base_blk)
        th = " / ".join("—" if t is None else f"{t[0]:.2f} : {t[1]:.2f} (n {t[2]})" for t in r["th"])
        st = "—" if "state" not in r else f"{r['state'][0]:+.2f} / {r['state'][1]:+.2f}"
        P(f"| {c.name} | {c.ln} | {r['d25']:+.2f} | {r['d26']:+.2f} | {r['dp']:+.2f} | {r['aff'][0]} / {r['aff'][1]} | [{r['ci'][0]:+.2f}, {r['ci'][1]:+.2f}] | {tm['p25'][0]:+.2f}/{tm['p25'][1]:+.2f}/{tm['p25'][2]:+.2f} | "
          f"{tm['p26'][0]:+.2f}/{tm['p26'][1]:+.2f}/{tm['p26'][2]:+.2f} | {tm['pp'][1]:+.2f} | {tp['p25'][2]:+.2f} / {tp['p26'][2]:+.2f} | {ts['p25'][2]:+.2f} / {ts['p26'][2]:+.2f} | {st} | {r['expo'][0]:.3f} · {(r['expo'][1] / len(FC[c.ln]) - 1) * sum(x['pnl'] for x in FC[c.ln]) / 25 / 16:+.2f} | {r['real']['st'][0]} / {r['real']['st'][1]} ({tm['st'][2]:.0f}) | {th} | {labs[c.name]} |")
    ranked = sorted(CELLS, key=lambda c: -(res[c.name]["dp"] - res[c.name]["tw"]["match"]["pp"][1]))
    P("\n**Rank by Δ − T-match pooled p50 (orders the work, cuts nothing):** " + " · ".join(f"{c.name} {res[c.name]['dp'] - res[c.name]['tw']['match']['pp'][1]:+.2f}" for c in ranked[:8]))
    P("\n**Known-outcome cells (rule 7; expected S1b skip −0.34 pp a month, ×1.5 +0.17, 21 trades, 0 stops):** " + " · ".join(
        f"{c.name}: Δ {res[c.name]['dp']:+.2f} (2025 {res[c.name]['d25']:+.2f}, 2026 {res[c.name]['d26']:+.2f}), affected {sum(res[c.name]['aff'])}, stops among them {res[c.name]['stops_aff']}" for c in CELLS if c.known))
    P("\n**Knock-on rows and realised exposure (skip cells):** " + " · ".join(f"{c.name}: knock-on {len(res[c.name]['knock'])}, Σ s {res[c.name]['expo'][1]:.1f}" for c in CELLS if c.act == "skip"))
    P("\n**Δ without the best month / best coin / top 5 trades (pp a month; the «holds without» test):** " + " · ".join(
        f"{c.name}: {res[c.name]['wo']['month']:+.2f} / {res[c.name]['wo']['coin']:+.2f} / {res[c.name]['wo']['top5']:+.2f}" for c in CELLS))
    head = ["S6 skip", "S6 tilt", "C skip", "C tilt"]
    names = list(dict.fromkeys(head + [c.name for c in ranked[:3]] + [c.name for c in CELLS if labs[c.name].startswith(("candidate", "works"))]))
    P("\n## Monthly tables (В-299; entry month; Δ vs the base of the line; list size and trades cut by SIGNAL month in the last column)\n")
    for ln in ("L1", "A8"):
        P(RB.month_table(FC[ln], FC[ln], MON, label=f"base {ln} (`{ROOT[ln][1]}`)") + "\n")
    cols = {"base L1": FC["L1"], "base A8": FC["A8"]}
    for nm in names:
        r = res[nm]
        c = r["c"]
        ex = {m: f"T {len(c.Ls[m][0])} of {c.Ls[m][2]} · cut {c.cutT[i]}" + (f" · B {len(c.Ls[m][1])}: {c.cutB[i]}" if c.act == "tilt" else "") for i, m in enumerate(MON)}
        P(RB.month_table(r["cell"], FC[c.ln], MON, ex, label=f"{nm} (line {c.ln}) — {labs[nm]}") + "\n")
        cols[nm] = r["cell"]
    B = {k: RB.block(v, FC["A8"] if "A8" in k else FC["L1"], MON) for k, v in cols.items()}
    P("## Robustness block (В-299)\n")
    P(RB.block_table(list(cols), B))
    P("\n## Vessel split (whole period, n · Σ % of the deposit; long wins = trail exits, small wins = rt exits > 0, small minuses = rt exits ≤ 0, stops; WR = share of trades with P&L > 0)\n")
    P("| list | trades | WR % | long wins | small wins | small minuses | stops | avg long win % | avg small minus % | avg stop % |\n|---|---|---|---|---|---|---|---|---|---|")
    for k, v in cols.items():
        g = {"lw": [r["pnl"] / 25 for r in v if r["kind"] == "trail"], "sw": [r["pnl"] / 25 for r in v if r["kind"] == "rt" and r["pnl"] > 0],
             "sm": [r["pnl"] / 25 for r in v if r["kind"] == "rt" and r["pnl"] <= 0], "st": [r["pnl"] / 25 for r in v if r["kind"] == "stop"]}
        av = lambda a: f"{sum(a) / len(a):+.3f}" if a else "—"
        P(f"| {k} | {len(v)} | {100 * sum(1 for r in v if r['pnl'] > 0) / len(v):.0f} | " + " | ".join(f"{len(g[x])} · {sum(g[x]):+.1f}" for x in ("lw", "sw", "sm", "st")) + f" | {av(g['lw'])} | {av(g['sm'])} | {av(g['st'])} |")
    P("\n## Each quarter separately (P&L % / Δ vs base / n / stops; line L1 cells)\n")
    P(RB.quarter_table([k for k in cols if k != "base L1" and "A8" not in k], cols, FC["L1"], MON))
    P("\n## Parameter neighbourhood (C skip at q 10 / 20 / 30; skip at q 20 of the other scores)\n")
    P("| cell | Δ pooled | Δ 2025 | Δ 2026 | affected setups | label |\n|---|---|---|---|---|---|")
    for nm in ("C skip q10", "C skip", "C skip q30", "S6 skip", "S5 skip", "S3 skip", "S4 skip"):
        r = res[nm]
        P(f"| {nm} | {r['dp']:+.2f} | {r['d25']:+.2f} | {r['d26']:+.2f} | {sum(r['aff'])} | {labs[nm]} |")
    P("\n## Tilt cells split: ½ T20 alone (no leverage) and 1.5 B20 (leverage 1.5, position 150 % of the deposit)\n")
    P("| cell | ½ T20 part Δ pooled | 1.5 B20 part Δ pooled | tilt Δ pooled | tilt 2025 / 2026 | trades in T / B |\n|---|---|---|---|---|---|")
    x = LA["L1"]
    for sc in ("S6", "S5", "C", "S3", "S4"):
        r = res[f"{sc} tilt"]
        s = r["real"]["s"]
        P(f"| {sc} tilt | {((s == 0.5) * (-0.5) * x['pn']).sum() / 16:+.2f} | {((s == 1.5) * 0.5 * x['pn']).sum() / 16:+.2f} | {r['dp']:+.2f} | {r['d25']:+.2f} / {r['d26']:+.2f} | {int((s == 0.5).sum())} / {int((s == 1.5).sum())} |")
    json.dump({k: dict(d25=v["d25"], d26=v["d26"], dp=v["dp"], aff=v["aff"], ci=v["ci"], tw=v["tw"], label=labs[k], wo=v["wo"], sees=v["sees"]) for k, v in res.items()},
              open(f"{OUT}/cells40.json", "w"), indent=1, default=float)


def coin_lists(res):
    """v2 (critic FIX 3, protocol §8 / RULEBOOK §5): trade-by-trade list of the AFFECTED trades by coin, the sum without its top 3, the result by coin; headline lists C skip, C tilt + S4 tilt.
    Writes trades40.csv (one row per affected trade) and coins40.md; units % of the deposit (pnl / 25), whole period 16 months."""
    rows, md = [], ["# TK-1040 v2: affected trades and result by coin (headline lists C skip, C tilt, S4 tilt; line L1; % of the deposit, position = deposit; Δ = cell − base)\n"]
    for nm in ("C skip", "C tilt", "S4 tilt"):
        r = res[nm]
        bk, ck = {RB.skey(x): x for x in r["base"]}, {RB.skey(x): x for x in r["cell"]}
        aff = {}
        for k in set(bk) | set(ck):
            if (k in bk) != (k in ck) or (k in ck and ck[k]["s"] != 1.0):
                x = bk.get(k) or ck.get(k)
                b, c_ = (bk[k]["pnl"] / 25 if k in bk else 0.0), (ck[k]["pnl"] / 25 if k in ck else 0.0)
                aff[k] = dict(sym=x["sym"], sm=x["sm"], mo=x["mo"], kind=x["kind"], base=b, cell=c_, d=c_ - b, s=ck[k]["s"] if k in ck else 0.0, knock=k not in bk)
                rows.append([nm, x["sym"], x["sm"], x["mo"], x["day"], x["kind"], f"{b:.4f}", f"{aff[k]['s']:.2f}", f"{c_:.4f}", f"{c_ - b:.4f}", int(k not in bk)])
        ds = sorted((a["d"] for a in aff.values()), reverse=True)
        gb = sorted((a["base"] for a in aff.values()), reverse=True)
        tot, totb = sum(ds), sum(gb)
        bycoin = {}
        for a in aff.values():
            g = bycoin.setdefault(a["sym"], dict(n=0, stops=0, lw=0, base=0.0, d=0.0, ds=[]))
            g["n"] += 1
            g["stops"] += a["kind"] == "stop"
            g["lw"] += a["kind"] == "trail"
            g["base"] += a["base"]
            g["d"] += a["d"]
            g["ds"].append(a["d"])
        md.append(f"\n## {nm}: {len(aff)} affected trades on {len(bycoin)} coins\n")
        md.append(f"- Σ base P&L of the affected trades {totb:+.1f} % (without its top 3 trades {totb - sum(gb[:3]):+.1f} %); Σ Δ {tot:+.1f} % = {tot / 16:+.2f} pp a month (without the top 3 Δ trades {tot - sum(ds[:3]):+.1f} % = {(tot - sum(ds[:3])) / 16:+.2f} pp a month; without the best coin {(tot - max(g['d'] for g in bycoin.values())) / 16:+.2f}; without the top 3 coins {(tot - sum(sorted((g['d'] for g in bycoin.values()), reverse=True)[:3])) / 16:+.2f})")
        md.append(f"- by kind (affected trades): stops {sum(1 for a in aff.values() if a['kind'] == 'stop')}, long wins {sum(1 for a in aff.values() if a['kind'] == 'trail')}, rt exits {sum(1 for a in aff.values() if a['kind'] == 'rt')}; knock-on trades {sum(1 for a in aff.values() if a['knock'])}\n")
        md.append("| coin | affected n | stops | long wins | Σ base % | Σ Δ % | Σ Δ without its best trade % |\n|---|---|---|---|---|---|---|")
        for sym, g in sorted(bycoin.items(), key=lambda kv: kv[1]["d"]):
            md.append(f"| {sym} | {g['n']} | {g['stops']} | {g['lw']} | {g['base']:+.2f} | {g['d']:+.2f} | {g['d'] - max(g['ds']):+.2f} |")
    with open(f"{OUT}/trades40.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["cell", "sym", "signal_month", "entry_month", "entry_day", "kind", "base_pnl_pct", "s", "cell_pnl_pct", "delta_pct", "knock_on"])
        w.writerows(rows)
    open(f"{OUT}/coins40.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    P("\n## Affected trades by coin (v2): `trades40.csv`, `coins40.md` (headline lists C skip, C tilt, S4 tilt); " + " · ".join(l for l in md if l.startswith("- Σ base"))[:2400])


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    g_blocks()
    rho = stage0()
    quintiles()
    res = evaluate(rho)
    fam = family_null(res, rho)
    report(res, fam)
    coin_lists(res)
