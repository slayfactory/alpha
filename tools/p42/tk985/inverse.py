"""TK-985 amendment 7 (PS-1343 + critic items 9–10 PS-1344): inverse calculator (a) and the stored-lever part of the feasibility map (b).

  PYTHONUTF8=1 python tools/p42/tk985/inverse.py kb/task/TK-985/data/inverse.md data/tk985/inverse.json [draws]

Basis: stored rows of the two lines, periods of amendment 6 (Aug–Dec 2025, Jan–Nov 2026), position = deposit, L1, first-come, simple month %.
Closed form for R:R / month % / WR; the model columns (P(month < 0), days to a new high, streaks, Sharpe) = M1 on the altered pool
(pool permuted over a resample of the observed exit slots, as Part 1 sim_pool).
"""
import json
import math
import sys

import numpy as np

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

DRAWS = int(sys.argv[3]) if len(sys.argv) > 3 else 400
PER = {"Aug–Dec 2025": ("2025-08-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-01")}
L.YEARS.update(PER)
RRS = (2.0, 3.0, 5.0)
MOS = (3.0, 4.0, 5.0, 7.0)
WRS = (65.0, 70.0)
SEED = 9857


# ---------- vessels (per month) and closed form ----------

def vessels(Y):
    x = Y.x * 100
    nm = len(Y.mos)
    v = {}
    for k, c in (("w", 0), ("s", 1), ("t", 2)):
        s = x[Y.c == c]
        v["n" + k] = len(s) / nm
        v["a" + k] = abs(s.mean()) if len(s) else 0.0
    return v


def st(v):
    N = v["nw"] + v["ns"] + v["nt"]
    nl = v["ns"] + v["nt"]
    Ll = (v["ns"] * v["as"] + v["nt"] * v["at"]) / nl if nl > 0 else 0.0
    R = v["aw"] / Ll if Ll > 0 else float("inf")
    WR = v["nw"] / N
    be = Ll / (v["aw"] + Ll)
    month = v["nw"] * v["aw"] - v["ns"] * v["as"] - v["nt"] * v["at"]
    return dict(N=N, nl=nl, L=Ll, R=R, WR=WR, be=be, edge=WR - be, month=month, stops=v["nt"], small=v["ns"], wins=v["nw"])


def wr_shift(v, WRt):
    """N fixed, losses keep their mix: the vessels at win rate WRt."""
    s = st(v)
    N, nl = s["N"], s["nl"]
    w = dict(v)
    w["nw"] = WRt * N
    lt = (1 - WRt) * N
    w["ns"] = v["ns"] * lt / nl
    w["nt"] = v["nt"] * lt / nl
    return w


def loss_to(v, Lt):
    """avg loss → Lt: stops → small at today's small size first (P2a), then small × g (P2c). Returns (vessels, a_stops, g_small) or None."""
    s = st(v)
    if Lt >= s["L"]:
        return dict(v), 0.0, 1.0
    nl = s["nl"]
    if v["nt"] > 0 and v["at"] > v["as"]:
        k = (s["L"] * nl - Lt * nl) / (v["at"] - v["as"])
        if k <= v["nt"]:
            w = dict(v)
            w["ns"] += k
            w["nt"] -= k
            return w, k / v["nt"], 1.0
    w = dict(v)
    a = 1.0 if v["nt"] > 0 else 0.0
    w["ns"] += w["nt"]
    w["nt"] = 0.0
    g = Lt / w["as"]
    if g <= 0:
        return None
    w["as"] *= g
    return w, a, g


# routes: (name, words, amax, closed form v(a), pool alteration)
def r_p1(v, a):
    w = dict(v); w["aw"] *= 1 + a; return w


def r_p2a(v, a):
    w = dict(v); k = a * v["nt"]; w["ns"] += k; w["nt"] -= k; return w


def r_p2b(v, a):
    w = dict(v); w["at"] *= 1 - a; return w


def r_p2c(v, a):
    w = dict(v); w["as"] *= 1 - a; return w


def r_p3(v, a):
    w = dict(v); nl = v["ns"] + v["nt"]; w["nw"] += a * nl; w["ns"] *= 1 - a; w["nt"] *= 1 - a; return w


def r_p4(v, a):
    w = dict(v)
    for k in ("nw", "ns", "nt"):
        w[k] *= 1 + a
    return w


ROUTES = [("P1", "avg win only", 4.0, r_p1), ("P2a", "stops → small losses only", 1.0, r_p2a), ("P2b", "stop size only", 0.999, r_p2b),
          ("P2c", "small-loss size only", 0.999, r_p2c), ("P3", "win rate only (losses → wins)", 1.0, r_p3), ("P4", "trades only (same mix)", 5.0, r_p4)]
MOVES = {"P1": {"R", "month"}, "P2a": {"R", "month"}, "P2b": {"R", "month"}, "P2c": {"R", "month"}, "P3": {"month", "WR"}, "P4": {"month"}}


def dist(route, v, a):
    if route == "P1":
        return f"avg win +{L.u(100 * a, 0)} % ({L.u(v['aw'], 3)} → {L.u(v['aw'] * (1 + a), 3)} %)"
    if route == "P2a":
        return f"stops −{L.u(a * v['nt'], 2)} a month of {L.u(v['nt'], 2)} (−{L.u(100 * a, 0)} %) → small losses"
    if route == "P2b":
        return f"avg stop −{L.u(100 * a, 0)} % ({L.u(v['at'], 2)} → {L.u(v['at'] * (1 - a), 2)} %)"
    if route == "P2c":
        return f"avg small loss −{L.u(100 * a, 0)} % ({L.u(v['as'], 3)} → {L.u(v['as'] * (1 - a), 3)} %)"
    if route == "P3":
        nl = v["ns"] + v["nt"]
        return f"{L.u(a * nl, 1)} losses a month → wins (−{L.u(100 * a, 0)} % of losses)"
    return f"trades +{L.u(100 * a, 0)} % ({L.u(st(v)['N'], 1)} → {L.u(st(v)['N'] * (1 + a), 1)} a month)"


def solve(fn, v, amax, key, target):
    """smallest a in [0, amax] with st(fn(v, a))[key] ≥ target (monotone increasing); 0 if already; None if beyond."""
    if st(fn(v, 0.0))[key] >= target:
        return 0.0
    if st(fn(v, amax))[key] < target:
        return None
    lo, hi = 0.0, amax
    for _ in range(80):
        mid = (lo + hi) / 2
        if st(fn(v, mid))[key] >= target:
            hi = mid
        else:
            lo = mid
    return hi


# ---------- pools and the model ----------

class Sub:
    def __init__(self, Y, idx):
        self.lo, self.hi, self.nd, self.mos = Y.lo, Y.hi, Y.nd, Y.mos
        self.t, self.m, self.days = Y.t[idx], Y.m[idx], Y.days[idx]


def sim(Y, maker, rng, n=DRAWS):
    """the altered pool is re-drawn in every draw (maker(rng) → x, c), then permuted over a resample of the exit slots."""
    acc = {k: [] for k in ("neg", "gap", "ss", "mm", "sharpe", "dd", "comp", "simple")}
    nm = len(Y.mos)
    for _ in range(n):
        x, c = maker(rng)
        idx = np.sort(rng.choice(len(Y.t), len(x), replace=len(x) > len(Y.t)))
        p = rng.permutation(len(x))
        m = L.metrics(Sub(Y, idx), x[p], c[p])
        acc["neg"].append(m["neg"] / m["nmo"])
        acc["gap"].append(m["gap"])
        acc["ss"].append(m["ss"])
        acc["mm"].append(m["mm"])
        acc["sharpe"].append(m["sharpe"])
        acc["dd"].append(m["dd"])
        acc["comp"].append(m["mean_mo"])
        acc["simple"].append(100 * x.sum() / nm)
    return {k: float(np.mean(v)) for k, v in acc.items()}


def cls_idx(c):
    return {k: np.where(c == v)[0] for k, v in (("w", 0), ("s", 1), ("t", 2))}


def p_scale(x, c, k, g):
    x = x.copy()
    x[c == {"w": 0, "s": 1, "t": 2}[k]] *= g
    return x, c


def p_stops_to_small(x, c, a, rng):
    x, c = x.copy(), c.copy()
    I = cls_idx(c)
    n = int(round(a * len(I["t"])))
    if n and len(I["s"]):
        conv = rng.choice(I["t"], n, replace=False)
        x[conv] = x[rng.choice(I["s"], n, replace=True)]
        c[conv] = 1
    return x, c


def p_wr(x, c, nw_t, rng):
    """convert losses ↔ wins until the pool has nw_t wins (draws from the pool's own classes)."""
    x, c = x.copy(), c.copy()
    I = cls_idx(c)
    los = np.concatenate((I["s"], I["t"]))
    d = int(round(nw_t)) - len(I["w"])
    if d > 0:
        conv = rng.choice(los, min(d, len(los)), replace=False)
        x[conv] = x[rng.choice(I["w"], len(conv), replace=True)]
        c[conv] = 0
    elif d < 0:
        conv = rng.choice(I["w"], min(-d, len(I["w"])), replace=False)
        src = rng.choice(los, len(conv), replace=True)
        x[conv], c[conv] = x[src], c[src]
    return x, c


def pool_route(Y, route, a, rng):
    x, c = Y.x, Y.c
    if route == "P1":
        return p_scale(x, c, "w", 1 + a)
    if route == "P2a":
        return p_stops_to_small(x, c, a, rng)
    if route == "P2b":
        return p_scale(x, c, "t", 1 - a)
    if route == "P2c":
        return p_scale(x, c, "s", 1 - a)
    if route == "P3":
        I = cls_idx(c)
        return p_wr(x, c, len(I["w"]) + a * (len(I["s"]) + len(I["t"])), rng)
    add = rng.choice(len(x), int(round(a * len(x))), replace=True)
    return np.concatenate((x, x[add])), np.concatenate((c, c[add]))


def mixed(v, route, R, T):
    """X1 / X2 / X3 for target R:R R and month T: (vessels, parts dict) or (None, why)."""
    s0 = st(v)
    if route == "X1":
        w = dict(v); w["aw"] = R * s0["L"]; ga, a_t, g_s = w["aw"] / v["aw"], 0.0, 1.0
    else:
        ga = 1.0 if route == "X2" else math.sqrt(R / s0["R"])
        w = dict(v); w["aw"] = v["aw"] * ga
        res = loss_to(w, w["aw"] / R)
        if res is None:
            return None, "not reachable"
        w, a_t, g_s = res
    s1 = st(w)
    WRt = (T / (s1["N"] * s1["L"]) + 1) / (R + 1)
    if WRt >= 1:
        return None, f"WR ≥ 100 % needed"
    w = wr_shift(w, WRt)
    return w, dict(ga=ga, a_t=a_t, g_s=g_s, WR=WRt)


def pool_mixed(Y, v, parts, rng):
    x, c = p_scale(Y.x, Y.c, "w", parts["ga"])
    if parts["a_t"] > 0:
        x, c = p_stops_to_small(x, c, parts["a_t"], rng)
    if parts["g_s"] != 1.0:
        x, c = p_scale(x, c, "s", parts["g_s"])
    return p_wr(x, c, parts["WR"] * len(x), rng)


def mixed_words(v, parts):
    s0 = st(v)
    out = []
    if abs(parts["ga"] - 1) > 1e-9:
        out.append(f"avg win {L.f(100 * (parts['ga'] - 1), 0)} %")
    if parts["a_t"] > 0:
        out.append(f"stops −{L.u(100 * parts['a_t'], 0)} % → small")
    if parts["g_s"] != 1.0:
        out.append(f"small size {L.f(100 * (parts['g_s'] - 1), 0)} %")
    out.append(f"WR {L.f(100 * (parts['WR'] - s0['WR']), 1)} pp")
    return ", ".join(out)


# ---------- main ----------

DEV = []

def row_metrics(s, m):
    return (f"{L.f(s['month'])} | {L.u(s['R'], 2)} | {L.u(100 * s['WR'], 1)} | {L.u(100 * s['be'], 1)} | {L.u(100 * m['neg'], 1)} | {L.u(m['gap'], 0)} | "
            f"{L.u(m['ss'], 1)} | {L.u(m['mm'], 1)} | {L.u(m['sharpe'], 2)} | {L.f(m['comp'])}")


HDR = "month % | R:R | WR % | break-even WR % | P(month < 0) % | days to a new high | stops in a row | minuses in a row | Sharpe | month % compounded"


def interp(grid, vals, target):
    for i, val in enumerate(vals):
        if val <= target:
            if i == 0:
                return grid[0]
            return grid[i - 1] + (grid[i] - grid[i - 1]) * (vals[i - 1] - target) / (vals[i - 1] - val)
    return None


def main():
    out_md, out_js = sys.argv[1], sys.argv[2]
    rng = np.random.default_rng(SEED)
    W = []
    o = W.append
    J = {}
    o("### Inverse calculator (amendment 7, PS-1343 / PS-1344) — position = deposit, L1, first-come, simple month % (compounded beside)\n")
    o(f"Model columns = independent trades on the altered pool, {DRAWS} draws each (conservative: real months were smoother, section 2). «Required» = arithmetic price, not a lever.\n")
    for name, cell in L.LINES:
        rows = L.load(cell)
        for per in PER:
            Y = L.Year(rows, per)
            v = vessels(Y)
            s0 = st(v)
            m0 = sim(Y, lambda r: (Y.x, Y.c), rng)
            key = f"{name} {per}"
            J[key] = dict(v=v, s0=s0, m0=m0, pure={}, mixed={})
            o(f"\n## {key} — today: N {L.u(s0['N'], 1)} a month · wins {L.u(v['nw'], 1)} · +{L.u(v['aw'], 3)} % · small {L.u(v['ns'], 1)} · −{L.u(v['as'], 3)} % · "
              f"stops {L.u(v['nt'], 2)} · −{L.u(v['at'], 2)} % · avg loss {L.u(s0['L'], 3)} %\n")
            o(f"| point | lever (distance from today) | {HDR} |")
            o("|---|---|" + "---|" * 10)
            o(f"| today | — | {row_metrics(s0, m0)} |")
            # pure routes, closed-form targets
            tg = [("R", R, f"R:R {L.u(R, 0)}") for R in RRS] + [("month", T, f"month {L.u(T, 0)} %") for T in MOS] + [("WR", P / 100, f"WR {L.u(P, 0)} %") for P in WRS]
            for rid, words, amax, fn in ROUTES:
                grid = list(np.linspace(0, amax, 8))
                gm = [sim(Y, lambda r, a=a: pool_route(Y, rid, a, r), rng, max(100, DRAWS // 2)) for a in grid]
                a_neg = interp(grid, [g["neg"] for g in gm], 0.04)
                a_gap = interp(grid, [g["gap"] for g in gm], m0["gap"] / 2)
                pts = [(k, t, lab) for k, t, lab in tg] + [("neg", None, "P(month < 0) ≤ 4 %"), ("gap", None, "days to a new high ÷ 2")]
                for k, t, lab in pts:
                    if k in ("R", "month", "WR"):
                        if k not in MOVES[rid]:
                            o(f"| {rid} · {lab} | {words}: not on this route | " + " | ".join(["—"] * 10) + " |")
                            continue
                        a = solve(fn, v, amax, k, t)
                    else:
                        a = a_neg if k == "neg" else a_gap
                    if a is None:
                        o(f"| {rid} · {lab} | {words}: not reachable (even at {dist(rid, v, amax)}) | " + " | ".join(["—"] * 10) + " |")
                        J[key]["pure"][f"{rid}|{lab}"] = None
                        continue
                    s = st(fn(v, a))
                    m = sim(Y, lambda r: pool_route(Y, rid, a, r), rng)
                    DEV.append(abs(m["simple"] - s["month"]))
                    J[key]["pure"][f"{rid}|{lab}"] = dict(a=a, s=s, m=m)
                    o(f"| {rid} · {lab} | {'already met today' if a == 0 else dist(rid, v, a)} | {row_metrics(s, m)} |")
            # mixed routes
            o(f"\n**Mixed routes, {key}** (R:R made by X1 bigger wins / X2 smaller losses / X3 half-half; the month then closed by the win rate)\n")
            o(f"| route · R:R · month | lever (distance from today) | {HDR} |")
            o("|---|---|" + "---|" * 10)
            for R in RRS:
                for T in MOS:
                    for rid in ("X1", "X2", "X3"):
                        w, parts = mixed(v, rid, R, T)
                        lab = f"{rid} · {L.u(R, 0)} · {L.u(T, 0)} %"
                        if w is None:
                            o(f"| {lab} | {parts} | " + " | ".join(["—"] * 10) + " |")
                            J[key]["mixed"][lab] = None
                            continue
                        s = st(w)
                        m = sim(Y, lambda r: pool_mixed(Y, v, parts, r), rng)
                        DEV.append(abs(m["simple"] - s["month"]))
                        J[key]["mixed"][lab] = dict(parts=parts, s=s, m=m)
                        o(f"| {lab} | {mixed_words(v, parts)} | {row_metrics(s, m)} |")
            print(key, "done", flush=True)
    # coordinator's arithmetic (K0N + e 2026)
    k = "K0N + e 2026"
    v = J[k]["v"]
    s0 = J[k]["s0"]
    o("\n### Check of the coordinator's arithmetic (K0N + e 2026)\n")
    given = {(2, 3): 42.5, (2, 5): 48.5, (3, 3): 31.8, (3, 5): 36.4, (5, 3): 21.2, (5, 5): 24.3}
    o("| R:R · month | WR needed (given) | WR needed (computed) | check |")
    o("|---|---|---|---|")
    for (R, T), gv in given.items():
        wr = 100 * (T / (s0["N"] * s0["L"]) + 1) / (R + 1)
        o(f"| {R} · {T} % | {L.u(gv, 1)} | {L.u(wr, 2)} | {'equal' if abs(wr - gv) < 0.06 else 'differs by ' + L.u(wr - gv, 2) + ' pp'} |")
    w, a_t, g = loss_to(v, v["aw"] / 3)
    s3 = st(w)
    o(f"\nR:R 3 by losses alone: avg loss {L.u(s3['L'], 4)} % (given 0,141), stops {L.u(w['nt'], 2)} a month = {L.u(100 * w['nt'] / s3['nl'], 2)} % of losing trades "
      f"(today {L.u(100 * v['nt'] / s0['nl'], 1)} %; given ≈ 1 % / 13 %), month {L.f(s3['month'])} % (given +5,95). "
      f"R:R 5 by losses alone needs avg loss {L.u(v['aw'] / 5, 4)} % vs avg small loss {L.u(v['as'], 4)} % (given 0,084 < 0,122): "
      f"{'below the small loss — needs the small-loss vessel' if v['aw'] / 5 < v['as'] else 'above'}.")
    W.insert(2, f"Pool check: the model pools' mean simple month % vs the closed form — max |difference| {L.u(max(DEV), 2)} pp over {len(DEV)} points (pool sampling noise).\n")
    json.dump(J, open(out_js, "w", encoding="utf-8"), indent=1, default=float)
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
