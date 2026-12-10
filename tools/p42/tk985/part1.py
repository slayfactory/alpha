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
    neg, gap = [], []
    for _ in range(n_draws):
        idx = times_for(Y, len(x), rng)
        p = rng.permutation(len(x))
        Z = _sub(Y, idx)
        m = L.metrics(Z, x[p], c[p])
        neg.append(m["neg"] / m["nmo"])
        gap.append(m["gap"])
    return float(np.mean(neg)), float(np.mean(gap))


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
    if vessel == "win rate":
        losses = np.concatenate((idx["sm"], idx["st"]))
        conv = rng.choice(losses, int(round(a * len(losses))), replace=False)
        x[conv] = x[rng.choice(idx["w"], len(conv), replace=True)]
        c[conv] = 0
        return x, c
    raise ValueError(vessel)


GRID = {"wins n": [0, .25, .5, .75, 1.0], "stops n": [0, .25, .5, .75, 1.0], "small n": [0, .25, .5, .75, 1.0], "avg win": [0, .25, .5, .75, 1.0],
        "avg stop": [0, .25, .5, .75, 1.0], "avg small": [0, .25, .5, .75, 1.0], "N same mix": [0, 1, 2, 3], "size": [0, 1, 2, 3],
        "win rate": [0, .05, .1, .2, .3, .5]}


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
    }
    rng = np.random.default_rng(9851)
    neg0, gap0 = sim_pool(Y, Y.x, Y.c, rng)
    for v, g in GRID.items():
        negs, gaps = [], []
        for a in g:
            x, c = alter(Y, v, a, rng)
            n_, g_ = sim_pool(Y, x, c, rng)
            negs.append(n_)
            gaps.append(g_)
        lv_neg = interp(g, negs, 0.04)
        lv_gap = interp(g, gaps, gap0 / 2)
        ex[v].update(grid=g, negs=negs, gaps=gaps, ii=lv_neg, iii=lv_gap)
    return ex, neg0, gap0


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
            EX, neg0, gap0 = exchange(Y, P)
            R[f"{name} {y}"] = dict(prim=P, band=B, diag=D, ex=EX, neg0=neg0, gap0=gap0)
            print(name, y, "done", flush=True)
    json.dump(R, open(out_js, "w", encoding="utf-8"), indent=1, default=float)
    render(R, out_md)


def render(R, out_md):
    W = []
    o = W.append
    o("### 1a. Primitives and identities (one position = deposit, first-come, L1; % of deposit; simple month %)\n")
    o("| line · year | N / month | wins share · avg % | small share · avg % | stops share · avg % | per-trade mean μ % · sd σ % | month % = N·μ | R:R | WR · break-even WR · edge pp | expectancy R | Sharpe model / measured | identity max err |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for k, r in R.items():
        P = r["prim"]
        o(f"| {k} | {L.u(P['N'])} | {L.u(100 * P['p_w'])} · +{L.u(P['m_w'], 2)} | {L.u(100 * P['p_sm'])} · −{L.u(P['m_sm'], 2)} | {L.u(100 * P['p_st'])} · −{L.u(P['m_st'], 2)} | "
          f"{L.f(P['mu'], 3)} · {L.u(P['sigma'], 2)} | {L.f(P['simple_mo'])} | {L.u(P['rr'], 2)} | {L.u(100 * P['wr'])} · {L.u(100 * P['wr_be'])} · {L.f(100 * P['edge'], 1)} | "
          f"{L.f(P['exp_R'], 3)} | {L.u(P['sharpe_model'], 2)} / {L.u(P['sharpe_obs'], 2)} | {max(P['id_mu'], P['id_sigma'], P['id_month']):.0e} |")
    o("\n### 1a′. Closed-form predictions vs observed\n")
    o("| line · year | months < 0 model / obs | months ≥ 3 % model / obs | sd month % model / obs | max stops in a row model / obs | max minuses in a row model / obs |")
    o("|---|---|---|---|---|---|")
    for k, r in R.items():
        P, B = r["prim"], r["band"]
        o(f"| {k} | {L.u(P['p_neg_model'] * P['nmo'])} / {P['neg_obs']} | {L.u(P['p_ge3_model'] * P['nmo'])} / {P['ge3_obs']} | {L.u(P['sd_mo_model'], 2)} / {L.u(B['sd_mo']['obs'], 2)} | "
          f"{L.u(P['ss_model'])} / {int(B['ss']['obs'])} | {L.u(P['mm_model'])} / {int(B['mm']['obs'])} |")
    o(f"\n### 1b. Observed vs the independent-trades model M1 ({DRAWS} permutations; [5 %; 95 %])\n")
    o("| line · year | " + " | ".join(n for _, n in METR) + " |")
    o("|---|" + "---|" * len(METR))
    for k, r in R.items():
        B = r["band"]
        cells = []
        for m, _ in METR:
            b = B[m]
            d = 0 if m in ("neg", "ge3", "ss", "mm", "gap") else 1
            mark = "" if b["side"] == "in" else (" **↑**" if b["side"] == "above" else " **↓**")
            cells.append(f"{L.u(b['obs'], d)} [{L.u(b['lo'], d)}; {L.u(b['hi'], d)}]{mark}")
        o(f"| {k} | " + " | ".join(cells) + " |")
    o("\nDiagnostics: stops per day var ÷ mean (1 = no clustering), lag-1 autocorrelation of trade returns, between-month variance ÷ independent (1 = no regime).\n")
    o("| line · year | stops / day var ÷ mean | lag-1 autocorr | month regime F |")
    o("|---|---|---|---|")
    for k, r in R.items():
        D = r["diag"]
        o(f"| {k} | {L.u(D['stop_vm'], 2)} | {L.f(D['ac1'], 3)} | {L.u(D['regimeF'], 2)} |")
    o("\n### 1c. Exchange rates — what one vessel alone must change\n")
    for k, r in R.items():
        o(f"\n**{k}** (model base: P(month < 0) {L.u(100 * r['neg0'])} %, mean max days to a new high {L.u(r['gap0'], 0)})\n")
        o("| vessel | now | +1 pp / month (exact) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 |")
        o("|---|---|---|---|---|")
        for v, e in r["ex"].items():
            unit = e["unit"]
            now = e["base"]

            def lvl(a):
                if a is None:
                    return "not reachable in grid"
                if v in ("wins n", "stops n", "small n"):
                    return f"{L.u(a * 100, 0)} % of that class ({L.u(a * now, 1)} a month)"
                if v == "win rate":
                    return f"{L.u(a * 100, 0)} % of losses → wins"
                return f"{L.f(a * 100, 0)} %"
            o(f"| {v} | {L.u(now, 2)} | {L.u(e['i'], 2)} {unit} | {lvl(e['ii'])} | {lvl(e['iii'])} |")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
