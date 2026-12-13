#!/usr/bin/env python3
"""TK-1048 reader (protocol PS-1387, kb/task/TK-1048/protocol-draft.md): the 20 keep-list cells on the stored base `x_e25_cn` (L1) and `a8_l1` (A8), twins, nulls, look-null, ladder labels, В-299 tables.
Reuses the TK-1040 reader as a module (`read40`: stored rows `OWN` / `FC` / `LA`, the month pool and the TK-1040 composite C, `RB` robustness block, `A` affected.py) - no copy of it; new here: the keep form
(coin kept if in the top q % of a plain score of the month, and / or listed < a days at the SIGNAL, and / or `+U` = no valid score) and the §6 nulls of the protocol.
Trades = stored first-come rows; skip = the signal is not taken, the first-come set is recomputed on all owned rows (knock-on kept in the real cell, not in the twins). Money: % of the deposit, position = deposit, no leverage.
  srv: /data/tk592/venv/bin/python -I read48.py <out dir> [--quick] [--scores /data/tk1048/out/scores48.csv] > report48.md
"""
import csv
import json
import math
import os
import sys

import numpy as np

OUT = sys.argv[1]
sys.path[:0] = ["/data/tk1048/code", "/data/tk1040/code", "/data/tk1024/code", "/data/tk985/code-s1b-a3"]
import read40 as R  # noqa: E402  (builds the stored-row data at import)

LS, RB, A, T = R.LS, R.RB, R.A, R.T
MON, NM, NC, CI, COINS, FC, OWN, LA = R.MON, R.NM, R.NC, R.CI, R.COINS, R.FC, R.OWN, R.LA
ND, NDR, P = R.ND, R.NDR, R.P
X = 0.5                                   # pp a month, the protocol's «held» margin (§12)
DAYMS = 86_400_000
SCORES_CSV = sys.argv[sys.argv.index("--scores") + 1] if "--scores" in sys.argv else "/data/tk1048/out/scores48.csv"
MASK_CSV = SCORES_CSV.replace("scores48", "mask48")
KEYS = ["natr30h", "natr14d", "natr5m", "big60", "mad"]
SYMRANK = np.arange(NC)                   # COINS is sorted: index = alphabetical rank (the tie break)

# ---------------------------------------------------------------- the score table (score48.py) and the other scores
INPOOL = np.zeros((NM, NC), bool)
VAL = {k: np.full((NM, NC), np.nan) for k in KEYS}
FIRST, MISS = {}, set()
for r_ in csv.DictReader(open(SCORES_CSV)):
    s_ = r_["sym"]
    if s_ not in CI:
        MISS.add(s_)
        continue
    mi_, ci_ = MON.index(r_["month"]), CI[s_]
    FIRST[s_] = int(r_["first"])
    INPOOL[mi_, ci_] = r_["in_pool"] == "1"
    for k_ in KEYS:
        VAL[k_][mi_, ci_] = float(r_[k_])
SM = {k: (VAL[k], INPOOL & ~np.isnan(VAL[k])) for k in KEYS}       # score -> (value, valid mask); valid = in the month's pool and finite


def from_raw(name):
    v, ok = np.full((NM, NC), np.nan), np.zeros((NM, NC), bool)
    for mi, m in enumerate(MON):
        for s, x in LS.raw(name, m, R.F, R.REC).items():
            if s in CI and INPOOL[mi, CI[s]]:
                v[mi, CI[s]], ok[mi, CI[s]] = x, True
    return v, ok


for nm_ in ("C", "V30", "S6", "S5", "S3", "S4", "S1", "S2"):
    SM[nm_] = from_raw(nm_)


def top_mat(name, q):
    """keep matrix [NM, NC] of the top q % of the valid pool coins by the score (ties: symbol) and the per-month list sizes."""
    v, ok = SM[name]
    KM, kk = np.zeros((NM, NC), bool), [0] * NM
    for mi in range(NM):
        idx = np.flatnonzero(ok[mi])
        if len(idx) < LS.MIN_VALID:
            continue
        o = idx[np.lexsort((SYMRANK[idx], -v[mi, idx]))]
        kk[mi] = LS.klist(len(idx), q)
        KM[mi, o[:kk[mi]]] = True
    return KM, kk


# ---------------------------------------------------------------- row arrays (first-come rows of a line = LA, all owned rows = OWN) and the age at the signal
def age_of(rows):
    return np.array([(r["sig"] // DAYMS - FIRST[r["sym"]]) if r["sym"] in FIRST else np.nan for r in rows])


AGEF = {ln: age_of(FC[ln]) for ln in FC}
AGEO = {ln: age_of(OWN[ln]) for ln in OWN}
SMO = {ln: np.array([MON.index(r["sm"]) if r["sm"] in MON else -1 for r in OWN[ln]]) for ln in OWN}
CIO = {ln: np.array([CI[r["sym"]] for r in OWN[ln]]) for ln in OWN}


def young(age, a):
    return (age < a) if a else np.zeros(len(age), bool)


class Cell:
    """keep set = OR of (top q % of a score) parts, `U` = coins with no valid score of that score, `ya` = age at the signal < ya days; `comp` = the complement of another cell's keep set (cell 15)."""

    def __init__(self, no, name, ln, parts=(), U=None, ya=None, comp=None, role="", ref=False):
        self.no, self.name, self.ln, self.parts, self.U, self.ya, self.comp, self.role, self.ref = no, name, ln, list(parts), U, ya, comp, role, ref
        self.KM = np.zeros((NM, NC), bool)
        self.kS = np.zeros(NM, int)
        for sc, q in self.parts:
            km, kk = top_mat(sc, q)
            self.KM |= km
            self.kS = np.maximum(self.kS, kk)
        if U:
            self.KM |= ~SM[U][1]
        self.score = self.parts[0][0] if self.parts else (U or None)

    def keep(self, rows_ln, sm, ci, age):
        """bool per row of a line (rows with a signal month outside the 16 are untouched = kept)."""
        if self.comp is not None:
            return np.where(sm >= 0, ~self.comp.keep(rows_ln, sm, ci, age), True)
        k = np.where(sm >= 0, self.KM[np.clip(sm, 0, None), ci], True) if (self.parts or self.U) else np.where(sm >= 0, False, True)
        return k | young(age, self.ya)

    def kf(self):
        x = LA[self.ln]
        return self.keep(FC[self.ln], np.where(x["ok"], x["sm"], -1), x["ci"], AGEF[self.ln])

    def ko(self):
        return self.keep(OWN[self.ln], SMO[self.ln], CIO[self.ln], AGEO[self.ln])


def mk(no, name, ln, **kw):
    return Cell(no, name, ln, **kw)


C4 = mk(4, "N20 ∪ Y60 (H1)", "L1", parts=[("natr30h", .2)], ya=60, role="headline, ours")
CELLS = [mk(1, "N20", "L1", parts=[("natr30h", .2)]), mk(2, "N40", "L1", parts=[("natr30h", .4)]), mk(3, "N60", "L1", parts=[("natr30h", .6)]), C4,
         mk(5, "N40 ∪ Y60", "L1", parts=[("natr30h", .4)], ya=60), mk(6, "N60 ∪ Y60", "L1", parts=[("natr30h", .6)], ya=60),
         mk(7, "Y30", "L1", ya=30), mk(8, "Y60", "L1", ya=60), mk(9, "Y90", "L1", ya=90),
         mk(10, "N20 ∪ Y30", "L1", parts=[("natr30h", .2)], ya=30), mk(11, "N20 ∪ Y90", "L1", parts=[("natr30h", .2)], ya=90),
         mk(12, "B20", "L1", parts=[("big60", .2)]), mk(13, "B20 ∪ Y60 (H2)", "L1", parts=[("big60", .2)], ya=60, role="headline, ours"),
         mk(14, "B40 ∪ Y60", "L1", parts=[("big60", .4)], ya=60), mk(15, "calm only (complement of cell 4)", "L1", comp=C4, role="opposite"),
         mk(16, "C20 ∪ Y60 (TK-1040 composite)", "L1", parts=[("C", .2)], ya=60, role="comparison"),
         mk(17, "N20 ∪ Y60 on A8", "A8", parts=[("natr30h", .2)], ya=60, role="side line"),
         mk(18, "N20 + U (H1u)", "L1", parts=[("natr30h", .2)], U="natr30h", role="headline, his reading"),
         mk(19, "B20 + U (H2u)", "L1", parts=[("big60", .2)], U="big60", role="headline, his reading"),
         mk(20, "M20 + U", "L1", parts=[("mad", .2)], U="mad", role="counted")]
assert len(CELLS) == 20
# not cells: the real counterpart of the look-null (the lists {N, B, C} x 3 cuts u Y60 that are not among the 20 cells) and the twins (§3.6, §6)
EXTRA = [mk(0, "B60 ∪ Y60 (look-null counterpart)", "L1", parts=[("big60", .6)], ya=60), mk(0, "C40 ∪ Y60 (look-null counterpart)", "L1", parts=[("C", .4)], ya=60),
         mk(0, "C60 ∪ Y60 (look-null counterpart)", "L1", parts=[("C", .6)], ya=60),
         mk(0, "B40 + U (look-null-U counterpart)", "L1", parts=[("big60", .4)], U="big60"), mk(0, "B60 + U (look-null-U counterpart)", "L1", parts=[("big60", .6)], U="big60"),
         mk(0, "N40 + U (look-null-U counterpart)", "L1", parts=[("natr30h", .4)], U="natr30h"), mk(0, "N60 + U (look-null-U counterpart)", "L1", parts=[("natr30h", .6)], U="natr30h")]
BYNAME = {c.name: c for c in CELLS + EXTRA}


# ---------------------------------------------------------------- reading of one keep vector
def run_keep(rows, kv):
    """the cell's trades: skipped rows dropped, first-come recomputed on the owned rows (sorted by (entry, sym))."""
    busy, out = -1, []
    for r, k in zip(rows, kv):
        if k and r["ent"] >= busy:
            out.append(dict(r, s=1.0))
            busy = r["ext"]
    return out


def dvec(ln, keep):
    """post-hoc Δ of a keep vector over the first-come rows (no knock-on): (2025, 2026) pp a month, stops cut."""
    x = LA[ln]
    sk = ~keep
    return -(x["pn"] * sk)[x["y0"]].sum() / 5, -(x["pn"] * sk)[x["y1"]].sum() / 11, int((sk & x["kd"]).sum())


def tgt_of(c):
    """kept base trades by signal month (the target of the matched nulls)."""
    x = LA[c.ln]
    kv = c.kf()
    return np.array([int((kv & x["ok"] & (x["sm"] == mi)).sum()) for mi in range(NM)])


def pq(v):
    return [float(np.percentile(v, p)) for p in (5, 50, 95)]


def keepvec_of(ln, KM, ya, U, extra=None):
    x = LA[ln]
    k = np.where(x["ok"], KM[np.clip(x["sm"], 0, None), x["ci"]], True) | young(AGEF[ln], ya)
    return k


def draw_match(rng, c, tgt):
    x = LA[c.ln]
    KM = np.zeros((NM, NC), bool)
    for mi in range(NM):
        Pm = np.flatnonzero(INPOOL[mi])
        if tgt[mi] <= 0 or len(Pm) == 0:
            continue
        perm = rng.permutation(Pm)
        j = int(np.searchsorted(np.cumsum(x["cnt"][mi][perm]), tgt[mi]))
        KM[mi, perm[:j + 1]] = True
    return KM


def draw_persist1(rng, c, tgt):
    """one random coin order for all 16 months (rho = 1), coins added until the pooled kept trades reach the cell's."""
    x = LA[c.ln]
    Pm = np.flatnonzero(INPOOL.any(0))
    perm = rng.permutation(Pm)
    j = int(np.searchsorted(np.cumsum(x["cnt"].sum(0)[perm]), int(tgt.sum())))
    KM = np.zeros((NM, NC), bool)
    KM[:, perm[:j + 1]] = True
    return KM


def draw_persist_rho(rng, c, tgt, rho):
    x = LA[c.ln]
    U = R.persist_u(rng, rho)
    KM = np.zeros((NM, NC), bool)
    for mi in range(NM):
        Pm = np.flatnonzero(INPOOL[mi])
        if tgt[mi] <= 0 or len(Pm) == 0:
            continue
        o = Pm[np.argsort(-U[mi][Pm])]
        j = int(np.searchsorted(np.cumsum(x["cnt"][mi][o]), tgt[mi]))
        KM[mi, o[:j + 1]] = True
    return KM


def draw_union(rng, c, rho, name=None):
    """T-persist-union / T-persist+U: a random persistent list of the same score-part size among the valid coins of the score, united with the REAL age part (and the real unscored coins for `+U`)."""
    sc = c.score
    ok = SM[sc][1]
    U = R.persist_u(rng, rho)
    KM = np.zeros((NM, NC), bool)
    for mi in range(NM):
        idx = np.flatnonzero(ok[mi])
        if len(idx) and c.kS[mi]:
            KM[mi, idx[np.argsort(-U[mi][idx])][:c.kS[mi]]] = True
    if c.U:
        KM |= ~ok
    return KM


def arr(draws):
    return np.array(draws)


def nulls(c, rho):
    """all twins of §6 for one cell: dict name -> dict(p25, p26, pp, st) bands; real = the cell's own post-hoc vector."""
    ci_ = CELLS.index(c) if c in CELLS else 100 + EXTRA.index(c)
    rng = np.random.default_rng(1048 + ci_)
    x = LA[c.ln]
    tgt = tgt_of(c)
    kv = c.kf()
    real = dvec(c.ln, kv)
    out = {"real": real, "tgt": tgt}

    def band(vals):
        v = arr(vals)
        return dict(p25=pq(v[:, 0]), p26=pq(v[:, 1]), pp=pq((v[:, 0] * 5 + v[:, 1] * 11) / 16), st=pq(v[:, 2]), raw=(v[:, 0] * 5 + v[:, 1] * 11) / 16)

    out["match"] = band([dvec(c.ln, keepvec_of(c.ln, draw_match(rng, c, tgt), None, None)) for _ in range(ND)])
    out["persist1"] = band([dvec(c.ln, keepvec_of(c.ln, draw_persist1(rng, c, tgt), None, None)) for _ in range(ND)])
    out["persistr"] = band([dvec(c.ln, keepvec_of(c.ln, draw_persist_rho(rng, c, tgt, rho), None, None)) for _ in range(ND)])
    pools = {mi: list(np.flatnonzero(x["ok"] & (x["sm"] == mi))) for mi in range(NM)}
    cnt = {mi: int(tgt[mi]) for mi in range(NM)}
    vals = []
    for _ in range(ND):
        items, _sh = A.stratified_draw(rng, pools, cnt)
        k = np.ones(x["n"], bool)
        for mi in range(NM):
            k[pools[mi]] = False
        k[list(items)] = True
        vals.append(dvec(c.ln, k))
    out["count"] = band(vals)
    # T-state: the same number of trades kept by the highest rng24 at entry, per signal month
    k = np.ones(x["n"], bool)
    for mi in range(NM):
        idx = np.flatnonzero(x["ok"] & (x["sm"] == mi))
        o = idx[np.argsort(-x["rng"][idx], kind="stable")]
        k[idx] = False
        k[o[:tgt[mi]]] = True
    out["state"] = dvec(c.ln, k)[:2]
    if c.parts and c.comp is None:
        out["union"] = band([dvec(c.ln, keepvec_of(c.ln, draw_union(rng, c, rho), c.ya, None)) for _ in range(ND)])
        # V30 twin: the same cut by the 30-day median daily range
        v30 = Cell(0, "v30", c.ln, parts=[("V30", c.parts[0][1])], U="V30" if c.U else None, ya=c.ya)
        out["v30"] = dvec(c.ln, v30.kf())[:2]
    return out


# ---------------------------------------------------------------- evaluation of the real cell (with knock-on) and the labels
MY = {0: 5.0, 1: 11.0}
BASE = {ln: FC[ln] for ln in FC}
BBLK = {ln: RB.block(FC[ln], FC[ln], MON) for ln in FC}


def evaluate_cell(c, nl):
    ln = c.ln
    base = BASE[ln]
    cell = run_keep(OWN[ln], c.ko())
    by = lambda rr, y: sum(r["pnl"] for r in rr if (r["mo"] < "2026") == (y == 0)) / 25 / MY[y]
    r_ = dict(c=c, cell=cell, base=base, d25=by(cell, 0) - by(base, 0), d26=by(cell, 1) - by(base, 1))
    r_["dp"] = (r_["d25"] * 5 + r_["d26"] * 11) / 16
    bk, ck = {RB.skey(r): r for r in base}, {RB.skey(r): r for r in cell}
    chg = [k for k in set(bk) | set(ck) if (k in bk) != (k in ck)]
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
    brng = np.random.default_rng(1048)
    lo, hi = A.boot_ci(d, brng, 7, 4000, (5, 95))
    r_["ci"] = (lo / 16, hi / 16)
    i26 = (RB.dt.date(2026, 1, 1) - RB.D0).days
    r_["ci25"] = tuple(v / 5 for v in A.boot_ci(d[:i26], brng, 7, 4000, (5, 95)))
    r_["ci26"] = tuple(v / 11 for v in A.boot_ci(d[i26:], brng, 7, 4000, (5, 95)))
    r_["sees"] = (hi - lo) / 16 / 2 * 2.8 / 1.645
    r_["blk"] = RB.block(cell, base, MON)
    kv = c.kf()
    x = LA[ln]
    r_["kept"] = [int((kv & yy).sum()) for yy in (x["y0"], x["y1"])]
    r_["cut"] = [int((~kv & yy).sum()) for yy in (x["y0"], x["y1"])]
    r_["stops_cut"] = int((~kv & x["kd"]).sum())
    r_["lw_cut"] = int((~kv & x["lw"]).sum())
    r_["nl"] = nl
    return r_


def hold_wo(r):
    """Δ without its top 5 trades / without its best coin, cell vs base treated the same way (pp a month), both >= -X."""
    cell, base = r["cell"], r["base"]

    def wo(rr):
        tot = sum(x["pnl"] for x in rr)
        t5 = sum(sorted((x["pnl"] for x in rr), reverse=True)[:5])
        coin = {}
        for x in rr:
            coin[x["sym"]] = coin.get(x["sym"], 0.0) + x["pnl"]
        return (tot - t5) / 25 / 16, (tot - max(coin.values())) / 25 / 16
    a, b = wo(cell), wo(base)
    return a[0] - b[0], a[1] - b[1]


def ladder(r, look95, gates_ok):
    c, nl = r["c"], r["nl"]
    bb = BBLK[c.ln]
    b = r["blk"]
    d25, d26, dp = r["d25"], r["d26"], r["dp"]
    if not gates_ok:
        return 0, "no reading (a gate G0-G5 fails)"
    if min(r["kept"] + r["cut"]) < 20:
        return 1, f"few trades (< 20 kept or cut trades in a year: kept {r['kept']}, cut {r['cut']})"
    if dp < -X and r["ci"][1] < 0:
        return 2, "costs money at this definition"
    if abs(d25) >= X and abs(d26) >= X and d25 * d26 < 0:
        return 3, f"mixed: Δ 2025 {d25:+.2f}, 2026 {d26:+.2f}"
    holds = dp >= -X and d25 >= -1.0 and d26 >= -1.0
    wo5, woc = hold_wo(r)
    stab = b["gap"] <= 1.25 * bb["gap"] and b["nonneg"] >= 11 and b["run_stop"] <= bb["run_stop"] + 1 and wo5 >= -X and woc >= -X
    r["stab"] = dict(gap=b["gap"], gap_base=bb["gap"], nonneg=b["nonneg"], run_stop=b["run_stop"], run_stop_base=bb["run_stop"], wo5=wo5, woc=woc, ok=bool(stab))
    tm, tp1, tpr = nl["match"], nl["persist1"], nl["persistr"]
    beat_match = dp > tm["pp"][2]
    beat_persist = dp > max(tp1["pp"][2], tpr["pp"][2])
    if holds and stab and beat_match and beat_persist:
        if "union" in nl:
            r["margin"] = dp - nl["union"]["pp"][1]
            if r["margin"] > look95:
                return 4, "holds, above random lists and above the look"
        return 5, "holds, above random lists, not distinguishable from the look" + ("" if "union" in nl else " (no score part: margin n/a)")
    if holds and stab and not beat_match:
        return 6, "holds, not distinguishable from a random list (keeps most of the trades)"
    return 7, f"unclear (sees ≥ {r['sees']:.2f} pp a month)"


def bars(r):
    """RULEBOOK §4 bars as yes / no (V13)."""
    nl = r["nl"]
    tm = nl["match"]
    bb, b = BBLK[r["c"].ln], r["blk"]
    d25, d26 = r["d25"], r["d26"]
    cand = d25 > 0 and d26 > 0 and ((d25 > tm["p25"][2] and d26 > tm["p26"][1]) or (d26 > tm["p26"][2] and d25 > tm["p25"][1]))
    works = (d25 > 0 and d26 > 0 and d25 > tm["p25"][2] and d26 > tm["p26"][2] and (r["ci25"][0] > 0 or r["ci26"][0] > 0) and r["mo_ok"]
             and min(r["wo"].values()) > 0 and b["gap"] <= 1.25 * bb["gap"] and b["run_stop"] <= bb["run_stop"] + 1)
    few = min(r["aff"]) < 20
    return cand, works, few


# ---------------------------------------------------------------- stage 0 (G7), gates, counts
def stage0():
    from scipy.stats import rankdata
    out = {}
    P("\n## G7 stage 0 (descriptive): persistence of the rank, month m − 1 → m (mean over months)\n")
    P("| score | mean Spearman ρ | share of N20(m−1) still in N20(m) (same score) | months |\n|---|---|---|---|")
    for sc in ("natr30h", "natr14d", "natr5m", "big60", "mad", "V30", "C"):
        v, ok = SM[sc]
        rs, sh = [], []
        for mi in range(1, NM):
            com = np.flatnonzero(ok[mi - 1] & ok[mi])
            if len(com) >= 10:
                rs.append(float(np.corrcoef(rankdata(v[mi - 1][com]), rankdata(v[mi][com]))[0, 1]))
            ka = top_mat_row(sc, mi - 1)
            kb = top_mat_row(sc, mi)
            if len(ka):
                sh.append(len(set(ka) & set(kb)) / len(ka))
        out[sc] = float(np.mean(rs)) if rs else 0.0
        P(f"| {sc} | {out[sc]:+.2f} | {np.mean(sh) if sh else float('nan'):.2f} | {len(rs)} |")
    return out


_TM = {}


def top_mat_row(sc, mi):
    if sc not in _TM:
        _TM[sc] = top_mat(sc, .2)[0]
    return np.flatnonzero(_TM[sc][mi])


def gates(rho):
    b = FC["L1"]
    pp = lambda rr: sum(r["pnl"] for r in rr) / 25 / 16
    P("# TK-1048 run report (reader read48.py; protocol PS-1387; seen data 2025-08-01 .. 2026-11-13; % of the deposit, position = deposit, no leverage; $ on $500 = pp × 5; fee Bybit VIP 3 futures maker 1.4 / taker 3.5 bps a leg through the engine, delay 4 ms; engine fills)\n")
    P("## Gates\n")
    ok0 = len(b) == 615 and sum(1 for r in b if r["kind"] == "stop") == 42 and abs(sum(r["pnl"] for r in b) / 25 - 50.47) < 0.006 and abs(pp(FC["A8"]) - pp(b) - 2.98) < 0.006
    P(f"- **G0 reader:** base `x_e25_cn` {len(b)} trades, {sum(1 for r in b if r['kind'] == 'stop')} stops, Σ {sum(r['pnl'] for r in b) / 25:+.2f} %, {pp(b):+.2f} pp a month; monthly n {[len([r for r in b if r['mo'] == m]) for m in MON]}; "
      f"A8 {len(FC['A8'])} trades, Δ vs base {pp(FC['A8']) - pp(b):+.2f} pp a month (TK-1036: +2.98). G0 {'PASS' if ok0 else 'FAIL'}.")
    g1 = None
    if os.path.exists(MASK_CSV):
        g1 = open(SCORES_CSV).read() == open(MASK_CSV).read()
        n = sum(1 for _ in open(SCORES_CSV)) - 1
        P(f"- **G1 no look-ahead:** the NATR30h / NATR14d / NATR5m / BIG60 / MAD / age table rebuilt with every bar from the month start on masked (`score48.py --mask`): {n} (month, coin) rows, files byte-identical: {g1}. G1 {'PASS' if g1 else 'FAIL'}.")
    P("- **G2 / G3 (engine):** see the R3 section (`xk48.py cmp`).")
    # age cross-check against the stored `age` column (TK-1003 rows)
    st = {}
    for r in csv.DictReader(open("/data/tk1040/in/rows1003.csv")):
        if r["cell"] == "K0N":
            st[(r["sym"], int(r["sig"]))] = float(r["age"])
    ag = AGEF["L1"]
    n_eq = n_df = n_na = 0
    for i, r in enumerate(FC["L1"]):
        s = st.get((r["sym"], r["sig"]))
        if s is None or np.isnan(ag[i]):
            n_na += 1
        elif abs(s - ag[i]) < 1.0:
            n_eq += 1
        else:
            n_df += 1
    y60 = int((ag < 60).sum())
    P(f"- **Age at the signal** (first 1-minute bar in the store → signal day, `score48.py` column `first`) against the stored `age` of TK-1003: equal {n_eq}, differ {n_df}, no stored value {n_na}; Y30 / Y60 / Y90 on the 615 base trades: {int((ag < 30).sum())} / {y60} / {int((ag < 90).sum())} (pre-count 119 / 164 / 189); coins of scores not in the TK-1040 coin index: {len(MISS)}.")
    x0 = LA["L1"]
    nip = int((x0["ok"] & ~INPOOL[np.clip(x0["sm"], 0, None), x0["ci"]]).sum())
    P(f"- **Rows outside the lists' reach (base L1, 615 trades):** signal month outside the 16 (untouched, kept in every cell) {int((~x0['ok']).sum())}; coin not in the signal month's pool (treated as having no score: kept only by `+U` or Y) {nip}.")
    # G5
    P("\n- **G5 pools and counts** (month: pool coins · valid NATR / BIG / MAD · unscored NATR · k of N20 / N40 / N60 · young coins in the pool at the month start (age < 60) · kept coins N20 / (cell 18 N20+U) · base trades by signal month · kept by cell 4 / cut · kept by cell 18 / cut):\n")
    P("| month | pool | valid N | valid B | valid M | unscored N | k N20 / 40 / 60 | young pool coins | kept coins N20 | kept coins N20+U | base trades | cell 4 kept / cut | cell 18 kept / cut |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    x = LA["L1"]
    k4, k18 = CELLS[3].kf(), CELLS[17].kf()
    ks = [top_mat("natr30h", q)[1] for q in (.2, .4, .6)]
    for mi, m in enumerate(MON):
        ymo = int(sum(1 for ci in np.flatnonzero(INPOOL[mi]) if COINS[ci] in FIRST and (R.LS.mstart(m) // DAYMS - FIRST[COINS[ci]]) < 60))
        inm = x["ok"] & (x["sm"] == mi)
        P(f"| {m} | {int(INPOOL[mi].sum())} | {int(SM['natr30h'][1][mi].sum())} | {int(SM['big60'][1][mi].sum())} | {int(SM['mad'][1][mi].sum())} | {int((INPOOL[mi] & ~SM['natr30h'][1][mi]).sum())} | "
          f"{ks[0][mi]} / {ks[1][mi]} / {ks[2][mi]} | {ymo} | {ks[0][mi]} | {ks[0][mi] + int((INPOOL[mi] & ~SM['natr30h'][1][mi]).sum())} | {int(inm.sum())} | {int((k4 & inm).sum())} / {int((~k4 & inm).sum())} | {int((k18 & inm).sum())} / {int((~k18 & inm).sum())} |")
    P("\n- Month-start pool = the coins trading on the 1st (survivorship note): pool coins whose first bar is after the month's 1st = " + str(sum(int(sum(1 for ci in np.flatnonzero(INPOOL[mi]) if COINS[ci] in FIRST and FIRST[COINS[ci]] > R.LS.mstart(m) // DAYMS)) for mi, m in enumerate(MON))) + " coin-months (kept in the pool as the engine lists them).")
    # overlaps in coins and trades
    nm_ = {c.name.split(" ")[0]: c for c in CELLS}
    P("\n- **Overlap of N20 / B20 / C20 / Y60** (pooled coin-months of the score part; base trades kept by each and by both): ")
    sets = {"N20": top_mat("natr30h", .2)[0], "B20": top_mat("big60", .2)[0], "M20": top_mat("mad", .2)[0], "C20": top_mat("C", .2)[0]}
    rowsT = []
    for a_ in sets:
        for b_ in sets:
            if a_ < b_:
                rowsT.append(f"{a_}∩{b_}: coin-months {int((sets[a_] & sets[b_]).sum())} of {int(sets[a_].sum())} / {int(sets[b_].sum())}")
    ya = young(AGEF["L1"], 60)
    for a_ in sets:
        kv = np.where(x["ok"], sets[a_][np.clip(x["sm"], 0, None), x["ci"]], False)
        rowsT.append(f"{a_} trades {int(kv.sum())}, ∩ Y60 {int((kv & ya).sum())} (Y60 trades {int(ya.sum())})")
    P("; ".join(rowsT) + ".")
    # unscored split by age (critic v2 FIX 2) and G8
    P("\n- **Unscored coin-months by score and the age at the signal of their base trades (critic v2 FIX 2; `+U` cells read with a note if the ≥ 60 d part carries ≥ 20 % of the U trades):**\n")
    P("| score | unscored pool coin-months | with age at the month start < 60 / ≥ 60 / no first bar | base trades on unscored coins (signal month) | of them age < 60 / ≥ 60 d | share ≥ 60 d |\n|---|---|---|---|---|---|")
    unote = {}
    for sc in ("natr30h", "big60", "mad"):
        un = INPOOL & ~SM[sc][1]
        ym = []
        for mi, m in enumerate(MON):
            for ci in np.flatnonzero(un[mi]):
                s = COINS[ci]
                ym.append(np.nan if s not in FIRST else R.LS.mstart(m) // DAYMS - FIRST[s])
        ym = np.array(ym)
        kv = np.where(x["ok"], un[np.clip(x["sm"], 0, None), x["ci"]], False)
        a_ = AGEF["L1"]
        n_y, n_o = int((kv & (a_ < 60)).sum()), int((kv & ~(a_ < 60)).sum())
        unote[sc] = n_o / max(1, n_y + n_o)
        P(f"| {sc} | {int(un.sum())} | {int((ym < 60).sum())} / {int((ym >= 60).sum())} / {int(np.isnan(ym).sum())} | {n_y + n_o} | {n_y} / {n_o} | {100 * unote[sc]:.0f} % |")
    P("\n- **G8 zero-return share and the MAD fallback:** by month (pool coins): fallback coin-months (zero-return share ≥ 0.5, MAD5 ÷ √5) · coins with MAD = 0 · coin-months unscored for the < 3 000 grid returns case · MAD / MAD0 ratio min / median / max:\n")
    P("| month | pool | fallback | MAD = 0 | unscored MAD (no valid fallback or data) | MAD / MAD0 min / med / max |\n|---|---|---|---|---|---|")
    rows = list(csv.DictReader(open(SCORES_CSV)))
    gn = {}
    for r in rows:
        if r["in_pool"] == "1":
            gn.setdefault(r["month"], []).append(r)
    tot_fb = tot_n = 0
    for m in MON:
        g = gn.get(m, [])
        fb = sum(1 for r in g if r["mad_fb"] == "1")
        z = sum(1 for r in g if r["mad"] not in ("nan", "") and float(r["mad"]) == 0)
        un = sum(1 for r in g if r["mad"] == "nan")
        rt = [float(r["mad"]) / float(r["mad0"]) for r in g if r["mad"] != "nan" and r["mad0"] != "nan" and float(r["mad0"]) > 0 and r["mad_fb"] == "0"]
        tot_fb += fb
        tot_n += len(g)
        P(f"| {m} | {len(g)} | {fb} | {z} | {un} | " + (f"{min(rt):.2f} / {np.median(rt):.2f} / {max(rt):.2f}" if rt else "—") + " |")
    P(f"\n  Fallback share of pool coin-months: {100 * tot_fb / max(1, tot_n):.1f} % ({tot_fb} of {tot_n}); the > 20 % note threshold is {'EXCEEDED' if tot_fb / max(1, tot_n) > 0.2 else 'not reached'}.")
    fbun = {(r["month"], r["sym"]) for r in rows if r["in_pool"] == "1" and r["zshare"] not in ("nan", "") and float(r["zshare"]) >= 0.5 and r["mad"] == "nan"}
    ntr = sum(1 for i, r in enumerate(FC["L1"]) if (r["sm"], r["sym"]) in fbun)
    P(f"  Frozen edge case (critic v2 FIX 1): coin-months with a zero-return share ≥ 0.5 whose 5-minute fallback has < 3 000 grid returns (unscored, kept by `+U` in cell 20): {len(fbun)}; base trades on them: {ntr}.")
    return ok0 and (g1 is not False), unote


# ---------------------------------------------------------------- the look-null
def lookmask(slot):
    name = {"S6": "S6", "S5": "S5", "C": "C", "S3": "S3", "S4": "S4", "S1": "S1", "S2": "S2", "V30": "V30", "AGE": "natr30h"}[slot]
    return SM[name][1]


def look_null(rho_n, real_pairs, real_pairs_u, cuts=(.2, .4, .6)):
    """K = 9 random persistent scores (the 9 looks of the TK-1040 print) x 3 cuts: list = top q % of the valid coins by the random score u real Y60 (or + the unscored coins); the statistic of a draw = the best
    (Δ − median Δ of the same slot / cut over the draws = the T-persist-union median of the same size)."""
    rhos = {"S6": .98, "S5": .08, "C": .66, "S3": .75, "S4": .85, "S1": .97, "S2": .79, "V30": .72, "AGE": rho_n}
    slots = list(rhos)
    rng = np.random.default_rng(10480)
    x = LA["L1"]
    y60 = young(AGEF["L1"], 60)
    D = {"age": np.zeros((NDR, 9, 3)), "u": np.zeros((NDR, 9, 3))}
    for d in range(NDR):
        for si, sl in enumerate(slots):
            ok = lookmask(sl)
            U = R.persist_u(rng, rhos[sl])
            for ci_, q in enumerate(cuts):
                KM = np.zeros((NM, NC), bool)
                for mi in range(NM):
                    idx = np.flatnonzero(ok[mi])
                    if len(idx) >= LS.MIN_VALID:
                        KM[mi, idx[np.argsort(-U[mi][idx])][:LS.klist(len(idx), q)]] = True
                ka = keepvec_of("L1", KM, 60, None) | y60
                ku = keepvec_of("L1", KM | ~ok, None, None)
                for key, kv in (("age", ka), ("u", ku)):
                    a, b, _s = dvec("L1", kv)
                    D[key][d, si, ci_] = (a * 5 + b * 11) / 16
    res = {}
    for key in D:
        med = np.median(D[key], axis=0)
        mg = D[key] - med
        best9 = mg.reshape(NDR, -1).max(1)
        sl3 = [slots.index(s) for s in ("C", "V30", "AGE")]
        best3 = mg[:, sl3, :].reshape(NDR, -1).max(1)
        res[key] = dict(k9=pq(best9), k3=pq(best3), max9=float(best9.max()), rho=rhos)
    return res


# ---------------------------------------------------------------- report
def main():
    os.makedirs(OUT, exist_ok=True)
    rho = None
    ok_g = True
    # gates need rho only for printing order; stage 0 is printed BEFORE the look-null is drawn (protocol G7)
    ok_g, unote = gates(None)
    rho = stage0()
    P("\n- the ρ of NATR30h, BIG60, MAD printed above is the ρ of the AGE slot of the look-null and the ρ of the T-persist twin of each cell.")
    RHO = {"natr30h": rho["natr30h"], "big60": rho["big60"], "mad": rho["mad"], "C": rho["C"], "V30": rho["V30"]}
    P("\n## Trial counter\n\n20 cells in this protocol; 43 cumulative on the coin-list line (TK-1040's 23 + 20). Not trials: the V30 twin, NATR14d / NATR5m twins, MAD0, nulls, the 7 look-null counterpart lists (B60 ∪ Y60, C40 / C60 ∪ Y60, N40 / N60 / B40 / B60 + U).\n")
    res = {}
    for c in CELLS + EXTRA:
        rc = float(np.clip(RHO.get(c.score, 1.0), 0, 1)) if c.parts else 1.0
        nl = nulls(c, rc)
        res[c.name] = evaluate_cell(c, nl)
        res[c.name]["rho"] = rc
    nr = float(np.clip(rho["natr30h"], 0, 1))
    P("\n## Look-null (family null, selection-aware; K = 9 random persistent scores × 3 cuts; " + str(NDR) + " draws, seed 10480): best (Δ − same-slot median Δ), pp a month\n")
    ln = look_null(nr, None, None)
    for key, lab in (("age", "∪ real Y60 (cells 1-17)"), ("u", "+ real unscored (cells 18-20, look-null-U)")):
        v = ln[key]
        P(f"- {lab}: K = 9: p5 / p50 / p95 {v['k9'][0]:+.2f} / {v['k9'][1]:+.2f} / {v['k9'][2]:+.2f}, max {v['max9']:+.2f}; K = 3 (C, V30, AGE slots): p5 / p50 / p95 {v['k3'][0]:+.2f} / {v['k3'][1]:+.2f} / {v['k3'][2]:+.2f}.")
    # real counterpart: best margin of the real lists
    def marg(c):
        r = res[c.name]
        return (r["nl"]["real"][0] * 5 + r["nl"]["real"][1] * 11) / 16 - r["nl"]["union"]["pp"][1]
    real_age = [(c, marg(c)) for c in (BYNAME["N20 ∪ Y60 (H1)"], BYNAME["N40 ∪ Y60"], BYNAME["N60 ∪ Y60"], BYNAME["B20 ∪ Y60 (H2)"], BYNAME["B40 ∪ Y60"], BYNAME["B60 ∪ Y60 (look-null counterpart)"],
                                 BYNAME["C20 ∪ Y60 (TK-1040 composite)"], BYNAME["C40 ∪ Y60 (look-null counterpart)"], BYNAME["C60 ∪ Y60 (look-null counterpart)"])]
    real_u = [(c, marg(c)) for c in (BYNAME["N20 + U (H1u)"], BYNAME["N40 + U (look-null-U counterpart)"], BYNAME["N60 + U (look-null-U counterpart)"], BYNAME["B20 + U (H2u)"],
                                    BYNAME["B40 + U (look-null-U counterpart)"], BYNAME["B60 + U (look-null-U counterpart)"])]
    ba, bu = max(real_age, key=lambda t: t[1]), max(real_u, key=lambda t: t[1])
    P(f"- Real counterpart (best of {{N, B, C}} × 3 cuts ∪ Y60): {ba[1]:+.2f} ({ba[0].name}) against the K = 9 p95 {ln['age']['k9'][2]:+.2f} → {'ABOVE' if ba[1] > ln['age']['k9'][2] else 'not above'}; K = 3 p95 {ln['age']['k3'][2]:+.2f} → {'ABOVE' if ba[1] > ln['age']['k3'][2] else 'not above'}.")
    P(f"- Real counterpart (look-null-U, best of {{N, B}} × 3 cuts + U): {bu[1]:+.2f} ({bu[0].name}) against the K = 9 p95 {ln['u']['k9'][2]:+.2f} → {'ABOVE' if bu[1] > ln['u']['k9'][2] else 'not above'}; K = 3 p95 {ln['u']['k3'][2]:+.2f}; M20 + U margin {marg(BYNAME['M20 + U']):+.2f}.")
    # labels
    labs, bar = {}, {}
    for c in CELLS:
        r = res[c.name]
        look = ln["u" if c.U else "age"]["k9"][2]
        n_, t_ = ladder(r, look, ok_g)
        if c.U and unote.get(c.U, 0) >= 0.2:
            t_ += f" [note: the ≥ 60 d part carries {100 * unote[c.U]:.0f} % of the U trades]"
        labs[c.name] = (n_, t_ + " — seen only, found after the look")
        bar[c.name] = bars(r)
    # ---- falsifiers and the cross-reading of the ladder (protocol §12, written before the run)
    P("\n## Pre-written falsifiers and the cross-reading (protocol §12; a label at THIS definition, never a closure)\n")
    for no in (4, 13, 18, 19):
        c = CELLS[no - 1]
        r = res[c.name]
        nl = r["nl"]
        p95a, p95b = nl["persist1"]["pp"][2], nl["persistr"]["pp"][2]
        f1 = labs[c.name][0] in (2, 3) or r["dp"] <= p95a
        b, bb = r["blk"], BBLK[c.ln]
        f2 = b["gap"] >= bb["gap"]
        P(f"- cell {no} {c.name}: first half (holds the month %): label {labs[c.name][0]}; pooled Δ {r['dp']:+.2f} against T-persist ρ=1 p95 {p95a:+.2f} (ρ-matched p95 {p95b:+.2f}) → {'WRONG at this definition' if f1 else 'not falsified'}; "
          f"second half (перехай lower or equal): {b['gap']} d against base {bb['gap']} d → {'WRONG at this definition' if f2 else 'not falsified'}.")
    l4, l13, l16, l18, l19 = (labs[CELLS[i - 1].name][0] for i in (4, 13, 16, 18, 19))
    P(f"- cross-reading: cells 4 / 13 read {l4} / {l13}, cell 16 (TK-1040 composite) reads {l16}: " + ("the C result was the look (plain cells read 2, 3 or 7 while cell 16 reads 4-6)." if l16 in (4, 5, 6) and all(v in (2, 3, 7) for v in (l4, l13)) else "no cell of the plain pair or of the C row reads 4-6, so neither sentence of §12 applies") +
      f"; age part: cell 4 reads {l4}, cell 18 reads {l18} (13 vs 19: {l13} / {l19}): " + ("the age part carries it (4 reads 4-6 while 18 reads 2, 3 or 7)." if l4 in (4, 5, 6) and l18 in (2, 3, 7) else "the age part is not read as carrying a holding list (no cell 4 / 13 reads 4-6)."))
    # ---- main table
    P("\n## The 20 cells (Δ = cell − base of the SAME line, pp of the deposit a month; first-come set recomputed after the skip, knock-on kept; nulls = post-hoc vectors on the first-come rows, no knock-on)\n")
    P("| # | cell | line | kept / cut trades 25 / 26 | Δ 2025 | Δ 2026 | Δ pooled | interval pooled (90 %) | T-match pooled p5/p50/p95 | T-persist ρ=1 p95 | T-persist ρ-matched p95 | T-count p95 | T-state 25 / 26 | T-persist∪ (or +U) p50 → margin | V30 twin 25 / 26 | stops cut ÷ trades cut | candidate / works / few bars | position of Δ in T-match / T-persist ρ=1 / T-persist ρ-matched draws (percentile) | label |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        r = res[c.name]
        nl = r["nl"]
        tm = nl["match"]["pp"]
        un = nl.get("union")
        tot_tr = sum(r["kept"]) + sum(r["cut"])
        sc_ = (r["stops_cut"] / 42) / max(1e-9, sum(r["cut"]) / tot_tr) if sum(r["cut"]) else float("nan")
        cand, works, few = bars(r)
        yn = lambda b: "yes" if b else "no"
        P(f"| {c.no} | {c.name} | {c.ln} | {r['kept'][0]} / {r['cut'][0]} · {r['kept'][1]} / {r['cut'][1]} | {r['d25']:+.2f} | {r['d26']:+.2f} | {r['dp']:+.2f} | [{r['ci'][0]:+.2f}, {r['ci'][1]:+.2f}] | "
          f"{tm[0]:+.2f}/{tm[1]:+.2f}/{tm[2]:+.2f} | {nl['persist1']['pp'][2]:+.2f} | {nl['persistr']['pp'][2]:+.2f} | {nl['count']['pp'][2]:+.2f} | {nl['state'][0]:+.2f} / {nl['state'][1]:+.2f} | "
          + (f"{un['pp'][1]:+.2f} → {r['dp'] - un['pp'][1]:+.2f}" if un else "—") + " | " + (f"{nl['v30'][0]:+.2f} / {nl['v30'][1]:+.2f}" if "v30" in nl else "—") + f" | {sc_:.2f} | {yn(cand)} / {yn(works)} / {yn(few)} | {100 * (nl['match']['raw'] <= r['dp']).mean():.0f} / {100 * (nl['persist1']['raw'] <= r['dp']).mean():.0f} / {100 * (nl['persistr']['raw'] <= r['dp']).mean():.0f} | {labs[c.name][0]} {labs[c.name][1]} |")
    ranked = sorted(CELLS, key=lambda c: -(res[c.name]["dp"] - res[c.name]["nl"]["match"]["pp"][1]))
    P("\n**Rank by Δ − T-match pooled p50 (orders the work, cuts nothing):** " + " · ".join(f"{c.no} {c.name} {res[c.name]['dp'] - res[c.name]['nl']['match']['pp'][1]:+.2f}" for c in ranked[:10]))
    P("\n**Per-year T-match bands (p5 / p50 / p95), 2025 · 2026:** " + " · ".join(f"{c.no}: {res[c.name]['nl']['match']['p25'][0]:+.2f}/{res[c.name]['nl']['match']['p25'][1]:+.2f}/{res[c.name]['nl']['match']['p25'][2]:+.2f} · {res[c.name]['nl']['match']['p26'][0]:+.2f}/{res[c.name]['nl']['match']['p26'][1]:+.2f}/{res[c.name]['nl']['match']['p26'][2]:+.2f}" for c in CELLS))
    P("\n**Knock-on rows (non-first-come rows that enter after a skip) and Δ without the best month / best coin / top 5 trades (pp a month):** " + " · ".join(
        f"{c.no}: knock {len(res[c.name]['knock'])}, {res[c.name]['wo']['month']:+.2f} / {res[c.name]['wo']['coin']:+.2f} / {res[c.name]['wo']['top5']:+.2f}" for c in CELLS))
    # ---- RULEBOOK section 5 metric set: перехай first, per cell, against the base of the line
    P("\n## Metric set per cell (RULEBOOK §5; first number перехай = max days to a new P&L high, exit-day axis; money = % of the deposit, $ on $500 = % × 5; base of the same line in the first two rows)\n")
    P("| list | перехай, days | max DD % ($) | WR % | Sharpe (daily × √365) | max stops / minuses in a row | n trades · stops · small minuses | R:R (avg win ÷ avg loss) | pp a month ($ a month) |\n|---|---|---|---|---|---|---|---|---|")
    mt = [("base L1", FC["L1"], RB.block(FC["L1"], FC["L1"], MON)), ("base A8", FC["A8"], RB.block(FC["A8"], FC["A8"], MON))] + [(f"{c.no} {c.name}", res[c.name]["cell"], res[c.name]["blk"]) for c in CELLS]
    for nm_, rr, b in mt:
        w = [r["pnl"] for r in rr if r["pnl"] > 0]
        l_ = [r["pnl"] for r in rr if r["pnl"] <= 0]
        rrv = (sum(w) / len(w)) / (-sum(l_) / len(l_)) if w and l_ else float("nan")
        P(f"| {nm_} | {b['gap']} | {b['dd']:.1f} ({b['dd'] * 5:.1f} $) | {100 * len(w) / max(1, len(rr)):.0f} | {b['sh_day']:.2f} | {b['run_stop']} / {b['run_minus']} | {len(rr)} · {b['stops']} · {b['minus']} | {rrv:.2f} | {b['tot']:+.2f} ({b['tot'] * 5:+.1f} $) |")
    # ---- vessel enrichment per year: the share of the stops cut ÷ the share of trades cut, against the share of long wins cut ÷ the share of trades cut (RULEBOOK §4: a skip filter is judged by stop enrichment)
    P("\n## Stop enrichment per year (stops cut % ÷ trades cut %  :  long wins cut % ÷ trades cut %; n = trades cut; > 1 = the cut part is richer in that class than the average trade)\n")
    P("| # | cell | 2025: stops cut ÷ trades cut | 2025: long wins cut ÷ trades cut | 2025 n cut | 2026: stops | 2026: long wins | 2026 n cut | stops cut n · $ (dropped base trades) | small minuses cut n · $ | long wins cut n · $ |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        x = LA[c.ln]
        kv = c.kf()
        cells_ = []
        for yy in (x["y0"], x["y1"]):
            nc_ = int((~kv & yy).sum())
            if nc_ == 0:
                cells_ += ["—", "—", "0"]
                continue
            fcut = nc_ / int(yy.sum())
            cells_ += [f"{(~kv & x['kd'] & yy).sum() / max(1, (x['kd'] & yy).sum()) / fcut:.2f}", f"{(~kv & x['lw'] & yy).sum() / max(1, (x['lw'] & yy).sum()) / fcut:.2f}", str(nc_)]
        cutr = [FC[c.ln][i] for i in np.flatnonzero(~kv)]
        sk = [r["pnl"] / 25 * 5 for r in cutr if r["kind"] == "stop"]
        mn = [r["pnl"] / 25 * 5 for r in cutr if r["kind"] != "stop" and r["pnl"] <= 0]
        lw = [r["pnl"] / 25 * 5 for r in cutr if r["kind"] == "trail"]
        P(f"| {c.no} | {c.name} | " + " | ".join(cells_) + f" | {len(sk)} · {sum(sk):+.0f} $ | {len(mn)} · {sum(mn):+.0f} $ | {len(lw)} · {sum(lw):+.0f} $ |")
    # Holm / DSR info column
    from scipy.stats import norm
    fam = [("N (cell 4)", "N20 ∪ Y60 (H1)"), ("B (cell 13)", "B20 ∪ Y60 (H2)"), ("MAD (cell 20)", "M20 + U"), ("age (cell 8)", "Y60")]
    pv = []
    for lab, nm in fam:
        r = res[nm]
        raw = r["nl"]["persistr"]["raw"]
        pv.append(float((1 + (raw >= r["dp"]).sum()) / (len(raw) + 1)))
    order = np.argsort(pv)
    holm = [0.0] * 4
    run = 0.0
    for rk, i in enumerate(order):
        run = max(run, min(1.0, (4 - rk) * pv[i]))
        holm[i] = run
    sr = {}
    for c in CELLS:
        d = RB.daily(res[c.name]["cell"])
        sr[c.name] = float(d.mean() / d.std(ddof=1)) if d.std() > 0 else 0.0
    vs = float(np.var(list(sr.values()), ddof=1))
    emax = math.sqrt(vs) * ((1 - 0.5772) * norm.ppf(1 - 1 / 43) + 0.5772 * norm.ppf(1 - 1 / (43 * math.e)))
    P("\n**Info column (never a reason to drop; В-282):** Holm over the 4 scores of the pooled Δ against the draws of the ρ-matched T-persist (one-sided empirical p = (1 + draws ≥ Δ) / (draws + 1)): " + " · ".join(f"{lab} p {pv[i]:.2f} → Holm {holm[i]:.2f}" for i, (lab, _) in enumerate(fam))
      + f"; deflated Sharpe on the daily P&L of each headline against the expected best of 43 trials (daily Sharpe variance over the 20 cells {vs:.2e}, E[max] {emax:.3f}): " + " · ".join(
          f"{c.no} DSR {float(norm.cdf((sr[c.name] - emax) * math.sqrt(RB.NDAY - 1))):.2f}" for c in CELLS if c.no in (4, 13, 18, 19)) + " (skew / kurtosis term not applied: the daily series is mostly zeros; indicative only).")
    # ---- monthly tables and B-299 block
    P("\n## Monthly tables (В-299; entry month; Δ vs the base of the line; list size and trades cut by SIGNAL month in the last column)\n")
    for ln_ in ("L1", "A8"):
        P(RB.month_table(FC[ln_], FC[ln_], MON, label=f"base {ln_} (`{R.ROOT[ln_][1]}`)") + "\n")
    show = [c for c in CELLS if c.no in (4, 13, 15, 16, 18, 19, 20)] + [c for c in CELLS if labs[c.name][0] in (4, 5, 6) and c.no not in (4, 13, 15, 16, 18, 19, 20)]
    for c in ranked[:1]:
        if c not in show:
            show.append(c)
    P("**Stops n · $ and small minuses n · $ by entry month ($ on $500 = % × 5; base L1, then the cells shown below)**\n")
    lst = [("base L1", FC["L1"])] + [(f"{c.no}", res[c.name]["cell"]) for c in show if c.ln == "L1"]
    P("| month | " + " | ".join(f"{n_} stops n·$ / minuses n·$" for n_, _ in lst) + " |\n|---|" + "---|" * len(lst))
    for m in MON:
        cellsx = []
        for _, rr in lst:
            st = [r["pnl"] / 25 * 5 for r in rr if r["mo"] == m and r["kind"] == "stop"]
            mn = [r["pnl"] / 25 * 5 for r in rr if r["mo"] == m and r["kind"] != "stop" and r["pnl"] <= 0]
            cellsx.append(f"{len(st)}·{sum(st):+.0f} / {len(mn)}·{sum(mn):+.0f}")
        P(f"| {m} | " + " | ".join(cellsx) + " |")
    P("")
    cols = {"base L1": FC["L1"], "base A8": FC["A8"]}
    for c in show:
        r = res[c.name]
        x = LA[c.ln]
        kv = c.kf()
        ex = {m: f"kept coins {int((c.KM[i] & INPOOL[i]).sum())} of {int(INPOOL[i].sum())} · cut {int((~kv & x['ok'] & (x['sm'] == i)).sum())} of {int((x['ok'] & (x['sm'] == i)).sum())}" for i, m in enumerate(MON)}
        P(RB.month_table(r["cell"], FC[c.ln], MON, ex, label=f"{c.no} {c.name} (line {c.ln}) — {labs[c.name][0]} {labs[c.name][1]}") + "\n")
    for c in CELLS:
        cols[f"{c.no} {c.name}"] = res[c.name]["cell"]
    names = list(cols)
    B = {k: RB.block(v, FC["A8"] if (k.startswith("17 ") or k == "base A8") else FC["L1"], MON) for k, v in cols.items()}
    P("## Robustness block (В-299), all 20 cells + both bases, in three tables\n")
    for part in (names[:8], names[8:15], names[15:]):
        P(RB.block_table(part, B) + "\n")
    P("## Stability sub-label (cells labelled 4-6)\n")
    any46 = False
    for c in CELLS:
        if labs[c.name][0] in (4, 5, 6):
            any46 = True
            b, bb = res[c.name]["blk"], BBLK[c.ln]
            cmpf = lambda v, w: "lower" if v < 0.9 * w else "higher" if v > 1.1 * w else "same"
            P(f"- {c.no} {c.name}: перехай {b['gap']} d vs base {bb['gap']} d → {cmpf(b['gap'], bb['gap'])}; max DD {b['dd']:.1f} % vs {bb['dd']:.1f} % → {cmpf(b['dd'], bb['dd'])}.")
    if not any46:
        P("- no cell is labelled 4-6; the perехай and max DD of the headline cells against the base are in the robustness block (second half of the thesis, falsifier: перехай ≥ base on cells 4, 13, 18, 19): " + " · ".join(
            f"{c.no}: {res[c.name]['blk']['gap']} d vs base {BBLK[c.ln]['gap']} d" for c in CELLS if c.no in (4, 13, 18, 19)))
    P("\n## Vessel split (whole period, n · Σ % of the deposit; long wins = trail exits, small wins = rt exits > 0, small minuses = rt exits ≤ 0, stops)\n")
    P("| list | trades | WR % | long wins | small wins | small minuses | stops | avg long win % (n) | avg small minus % (n) | avg stop % (n) |\n|---|---|---|---|---|---|---|---|---|---|")
    for k, v in cols.items():
        g = {"lw": [r["pnl"] / 25 for r in v if r["kind"] == "trail"], "sw": [r["pnl"] / 25 for r in v if r["kind"] == "rt" and r["pnl"] > 0],
             "sm": [r["pnl"] / 25 for r in v if r["kind"] == "rt" and r["pnl"] <= 0], "st": [r["pnl"] / 25 for r in v if r["kind"] == "stop"]}
        av = lambda a: f"{sum(a) / len(a):+.3f} ({len(a)})" if a else "—"
        P(f"| {k} | {len(v)} | {100 * sum(1 for r in v if r['pnl'] > 0) / max(1, len(v)):.0f} | " + " | ".join(f"{len(g[x])} · {sum(g[x]):+.1f}" for x in ("lw", "sw", "sm", "st")) + f" | {av(g['lw'])} | {av(g['sm'])} | {av(g['st'])} |")
    P("\n## Each quarter separately (P&L % / Δ vs base / n / stops; line L1 cells)\n")
    qc = [k for k in names if k not in ("base L1", "base A8") and not k.startswith("17 ")]
    P(RB.quarter_table(qc[:10], cols, FC["L1"], MON) + "\n")
    P(RB.quarter_table(qc[10:], cols, FC["L1"], MON))
    P("\n## Parameter neighbourhood (cuts 20 / 40 / 60 % and ages 30 / 60 / 90 d: plateau or spike?)\n")
    P("| family | cell | Δ pooled | Δ 2025 | Δ 2026 | kept / cut trades | label |\n|---|---|---|---|---|---|---|")
    for fam_, nms in (("NATR cut, score alone", [1, 2, 3]), ("NATR cut ∪ Y60", [4, 5, 6]), ("age alone", [7, 8, 9]), ("N20 ∪ age", [10, 4, 11]), ("BIG60 cut", [12, 13, 14])):
        for no in nms:
            c = CELLS[no - 1]
            r = res[c.name]
            P(f"| {fam_} | {c.no} {c.name} | {r['dp']:+.2f} | {r['d25']:+.2f} | {r['d26']:+.2f} | {sum(r['kept'])} / {sum(r['cut'])} | {labs[c.name][0]} |")
    # ---- coin line, tail line
    P("\n## Coin line (his «многовато монет»)\n")
    base_coins = {r["sym"] for r in FC["L1"]}
    P("| cell | kept pool coins by month (min / median / max) | coins traded in 16 months | of the base's " + str(len(base_coins)) + " | trades |\n|---|---|---|---|---|")
    for c in CELLS:
        kc = [int((c.KM[i] & INPOOL[i]).sum()) for i in range(NM)]
        tr = {r["sym"] for r in res[c.name]["cell"]}
        P(f"| {c.no} {c.name} | {min(kc)} / {int(np.median(kc))} / {max(kc)} (pool {int(np.median(INPOOL.sum(1)))}) | {len(tr)} | {len(tr)} of {len(base_coins)} | {len(res[c.name]['cell'])} of {len(FC[c.ln])} |")
    tail_line(res, labs)
    twins(res)
    coin_lists(res)
    json.dump({c.name: dict(no=c.no, d25=res[c.name]["d25"], d26=res[c.name]["d26"], dp=res[c.name]["dp"], ci=res[c.name]["ci"], label=labs[c.name][0], label_text=labs[c.name][1],
                            kept=res[c.name]["kept"], cut=res[c.name]["cut"], gap=res[c.name]["blk"]["gap"], dd=res[c.name]["blk"]["dd"], nonneg=res[c.name]["blk"]["nonneg"],
                            tm=res[c.name]["nl"]["match"]["pp"], tp1=res[c.name]["nl"]["persist1"]["pp"], tpr=res[c.name]["nl"]["persistr"]["pp"], rho=res[c.name]["rho"]) for c in CELLS},
              open(f"{OUT}/cells48.json", "w"), indent=1, default=float)
    P("\n## Forward cells (frozen, §5)\n\nCells 4, 13, 18, 19, 16 and 15 on L1, same engine and code, frozen base L1 exit; D0 = 14.12.2026 (the first full UTC day after the PS-1387 timestamp 13.12.2026 16:27 GMT+4); days 11.12 … 13.12 are not used; "
      "no forward day was read by this run (score48.py guard). One label at ≥ 120 calendar days of new entries AND ≥ 150 base setups. The labels above are on seen data only.")


def coin_lists(res):
    """RULEBOOK §5 / protocol §8: the trade-by-trade list of the AFFECTED trades by coin for the headline cells (4, 13, 18, 19), the sum without its top 3, the result by coin; writes trades48.csv and coins48.md (% of the deposit)."""
    rows, md = [], ["# TK-1048: affected trades and result by coin (headline cells 4, 13, 18, 19; line L1; % of the deposit, position = deposit; Δ = cell − base; dropped = base trades of coins outside the keep set)\n"]
    for c in CELLS:
        if c.no not in (4, 13, 18, 19):
            continue
        r = res[c.name]
        bk, ck = {RB.skey(x): x for x in r["base"]}, {RB.skey(x): x for x in r["cell"]}
        aff = {}
        for k in set(bk) | set(ck):
            if (k in bk) != (k in ck):
                x = bk.get(k) or ck.get(k)
                b, c_ = (bk[k]["pnl"] / 25 if k in bk else 0.0), (ck[k]["pnl"] / 25 if k in ck else 0.0)
                aff[k] = dict(sym=x["sym"], sm=x["sm"], mo=x["mo"], kind=x["kind"], base=b, cell=c_, d=c_ - b, knock=k not in bk)
                rows.append([c.no, x["sym"], x["sm"], x["mo"], x["day"], x["kind"], f"{b:.4f}", f"{c_:.4f}", f"{c_ - b:.4f}", int(k not in bk)])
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
        md.append(f"\n## {c.no} {c.name}: {len(aff)} affected trades on {len(bycoin)} coins\n")
        md.append(f"- Σ base P&L of the affected trades {totb:+.1f} % (without its top 3 trades {totb - sum(gb[:3]):+.1f} %); Σ Δ {tot:+.1f} % = {tot / 16:+.2f} pp a month (without the top 3 Δ trades {tot - sum(ds[:3]):+.1f} % = {(tot - sum(ds[:3])) / 16:+.2f}; without the best coin {(tot - max(g['d'] for g in bycoin.values())) / 16:+.2f}; without the top 3 coins {(tot - sum(sorted((g['d'] for g in bycoin.values()), reverse=True)[:3])) / 16:+.2f})")
        md.append(f"- by kind: stops {sum(1 for a in aff.values() if a['kind'] == 'stop')}, long wins {sum(1 for a in aff.values() if a['kind'] == 'trail')}, rt exits {sum(1 for a in aff.values() if a['kind'] == 'rt')}; knock-on trades {sum(1 for a in aff.values() if a['knock'])}\n")
        md.append("| coin | affected n | stops | long wins | Σ base % | Σ Δ % | Σ Δ without its best trade % |\n|---|---|---|---|---|---|---|")
        for sym, g in sorted(bycoin.items(), key=lambda kv: kv[1]["d"]):
            md.append(f"| {sym} | {g['n']} | {g['stops']} | {g['lw']} | {g['base']:+.2f} | {g['d']:+.2f} | {g['d'] - max(g['ds']):+.2f} |")
    with open(f"{OUT}/trades48.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["cell", "sym", "signal_month", "entry_month", "entry_day", "kind", "base_pnl_pct", "cell_pnl_pct", "delta_pct", "knock_on"])
        w.writerows(rows)
    open(f"{OUT}/coins48.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
    P("\n## Affected trades by coin: `trades48.csv`, `coins48.md` (headline cells 4, 13, 18, 19); " + " · ".join(l for l in md if l.startswith("- Σ base")))


def tail_line(res, labs):
    P("\n## Tail line (his «разъебёт»): kept against dropped, base trades of line L1\n")
    x = LA["L1"]
    fc = FC["L1"]
    nat = SM["natr30h"][0]
    rk = np.full(x["n"], np.nan)
    for i, r in enumerate(fc):
        mi = x["sm"][i] if x["ok"][i] else -1
        if mi >= 0 and SM["natr30h"][1][mi, x["ci"][i]]:
            v = nat[mi][SM["natr30h"][1][mi]]
            rk[i] = (v < nat[mi, x["ci"][i]]).mean()
    P("| cell | set | trades | stops n | avg stop % | stops past −4 % | largest single month loss % (entry month) | 5 worst trades (coin, age d, NATR rank, P&L %) |\n|---|---|---|---|---|---|---|---|")
    for c in CELLS:
        if c.no not in (4, 13, 15, 16, 18, 19, 20):
            continue
        kv = c.kf()
        for lab, m in (("kept", kv), ("dropped", ~kv)):
            idx = np.flatnonzero(m)
            rr = [fc[i] for i in idx]
            st = [r["pnl"] / 25 for r in rr if r["kind"] == "stop"]
            mo = {}
            for r in rr:
                mo[r["mo"]] = mo.get(r["mo"], 0.0) + r["pnl"] / 25
            w5 = sorted(idx, key=lambda i: fc[i]["pnl"])[:5]
            P(f"| {c.no} {c.name} | {lab} | {len(rr)} | {len(st)} | {sum(st) / len(st) if st else float('nan'):+.2f} | {sum(1 for v in st if v < -4)} | {min(mo.values()) if mo else float('nan'):+.1f} | "
              + "; ".join(f"{fc[i]['sym']} {AGEF['L1'][i]:.0f} d {rk[i]:.2f} {fc[i]['pnl'] / 25:+.1f}" for i in w5) + " |")
    P("\n**By quintile of the coin's own score at the signal month (5 = the highest; base trades of L1; stops past −4 % and the avg stop by NATR and by MAD quintile, avg long win by the same quintile; jumpiness = NATR30h ÷ MAD):**\n")
    P("| score | quintile | trades | stops n | avg stop % | stops past −4 % | long wins n | avg long win % | Σ % |\n|---|---|---|---|---|---|---|---|---|")
    ratio = np.where(SM["mad"][1] & SM["natr30h"][1], VAL["natr30h"] / np.where(VAL["mad"] > 0, VAL["mad"], np.nan), np.nan)
    for nm, mat in (("NATR30h", VAL["natr30h"]), ("MAD", VAL["mad"]), ("NATR30h ÷ MAD (jumpiness)", ratio)):
        q = np.full(x["n"], 0)
        for i in range(x["n"]):
            mi = x["sm"][i] if x["ok"][i] else -1
            if mi >= 0 and not np.isnan(mat[mi, x["ci"][i]]):
                col = mat[mi][~np.isnan(mat[mi]) & INPOOL[mi]]
                q[i] = 1 + min(4, int(5 * (col < mat[mi, x["ci"][i]]).mean()))
        for k in (5, 4, 3, 2, 1, 0):
            idx = np.flatnonzero(q == k)
            if not len(idx):
                continue
            rr = [fc[i] for i in idx]
            st = [r["pnl"] / 25 for r in rr if r["kind"] == "stop"]
            lw = [r["pnl"] / 25 for r in rr if r["kind"] == "trail"]
            P(f"| {nm} | {k if k else 'n/a'} | {len(rr)} | {len(st)} | {sum(st) / len(st) if st else float('nan'):+.2f} | {sum(1 for v in st if v < -4)} | {len(lw)} | {sum(lw) / len(lw) if lw else float('nan'):+.2f} | {sum(r['pnl'] for r in rr) / 25:+.1f} |")


def twins(res):
    P("\n## Twins (not trials): NATR14d (daily ATR14), NATR5m (5-minute bars), V30; membership overlap with N20 and the same post-hoc Δ\n")
    P("| twin score | cut | overlap of its top-q coins with N(q) of NATR30h (pooled coin-months) | Δ pooled alone | Δ 2025 / 2026 | Δ pooled ∪ Y60 | kept / cut trades alone |\n|---|---|---|---|---|---|---|")
    for sc in ("natr30h", "natr14d", "natr5m", "V30", "mad"):
        for q in (.2, .4, .6):
            KMq, KMn = top_mat(sc, q)[0], top_mat("natr30h", q)[0]
            ov = int((KMq & KMn).sum()) / max(1, int(KMn.sum()))
            c0 = Cell(0, "tw", "L1", parts=[(sc, q)])
            c1 = Cell(0, "tw", "L1", parts=[(sc, q)], ya=60)
            rr0 = evaluate_cell_light(c0)
            rr1 = evaluate_cell_light(c1)
            P(f"| {sc} | {int(q * 100)} | {ov:.2f} | {rr0[0]:+.2f} | {rr0[1]:+.2f} / {rr0[2]:+.2f} | {rr1[0]:+.2f} | {rr0[3]} / {rr0[4]} |")
    P("\n**MAD vs NATR (§6):** overlap M20 ∩ N20 above; the money reading: Δ of cell 20 (M20 + U) beside cells 1 and 18 in the main table.")


def evaluate_cell_light(c):
    cell = run_keep(OWN[c.ln], c.ko())
    by = lambda rr, y: sum(r["pnl"] for r in rr if (r["mo"] < "2026") == (y == 0)) / 25 / MY[y]
    d25, d26 = by(cell, 0) - by(FC[c.ln], 0), by(cell, 1) - by(FC[c.ln], 1)
    kv = c.kf()
    return (d25 * 5 + d26 * 11) / 16, d25, d26, int(kv.sum()), int((~kv).sum())


if __name__ == "__main__":
    main()
