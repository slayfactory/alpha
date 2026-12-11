"""TK-985 Part 1 (PS-1332 §1): identities, model vs the real sequence (M1), exchange-rate table.

  PYTHONUTF8=1 python tools/p42/tk985/part1.py data/tk985/part1.md data/tk985/part1.json [draws]
"""
import json
import math
import sys

import numpy as np

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

DRAWS = int(sys.argv[3]) if len(sys.argv) > 3 else 2000
SIMD = 1000
METR = [("neg", "months < 0"), ("ge3", "months ≥ 3 %"), ("ss", "max stops in a row"), ("mm", "max minuses in a row"), ("gap", "max days to a new high"),
        ("dd", "max DD %"), ("sd_mo", "sd of month %")]


def prim(Y):
    x = Y.x * 100
    nm = len(Y.mos)
    n = len(x)
    out = dict(N=n / nm, n=n, nm=nm)
    for k, c in (("w", 0), ("sm", 1), ("st", 2)):
        v = x[Y.c == c]
        out["p_" + k] = len(v) / n
        out["m_" + k] = abs(v.mean()) if len(v) else 0.0
        out["s_" + k] = v.std(ddof=0) if len(v) else 0.0
    out["mu"] = x.mean()
    out["sigma"] = x.std(ddof=0)
    out["f"] = Y.f.mean() * 100
    # identity check: mu from class moments, sigma from class moments
    mu_c = out["p_w"] * out["m_w"] - out["p_sm"] * out["m_sm"] - out["p_st"] * out["m_st"]
    ex2 = sum(out["p_" + k] * (out["m_" + k] ** 2 + out["s_" + k] ** 2) for k in ("w", "sm", "st"))
    out["id_mu"] = abs(mu_c - out["mu"])
    out["id_sigma"] = abs(math.sqrt(ex2 - mu_c ** 2) - out["sigma"])
    out["simple_mo"] = x.sum() / nm
    out["id_month"] = abs(out["simple_mo"] - out["N"] * out["mu"])
    pl = out["p_sm"] + out["p_st"]
    out["Ll"] = (out["p_sm"] * out["m_sm"] + out["p_st"] * out["m_st"]) / pl
    out["rr"] = out["m_w"] / out["Ll"]
    out["wr"] = out["p_w"]
    out["wr_be"] = out["Ll"] / (out["m_w"] + out["Ll"])
    out["edge"] = out["wr"] - out["wr_be"]
    out["exp_R"] = out["mu"] / out["m_st"]
    out["sharpe_model"] = out["mu"] / out["sigma"] * math.sqrt(n * 365 / ((Y.hi - Y.lo) / L.DAY))
    sd_m = math.sqrt(out["N"] * (out["sigma"] ** 2 + out["mu"] ** 2))
    out["sd_mo_model"] = sd_m
    out["p_neg_model"] = 0.5 * math.erfc(out["N"] * out["mu"] / sd_m / math.sqrt(2))
    out["p_ge3_model"] = 0.5 * math.erfc((3 - out["N"] * out["mu"]) / sd_m / math.sqrt(2))
    for k, p in (("ss_model", out["p_st"]), ("mm_model", 1 - out["p_w"])):
        out[k] = math.log(n * (1 - p)) / math.log(1 / p)
    out["uw_scale"] = out["sigma"] ** 2 / (out["N"] * out["mu"] ** 2)
    full = Y.f >= 0.75
    out["full_share"] = full.mean()
    out["half_mu"] = x[~full].mean() if (~full).any() else 0.0
    out["full_mu"] = x[full].mean()
    out["wr_full"] = (Y.c[full] == 0).mean()
    out["wr_half"] = (Y.c[~full] == 0).mean() if (~full).any() else 0.0
    out["st_full"] = (Y.c[full] == 2).mean()
    out["st_half"] = (Y.c[~full] == 2).mean() if (~full).any() else 0.0
    # per-deposit-unit return (x ÷ f): is full size on the better trades?
    out["full_mu_unit"] = (x[full] / Y.f[full]).mean()
    out["half_mu_unit"] = (x[~full] / Y.f[~full]).mean() if (~full).any() else 0.0
    return out


def diag(Y):
    st_day = np.zeros(Y.nd)
    np.add.at(st_day, Y.days[Y.c == 2], 1)
    x = Y.x
    ac = float(np.corrcoef(x[:-1], x[1:])[0, 1])
    s2 = x.var(ddof=1)
    num = sum(((Y.m == i).sum()) * (x[Y.m == i].mean() - x.mean()) ** 2 for i in range(len(Y.mos)) if (Y.m == i).any())
    F = num / (len(Y.mos) - 1) / s2
    return dict(stop_vm=st_day.var(ddof=1) / st_day.mean(), ac1=ac, regimeF=F)


def band(Y):
    obs = L.metrics(Y)
    vals = {k: [] for k, _ in METR}
    for m in L.perm_draws(Y, DRAWS):
        for k, _ in METR:
            vals[k].append(m[k])
    res = {}
    for k, _ in METR:
        a = np.array(vals[k])
        lo, hi = np.percentile(a, [5, 95])
        side = "above" if obs[k] > hi else "below" if obs[k] < lo else "in"
        res[k] = dict(obs=float(obs[k]), lo=float(lo), hi=float(hi), mean=float(a.mean()), side=side, p_ge=float((a >= obs[k]).mean()))
    return res


# ---------- 1c: exchange rates ----------

def times_for(Y, n, rng):
    """n exit times for an altered pool: a sample of the observed exit slots (w/o replacement if n ≤ len, else with)."""
    idx = np.sort(rng.choice(len(Y.t), n, replace=n > len(Y.t)))
    return idx


def sim_pool(Y, x, c, rng, n_draws=SIMD):
    """M1 on an altered pool: pool returns permuted over a resampled set of the observed exit slots; P(month < 0) and mean max days to a new high."""
    neg, gap, mm, wm, dd = [], [], [], [], []
    for _ in range(n_draws):
        idx = times_for(Y, len(x), rng)
        p = rng.permutation(len(x))
        Z = _sub(Y, idx)
        m = L.metrics(Z, x[p], c[p])
        neg.append(m["neg"] / m["nmo"])
        gap.append(m["gap"])
        mm.append(m["mean_mo"])
        wm.append(m["worst_mo"])
        dd.append(m["dd"])
    return float(np.mean(neg)), float(np.mean(gap)), dict(mean_mo=float(np.mean(mm)), worst_mo=float(np.mean(wm)), dd=float(np.mean(dd)))


class _sub:
    def __init__(self, Y, idx):
        self.lo, self.hi, self.nd, self.mos = Y.lo, Y.hi, Y.nd, Y.mos
        self.t, self.m, self.days = Y.t[idx], Y.m[idx], Y.days[idx]


def alter(Y, vessel, a, rng):
    """the altered pool for vessel at level a (fraction change, helping direction); returns x, c."""
    x, c = Y.x.copy(), Y.c.copy()
    idx = {k: np.where(c == v)[0] for k, v in (("w", 0), ("sm", 1), ("st", 2))}
    if vessel == "wins n":
        add = rng.choice(idx["w"], int(round(a * len(idx["w"]))), replace=True)
        return np.concatenate((x, x[add])), np.concatenate((c, c[add]))
    if vessel in ("stops n", "small n"):
        k = "st" if vessel == "stops n" else "sm"
        drop = rng.choice(idx[k], int(round(a * len(idx[k]))), replace=False)
        keep = np.setdiff1d(np.arange(len(x)), drop)
        return x[keep], c[keep]
    if vessel in ("avg win", "avg stop", "avg small"):
        k = {"avg win": "w", "avg stop": "st", "avg small": "sm"}[vessel]
        x[idx[k]] *= (1 + a) if k == "w" else (1 - a)
        return x, c
    if vessel == "N same mix":
        add = rng.choice(len(x), int(round(a * len(x))), replace=True)
        return np.concatenate((x, x[add])), np.concatenate((c, c[add]))
    if vessel == "size":
        return x * (1 + a), c
    if vessel == "lot-2 fill share":
        half = np.where(Y.f < 0.75)[0]
        conv = rng.choice(half, int(round(a * len(half))), replace=False)
        x[conv] *= 2
        return x, c
    if vessel == "win rate":
        losses = np.concatenate((idx["sm"], idx["st"]))
        conv = rng.choice(losses, int(round(a * len(losses))), replace=False)
        x[conv] = x[rng.choice(idx["w"], len(conv), replace=True)]
        c[conv] = 0
        return x, c
    raise ValueError(vessel)


GRID = {"wins n": [0, .25, .5, .75, 1.0], "stops n": [0, .25, .5, .75, 1.0], "small n": [0, .25, .5, .75, 1.0], "avg win": [0, .25, .5, .75, 1.0],
        "avg stop": [0, .25, .5, .75, 1.0], "avg small": [0, .25, .5, .75, 1.0], "N same mix": [0, 1, 2, 3], "size": [0, 1, 2, 3],
        "win rate": [0, .05, .1, .2, .3, .5], "lot-2 fill share": [0, .25, .5, .75, 1.0]}


def interp(grid, vals, target):
    """first grid level where vals ≤ target (linear between the two points around it); None if not reached in the grid."""
    for i, v in enumerate(vals):
        if v <= target:
            if i == 0:
                return grid[0]
            return grid[i - 1] + (grid[i] - grid[i - 1]) * (vals[i - 1] - target) / (vals[i - 1] - v)
    return None


def exchange(Y, P):
    """(i) exact +1 pp; (ii) P(month<0) ≤ 4 %; (iii) model max days to a new high ÷ 2."""
    N, mu = P["N"], P["mu"]
    ex = {
        "wins n": dict(i=1 / P["m_w"], unit="wins a month more", base=N * P["p_w"]),
        "stops n": dict(i=1 / P["m_st"], unit="stops a month fewer", base=N * P["p_st"]),
        "small n": dict(i=1 / P["m_sm"], unit="small losses a month fewer", base=N * P["p_sm"]),
        "avg win": dict(i=100 / (N * P["p_w"]) / P["m_w"], unit="% bigger average win", base=P["m_w"]),
        "avg stop": dict(i=100 / (N * P["p_st"]) / P["m_st"], unit="% smaller average stop", base=P["m_st"]),
        "avg small": dict(i=100 / (N * P["p_sm"]) / P["m_sm"], unit="% smaller average small loss", base=P["m_sm"]),
        "N same mix": dict(i=100 / (N * mu), unit="% more trades", base=N),
        "size": dict(i=100 / (N * mu), unit="% bigger position", base=P["f"]),
        "win rate": dict(i=100 / (N * (P["m_w"] + P["Ll"])), unit="pp win rate (losses → wins)", base=100 * P["p_w"]),
        "lot-2 fill share": dict(i=(1 / P["half_mu"]) if P["half_mu"] > 0 else None, unit="half-size trades a month → full size", base=100 * P["full_share"]),
    }
    nhalf = N * (1 - P["full_share"])
    a_i = {"wins n": lambda i: i / (N * P["p_w"]), "stops n": lambda i: i / (N * P["p_st"]), "small n": lambda i: i / (N * P["p_sm"]),
           "avg win": lambda i: i / 100, "avg stop": lambda i: i / 100, "avg small": lambda i: i / 100, "N same mix": lambda i: i / 100, "size": lambda i: i / 100,
           "win rate": lambda i: i / 100 / (1 - P["p_w"]), "lot-2 fill share": lambda i: i / nhalf}
    rng = np.random.default_rng(9851)
    neg0, gap0, base_m = sim_pool(Y, Y.x, Y.c, rng)
    for v, g in GRID.items():
        negs, gaps, ms_ = [], [], []
        for a in g:
            x, c = alter(Y, v, a, rng)
            n_, g_, m_ = sim_pool(Y, x, c, rng)
            negs.append(n_)
            gaps.append(g_)
            ms_.append(m_)
        lv_neg = interp(g, negs, 0.04)
        lv_gap = interp(g, gaps, gap0 / 2)
        ai = a_i[v](ex[v]["i"]) if ex[v]["i"] is not None else None
        at_i = None
        if ai is not None and ai <= (1.0 if v in ("stops n", "small n", "lot-2 fill share", "win rate") else 10):
            x, c = alter(Y, v, ai, rng)
            at_i = sim_pool(Y, x, c, rng)[2]
        ex[v].update(grid=g, negs=negs, gaps=gaps, ms=ms_, ii=lv_neg, iii=lv_gap, a_i=ai, at_i=at_i)
    return ex, neg0, gap0, base_m


def main():
    out_md, out_js = sys.argv[1], sys.argv[2]
    R = {}
    for name, cell in L.LINES:
        rows = L.load(cell)
        for y in L.YEARS:
            Y = L.Year(rows, y)
            P = prim(Y)
            obs = L.metrics(Y)
            P["sharpe_obs"] = obs["sharpe"]
            P["neg_obs"], P["ge3_obs"], P["nmo"] = obs["neg"], obs["ge3"], obs["nmo"]
            B = band(Y)
            D = diag(Y)
            P["comp_mo"] = obs["mean_mo"]
            EX, neg0, gap0, base_m = exchange(Y, P)
            R[f"{name} {y}"] = dict(prim=P, band=B, diag=D, ex=EX, neg0=neg0, gap0=gap0, base_m=base_m)
            print(name, y, "done", flush=True)
    json.dump(R, open(out_js, "w", encoding="utf-8"), indent=1, default=float)
    render(R, out_md)


from render1 import render  # noqa: E402


if __name__ == "__main__":
    main()
