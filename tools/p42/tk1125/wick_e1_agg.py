#!/usr/bin/env python3
"""TK-1125 E1: tables of the composed base, the exit grid, the re-entry readings, the entry-gate flags and the latency runs (srv; reads `run.npz` of `wick_e1.py`, `feats.npz` of `wick_e1_feats.py`).
Every per-coin row of every table is `wick_e1_metrics.coin_metrics` (percent of the coin's capital, Sharpe, drawdown, best / worst, losses in a row, win rate, MFE / MAE; $ last). Month = entries 14.10-13.11.2026 UTC, times GMT+4, per coin, never pooled; counts of coins are counts.
Usage: python wick_e1_agg.py <run dir lat 4> <out dir> [<run dir lat 3> <run dir lat 2>]"""
import csv
import gzip
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_e1_metrics as mt
from wick_e1_metrics import MS0, MS1, DAY, GMT4, COLS

EQ_USD = 0.5                                                        # |difference in net $| below this = equal (the K1 / K8 convention)
MAT_PCT = 1.0                                                       # «material»: the net % of the coin moves by at least this many percentage points (my cut, NOT a noise band: the grid-phase run was not made)
K1_RUN = "/data/tk1125/wick-k1/run.npz"
GMT4_MS = 4 * 3_600_000
EPISODES = (("UAI 08.11 05:20", "UAIUSDT", MS0 + 25 * DAY + 3_600_000 * 1 + 600_000, MS0 + 25 * DAY + 3_600_000 * 1 + 1_800_000, "start"),
            ("SIREN 16.10", "SIRENUSDT", MS0 + DAY - 4 * 3_600_000 + DAY, MS0 + 2 * DAY - 4 * 3_600_000 + DAY, "worst"),
            ("Q 27.10", "QUSDT", MS0 + 13 * DAY - 4 * 3_600_000, MS0 + 14 * DAY - 4 * 3_600_000, "worst"))


def hhmm(ms):
    s = int((ms + GMT4_MS) // 1000)
    import datetime as dt
    return dt.datetime.fromtimestamp(s, dt.timezone.utc).strftime("%d.%m %H:%M:%S")


def fmt(v, nd=2):
    if v is None or (isinstance(v, float) and v != v):
        return ""
    if isinstance(v, (int, np.integer)):
        return str(v)
    return f"{v:.{nd}f}"


def write_csv(path, header, rows):
    op = gzip.open if path.endswith(".gz") else open
    with op(path, "wt", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(header)
        w.writerows(rows)


def write_md(path, title, header, rows, note=""):
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# {title}\n\n{note}\n\n" if note else f"# {title}\n\n")
        f.write("| " + " | ".join(header) + " |\n|" + "---|" * len(header) + "\n")
        for r in rows:
            f.write("| " + " | ".join(str(x) for x in r) + " |\n")


class Run:
    def __init__(self, d):
        z = np.load(f"{d}/run.npz", allow_pickle=True)
        self.d = d
        self.C, self.X, self.CH, self.REC, self.W = z["C"], z["X"], z["CH"], z["REC"], z["W"]
        self.syms = [str(s) for s in z["syms"]]
        self.cc = list(z["ccols"])
        self.ix = {c: i for i, c in enumerate(self.cc)}
        self.rule_names = [str(s) for s in z["rule_names"]]
        self.rule_fams = [str(s) for s in z["rule_fams"]]
        self.lat = float(z["lat"][0])
        C, ix = self.C, self.ix
        self.month = (C[:, ix["t_in"]] >= MS0) & (C[:, ix["t_in"]] < MS1)
        self.coin = C[:, ix["coin"]].astype(int)
        self.coins = sorted(set(self.coin[self.month]), key=lambda c: self.syms[c])
        self.by_coin = {c: np.nonzero(self.month & (self.coin == c))[0] for c in self.coins}
        z.close()

    def col(self, name):
        return self.C[:, self.ix[name]]

    def rule_rows(self, r, idx):
        X = self.X
        return X[idx, r, 1], X[idx, r, 4], X[idx, r, 5], X[idx, r, 6]


def metrics_rule(R, r, keep=None):
    """{coin: metrics} of rule r over the month fills (keep: optional bool mask over candidates)."""
    out = {}
    for c in R.coins:
        idx = R.by_coin[c]
        if keep is not None:
            idx = idx[keep[idx]]
        t_out, net, mfe, mae = R.rule_rows(r, idx)
        out[c] = mt.coin_metrics(R.col("t_in")[idx], t_out, net, mfe, mae)
    return out


def row_of(name, m):
    return [name] + [fmt(m[k], 2 if k not in ("trades", "max_losses_row", "capital") else 0) for k in COLS]


def compare_counts(base, var, eq=EQ_USD):
    """coins where var is above / equal / below base in net $, dd lower / higher, worst better / worse, net % up / down by MAT_PCT."""
    a = e = b = ddl = ddh = wb = ww = mu = md = 0
    for c, mb in base.items():
        mv = var.get(c)
        if mv is None or mb["trades"] == 0:
            continue
        d = (mv["net_usd"] if mv["trades"] else 0.0) - mb["net_usd"]
        a, e, b = a + (d > eq), e + (abs(d) <= eq), b + (d < -eq)
        if mv["trades"]:
            ddl += mv["max_dd_pct"] < mb["max_dd_pct"] - 0.05
            ddh += mv["max_dd_pct"] > mb["max_dd_pct"] + 0.05
            wb += mv["worst_pct"] > mb["worst_pct"] + 0.05
            ww += mv["worst_pct"] < mb["worst_pct"] - 0.05
            dp = mv["net_pct"] - mb["net_pct"]
            mu += dp >= MAT_PCT
            md += dp <= -MAT_PCT
        else:
            mu += (0.0 - mb["net_pct"]) >= MAT_PCT
            md += (0.0 - mb["net_pct"]) <= -MAT_PCT
    return a, e, b, ddl, ddh, wb, ww, mu, md


# ------------------------------------------------------------------------------------------------ reconcile
def reconcile(R, out):
    REC, C, ix = R.REC, R.C, R.ix
    m = (REC[:, 5] >= MS0) & (REC[:, 5] < MS1)
    n_rec = int(m.sum())
    k1 = np.load(K1_RUN, allow_pickle=True)
    F, fc = k1["F"], list(k1["fcols"])
    fi = {c: i for i, c in enumerate(fc)}
    mk = (F[:, fi["t_in"]] >= MS0) & (F[:, fi["t_in"]] < MS1)
    K1 = {(int(r[fi["coin"]]), int(r[fi["sd"]]), int(r[fi["rung"]]), int(r[fi["t_in"]])): r for r in F[mk]}
    RE = {(int(r[0]), int(r[3]), int(r[4]), int(r[5])): r for r in REC[m]}
    eq = sum(1 for k, r in RE.items() if k in K1 and abs(K1[k][fi["net"]] - r[10]) < 1e-9 and K1[k][fi["t_out"]] == r[7])
    only_run = sum(1 for k in RE if k not in K1)
    only_k1 = sum(1 for k in K1 if k not in RE)
    # classes of the month h6c-all fills against the composed base
    base_keys = {(int(r[ix["coin"]]), int(r[ix["D"]]), int(r[ix["sd"]]), int(r[ix["rung"]]), int(r[ix["t_in"]])) for r in C}
    allrec = REC[np.lexsort((REC[:, 5], REC[:, 4], REC[:, 3], REC[:, 1], REC[:, 0]))]
    seen, cls = {}, []
    for r in allrec:
        key = (int(r[0]), int(r[1]), int(r[3]), int(r[4]))
        nth = seen.get(key, 0)
        seen[key] = nth + 1
        k5 = key + (int(r[5]),)
        if not (MS0 <= r[5] < MS1):
            continue
        if k5 in base_keys:
            c = "in base"
        elif nth >= 1:
            c = "re-entry of a freed rung"
        else:
            c = "first fill refused by a guard (target / one price)"
        cls.append((int(r[0]), c, float(r[10]), int(r[5]), int(r[1]), int(r[3]), int(r[4]), float(r[6]), float(r[7]), float(r[9])))
    rec_keys = {(int(r[0]), int(r[1]), int(r[3]), int(r[4]), int(r[5])) for r in REC}
    base_only = [(int(R.coin[i]), "in the base only (re-armed after a refusal)", float(C[i, ix["net0"]]), int(C[i, ix["t_in"]]), int(C[i, ix["D"]]), int(C[i, ix["sd"]]), int(C[i, ix["rung"]]), float(C[i, ix["p_in"]]), float(C[i, ix["t_out0"]]), 0.0)
                 for i in np.nonzero(R.month)[0] if (int(R.coin[i]), int(C[i, ix["D"]]), int(C[i, ix["sd"]]), int(C[i, ix["rung"]]), int(C[i, ix["t_in"]])) not in rec_keys]
    diff = [x for x in cls if x[1] != "in base"] + base_only
    write_csv(f"{out}/reconcile-differing-fills.csv", ["coin", "class", "net_bps", "t_in_ms", "window_D", "side", "rung", "p_in", "t_out_ms", "how"],
              [[R.syms[x[0]], x[1], fmt(x[2], 2), x[3], x[4], x[5], x[6], x[7], fmt(x[8], 0), x[9]] for x in sorted(diff, key=lambda x: (R.syms[x[0]], x[3]))])
    per = {}
    for x in cls + base_only:
        d = per.setdefault(x[0], {"in base": [0, 0.0], "re-entry of a freed rung": [0, 0.0], "first fill refused by a guard (target / one price)": [0, 0.0], "in the base only (re-armed after a refusal)": [0, 0.0]})
        d[x[1]][0] += 1
        d[x[1]][1] += 500.0 * x[2] / 1e4
    rows = []
    for c in sorted(per, key=lambda c: R.syms[c]):
        d = per[c]
        n_h6 = d["in base"][0] + d["re-entry of a freed rung"][0] + d["first fill refused by a guard (target / one price)"][0]
        rows.append([R.syms[c], n_h6, d["in base"][0], d["re-entry of a freed rung"][0], fmt(d["re-entry of a freed rung"][1], 0), d["first fill refused by a guard (target / one price)"][0], fmt(d["first fill refused by a guard (target / one price)"][1], 0),
                     d["in the base only (re-armed after a refusal)"][0], fmt(d["in the base only (re-armed after a refusal)"][1], 0)])
    write_csv(f"{out}/reconcile-by-coin.csv", ["coin", "h6c_all_fills", "in_base", "reentry_fills", "reentry_usd", "guard_refused_first_fills", "guard_refused_usd", "base_only_fills", "base_only_usd"], rows)
    tot = [sum(int(r[i]) for r in rows) for i in (1, 2, 3, 5, 7)]
    txt = (f"month h6c-all fills of this run {n_rec} (K1 file {len(K1)}): equal key + exit + net {eq}, only here {only_run}, only in K1 {only_k1}; coins {len({int(r[0]) for r in REC[m]})}\n"
           f"against the composed base: h6c-all {tot[0]} = in base {tot[1]} + re-entries {tot[2]} + first fills refused by a guard {tot[3]}; the base has {tot[4]} fills that h6c-all does not (re-armed after a refusal)")
    open(f"{out}/reconcile.txt", "w", encoding="utf-8").write(txt + "\n")
    print(txt, flush=True)
    return n_rec


# ------------------------------------------------------------------------------------------------ episodes
def episodes(R):
    """Base month fills chained per coin and side within 60 s -> {candidate index: episode id}."""
    ix, C = R.ix, R.C
    ep = {}
    nid = 0
    for c in R.coins:
        idx = R.by_coin[c]
        for sd in (1.0, -1.0):
            ii = idx[C[idx, ix["sd"]] == sd]
            ii = ii[np.argsort(C[ii, ix["t_in"]], kind="stable")]
            last = None
            for i in ii:
                t = C[i, ix["t_in"]]
                if last is None or t - last > 60_000:
                    nid += 1
                ep[int(i)] = nid
                last = t
    return ep


def named_episode_ids(R, ep):
    out = {}
    C, ix = R.C, R.ix
    sym2c = {s: i for i, s in enumerate(R.syms)}
    net0 = R.X[:, 0, 4]
    for name, sym, a, b, how in EPISODES:
        c = sym2c.get(sym)
        if c is None or c not in R.by_coin:
            continue
        idx = R.by_coin[c]
        idx = idx[(C[idx, ix["t_in"]] >= a) & (C[idx, ix["t_in"]] < b)]
        if not len(idx):
            continue
        groups = {}
        for i in idx:
            groups.setdefault(ep[int(i)], []).append(int(i))
        if how == "start":
            gid = min(groups, key=lambda g: C[groups[g][0], ix["t_in"]])
        else:
            gid = min(groups, key=lambda g: net0[groups[g]].sum())
        all_ = [i for i in R.by_coin[c] if ep[int(i)] == gid]
        out[name] = (sym, all_)
    return out


# ------------------------------------------------------------------------------------------------ exit grid
def exit_grid(R, out):
    names = R.rule_names
    nR = len(names)
    base = metrics_rule(R, 0)
    ep = episodes(R)
    named = named_episode_ids(R, ep)
    rows_pc, counts = [], []
    allm = {0: base}
    for r in range(nR):
        m = base if r == 0 else metrics_rule(R, r)
        allm[r] = m
        for c in R.coins:
            rows_pc.append([names[r], R.rule_fams[r], R.syms[c]] + row_of("", m[c])[1:])
        a, e, b, ddl, ddh, wb, ww, mu, md = compare_counts(base, m)
        epn = []
        for nm, (sym, ids) in named.items():
            epn.append(500.0 * R.X[ids, r, 4].sum() / 1e4)
        counts.append([r, names[r], R.rule_fams[r] or "base", len(R.coins), a, e, b, a - b, ddl, ddh, wb, ww, mu, md] + [fmt(v, 0) for v in epn])
    write_csv(f"{out}/exit-grid-per-coin.csv.gz", ["rule", "family", "coin"] + list(COLS), rows_pc)
    ep_names = list(named.keys())
    hdr = ["#", "rule", "family", "coins", "net $ above base", "equal", "below", "above - below", "dd lower", "dd higher", "worst better", "worst worse", f"net % up >= {MAT_PCT:g} pp", "net % down"] + [f"{n} net $" for n in ep_names]
    write_csv(f"{out}/exit-grid-counts.csv", hdr, counts)
    srt = sorted(counts, key=lambda x: (-x[7], x[6], x[0]))
    note = ("Counts over the coins with a base fill in the month (rows of coins, not sums of $); equal = |Δ net $| ≤ 0.5. Capital moves with the rule (concurrent positions), so net % and net $ are both counted. NO noise band: the phase run of the critic's plan (run 2) was not made, "
            "so «above» is not «outside the band»; the second-last count (net % by ≥ 1 pp) is my cut, not a band. 213 cells on ~50 fills a coin: the best of them is partly luck; a per-coin choice would need a walk-forward (not run). "
            "Episodes: the base's own episode (fills chained within 60 s): " + "; ".join(f"{n} = {nm[0]} {len(nm[1])} fills from {hhmm(R.col('t_in')[nm[1][0]])}" for n, nm in named.items()))
    write_md(f"{out}/exit-grid-counts.md", "Exit grid — rules against the centre exit, coins above / equal / below, sorted by above − below", hdr[:], [[str(v) for v in x] for x in srt], note)
    return allm, srt, named


# ------------------------------------------------------------------------------------------------ re-entry readings
def reentry(R, out, allm):
    ch = R.CH
    cols = ["rule", "reading", "cand", "nth", "ie", "t_in", "p_in", "kx", "t_out", "p_out", "how", "net", "mfe", "mae"]
    ci = {c: i for i, c in enumerate(cols)}
    rows_pc, counts = [], []
    month = (ch[:, ci["t_in"]] >= MS0) & (ch[:, ci["t_in"]] < MS1)
    cand = ch[:, ci["cand"]].astype(int)
    ccoin = R.coin[cand]
    for r in sorted(set(ch[:, ci["rule"]].astype(int))):
        for rd, nm in ((1, "a: after a centre exit"), (2, "b: after a take / stop / trail exit")):
            sel = month & (ch[:, ci["rule"]] == r) & (ch[:, ci["reading"]] == rd)
            m = {}
            for c in R.coins:
                s = sel & (ccoin == c)
                m[c] = mt.coin_metrics(ch[s, ci["t_in"]], ch[s, ci["t_out"]], ch[s, ci["net"]], ch[s, ci["mfe"]], ch[s, ci["mae"]])
                rows_pc.append([R.rule_names[r], nm, R.syms[c]] + row_of("", m[c])[1:])
            a, e, b, ddl, ddh, wb, ww, mu, md = compare_counts(allm[r], m)
            nre = int((sel & (ch[:, ci["nth"]] >= 1)).sum())
            coins_re = len({int(ccoin[i]) for i in np.nonzero(sel & (ch[:, ci["nth"]] >= 1))[0]})
            counts.append([R.rule_names[r], nm, nre, coins_re, a, e, b, ddl, ddh, wb, ww])
    write_csv(f"{out}/reentry-per-coin.csv.gz", ["rule", "reading", "coin"] + list(COLS), rows_pc)
    hdr = ["rule", "re-entry reading", "re-entry fills", "coins with one", "net $ above no-re-entry", "equal", "below", "dd lower", "dd higher", "worst better", "worst worse"]
    write_csv(f"{out}/reentry-counts.csv", hdr, counts)
    write_md(f"{out}/reentry-counts.md", "Re-entry, both readings side by side (the owner: «повторный вход - не знаю»), against the same rule with no re-entry",
             hdr, [[str(v) for v in x] for x in counts], "Model: a re-entry is the next fill of the same rung (same window, target guard on); the one-price ledger and the cap are NOT applied to re-entries. Coins above / below counted over the coins with a base fill.")


# ------------------------------------------------------------------------------------------------ gates and cap
def cap_keep(t_in, t_out, sd, cap):
    """Sequential cap over the coin's fills in entry order, ACROSS windows: a fill is refused when `cap` same-side accepted positions are still open at its entry ms (earlier accepted positions only)."""
    keep = np.ones(len(t_in), bool)
    if cap is None:
        return keep
    openp = []
    for i in np.argsort(t_in, kind="stable"):
        openp = [(te, s) for te, s in openp if te > t_in[i]]
        if sum(1 for te, s in openp if s == sd[i]) >= cap:
            keep[i] = False
        else:
            openp.append((t_out[i], sd[i]))
    return keep


def gates(R, out, F, rules, rule_labels):
    C, ix = R.C, R.ix
    fe = {c: i for i, c in enumerate(F["cols"])}
    nc_ = len(C)
    feat = np.full((nc_, len(F["cols"])), np.nan)
    feat[F["idx"]] = F["F"]
    age, share, dv = R.col("age_h"), R.col("share"), R.col("depth_v")
    G = [("none", np.ones(nc_, bool))]
    for A in (3, 6, 12):
        G.append((f"wick age <= {A} h", ~(age > A)))
    for th in (0.2, 0.33, 0.5, 0.7, 0.9):
        G.append((f"approach share >= {th:g}", ~(share < th)))
    for k in (4, 5, 6, 8, 10, 12, 15, 20):
        G.append((f"depth <= {k} V", ~(dv > k)))
    # sweep against the coin's own earlier median (fills before this one in time, at least 10)
    for nm, col in (("pre sweep $", "pre_usd"), ("pre sweep levels", "pre_lv"), ("at-fill sweep $ (not an entry gate: known at the fill)", "at_usd"), ("at-fill sweep levels (not an entry gate)", "at_lv")):
        keep = np.ones(nc_, bool)
        for c in R.coins:
            idx = R.by_coin[c]
            idx = idx[np.argsort(R.col("t_in")[idx], kind="stable")]
            v = feat[idx, fe[col]]
            for j, i in enumerate(idx):
                prev = v[:j][np.isfinite(v[:j])]
                if len(prev) >= 10 and np.isfinite(v[j]) and v[j] < np.median(prev):
                    keep[i] = False
        G.append((f"{nm} >= own earlier median", keep))
    for h in (1, 4, 24):
        for b in (5, 10, 20):
            n = feat[:, fe[f"sw_n{h}h_{b}V"]]
            G.append((f"no swing point of {h} h within {b} V beyond the entry", ~(n >= 1)))
            if b == 10:
                G.append((f"fewer than 2 swing points of {h} h within {b} V beyond the entry", ~(n >= 2)))
    base_ref = {r: metrics_rule(R, r) for r in rules}
    rows_pc, counts = [], []
    month_idx = np.nonzero(R.month)[0]
    t_in = R.col("t_in")
    sdv = R.col("sd")
    combos = [(nm, m, None) for nm, m in G] + [(f"cap {cp}", np.ones(nc_, bool), cp) for cp in (1, 2)] \
        + [(f"depth <= {k} V + cap {cp}", ~(dv > k), cp) for k in (5, 10, 20) for cp in (1, 2)]
    for gi, (nm, gm, cp) in enumerate(combos):
        for r, lab in zip(rules, rule_labels):
            keep = np.zeros(nc_, bool)
            for c in R.coins:
                idx = R.by_coin[c]
                idx = idx[gm[idx]]
                if cp is not None and len(idx):
                    kk = cap_keep(t_in[idx], R.X[idx, r, 1], sdv[idx], cp)
                    idx = idx[kk]
                keep[idx] = True
            m = metrics_rule(R, r, keep)
            lose = earn = 0
            nref = 0
            refused_named = {}
            for c in R.coins:
                idx = R.by_coin[c]
                ref = idx[~keep[idx]]
                if len(ref):
                    nref += len(ref)
                    usd = 500.0 * R.X[ref, r, 4].sum() / 1e4
                    lose += usd < -EQ_USD
                    earn += usd > EQ_USD
                    if R.syms[c] in ("UAIUSDT", "SIRENUSDT", "QUSDT", "AINUSDT", "AGTUSDT", "BULLAUSDT"):
                        refused_named[R.syms[c]] = (len(ref), usd)
                refusd = 500.0 * R.X[ref, r, 4].sum() / 1e4 if len(ref) else 0.0
                rows_pc.append([lab, nm, R.syms[c], len(ref), fmt(refusd, 1)] + row_of("", m[c])[1:])
            a, e, b, ddl, ddh, wb, ww, mu, md = compare_counts(base_ref[r], m)
            nm_txt = "; ".join(f"{k.replace('USDT', '')} {v[0]} / {v[1]:+.0f}" for k, v in sorted(refused_named.items()))
            counts.append([lab, nm, nref, len([1 for c in R.coins if (~keep[R.by_coin[c]]).any()]), lose, earn, a, e, b, ddl, ddh, wb, ww, nm_txt])
    write_csv(f"{out}/gates-per-coin.csv.gz", ["exit", "gate", "coin", "refused_fills", "refused_usd"] + list(COLS), rows_pc)
    hdr = ["exit", "entry gate / cap", "refused fills", "coins touched", "coins losing on the refused part (gate gained)", "coins earning on it (gate cost)", "kept: net $ above ungated", "equal", "below", "dd lower", "dd higher", "worst better", "worst worse", "named coins: refused fills / refused $"]
    write_csv(f"{out}/gates-counts.csv", hdr, counts)
    write_md(f"{out}/gates-counts.md", "Entry gates and cap as flags on the same pass (model: a refused fill is dropped and not re-armed; cap counts the coin's open positions across windows)", hdr, [[str(v) for v in x] for x in counts],
             "Counts of coins; refused $ is per coin under the named exit. «losing / earning on the refused part» is counted with |refused $| > 0.5. Gates are selected by nothing: every row is shown.")
    return F


MULT = (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0)


def layer(R, rule, rund, pos=500.0):
    """The run directory of the Trades-tab exporter (`wick_page_runs.run_fills`): the base fills of the month under the exit `rule` (setting 4 = the headline of the other runs; `how` 8 (stop) is written as 5 = «hard stop taker» so the tab labels it a stop),
    per-coin-last-2-months.csv (the exporter's file name; column `e1_usd`, the file holds the month)."""
    os.makedirs(rund, exist_ok=True)
    C, ix = R.C, R.ix
    rows = []
    for c in R.coins:
        for i in R.by_coin[c]:
            how = int(R.X[i, rule, 3])
            how = 5 if how == 8 else how
            net = float(R.X[i, rule, 4])
            rows.append([c, int(C[i, ix["D"]]), 4, 0, int(C[i, ix["sd"]]), int(C[i, ix["rung"]]), MULT[int(C[i, ix["rung"]])], MULT[int(C[i, ix["rung"]])], int(C[i, ix["t_in"]]), C[i, ix["p_in"]], int(R.X[i, rule, 1]), R.X[i, rule, 2], how, net,
                         C[i, ix["level"]], C[i, ix["centre"]], net * pos / 1e4, R.syms[c], 0, pos])
    hdr = ["coin", "D", "setting", "vid", "sd", "rung", "d_sig", "mult", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "usd", "sym", "k", "pos"]
    write_csv(f"{rund}/fills.csv.gz", hdr, rows)
    per = {}
    for r in rows:
        per[r[17]] = per.get(r[17], 0.0) + r[16]
    write_csv(f"{rund}/per-coin-last-2-months.csv", ["coin", "e1_usd"], [[k, repr(v)] for k, v in sorted(per.items())])
    print("e1 layer fills", len(rows), "coins", len(per), "usd", round(sum(per.values()), 2), flush=True)


# ------------------------------------------------------------------------------------------------ main
def best_rules(srt):
    """The best exit by coin count (rule written AFTER the first look at the counts table, said in the README): among the rules that change at least 10 coins (above + below >= 10) the largest above - below;
    ties: fewer coins below, then more coins with a lower drawdown. Rows of `srt` = counts rows (index 4 above, 6 below, 7 above - below, 8 dd lower)."""
    cand = [x for x in srt if x[0] != 0 and x[4] + x[6] >= 10]
    return sorted(cand, key=lambda x: (-x[7], x[6], -x[8], x[0]))


def main(run4, out, run3=None, run2=None):
    os.makedirs(out, exist_ok=True)
    R = Run(run4)
    print(f"candidates {len(R.C)}, month {int(R.month.sum())}, coins {len(R.coins)}, rules {len(R.rule_names)}", flush=True)
    reconcile(R, out)
    base = metrics_rule(R, 0)
    write_csv(f"{out}/base-per-coin.csv", ["coin"] + list(COLS), [[R.syms[c]] + row_of("", base[c])[1:] for c in R.coins])
    allm, srt, named = exit_grid(R, out)
    reentry(R, out, allm)
    ranked = best_rules(srt)
    top = [x[0] for x in ranked[:2]]
    np.save(f"{out}/best-rules.npy", np.array([x[0] for x in ranked[:10]]))
    print("two best exits by coin count:", [(R.rule_names[i], [x for x in ranked if x[0] == i][0][4:9]) for i in top], flush=True)
    fpath = f"{run4}/feats.npz"
    if os.path.exists(fpath):
        F = np.load(fpath, allow_pickle=True)
        F = {"idx": F["idx"], "F": F["F"], "cols": [str(c) for c in F["cols"]]}
        gates(R, out, F, [0] + top, ["centre (base)"] + [R.rule_names[i] for i in top])
    lay = next(x[0] for x in ranked if "C" not in R.rule_fams[x[0]])             # the tab draws one exit order per fill: a half cut (two exit legs) is not a layer
    layer(R, lay, f"{out}/layer-run")
    np.save(f"{out}/layer-rule.npy", np.array([lay]))
    print("layer exit:", R.rule_names[lay], flush=True)
    # the base fills with their features (the layer and the README read it)
    C, ix = R.C, R.ix
    hdr = ["coin", "window_D", "side", "rung", "t_in", "p_in", "level", "centre", "unit_V10", "t_out", "how", "net_bps", "age_h", "share_10_60", "depth_V", "depth_floor"]
    rows = []
    for c in R.coins:
        for i in R.by_coin[c]:
            rows.append([R.syms[c], int(C[i, ix["D"]]), int(C[i, ix["sd"]]), int(C[i, ix["rung"]]), int(C[i, ix["t_in"]]), C[i, ix["p_in"]], C[i, ix["level"]], C[i, ix["centre"]], C[i, ix["unit"]], int(R.X[i, 0, 1]), int(R.X[i, 0, 3]), fmt(R.X[i, 0, 4], 3), fmt(C[i, ix["age_h"]], 2), fmt(C[i, ix["share"]], 3), fmt(C[i, ix["depth_v"]], 2), fmt(C[i, ix["depth_floor"]], 2)])
    write_csv(f"{out}/fills-base.csv.gz", hdr, rows)
    if run3 and run2:
        latency(R, [R] + [Run(run3), Run(run2)], out, [0] + top)


def latency(R4, runs, out, rules):
    """Run 5: per coin net at 4 / 3 / 2 ms for the base and the two best exits, and the fills that change (the base fills present in only one latency)."""
    rows, counts = [], []
    keysets = []
    for Rx in runs:
        C, ix = Rx.C, Rx.ix
        keysets.append({(Rx.syms[int(Rx.coin[i])], int(C[i, ix["sd"]]), int(C[i, ix["rung"]]), int(C[i, ix["t_in"]])) for i in np.nonzero(Rx.month)[0]})
    for r in rules:
        ms = [metrics_rule(Rx, r) for Rx in runs]
        for Rx, m in zip(runs, ms):
            for c in Rx.coins:
                rows.append([R4.rule_names[r], fmt(Rx.lat, 0), Rx.syms[c]] + row_of("", m[c])[1:])
        for k in (1, 2):
            a, e, b, ddl, ddh, wb, ww, mu, md = compare_counts({R4.syms[c]: v for c, v in ms[0].items()}, {Rx.syms[c]: v for c, v in ms[k].items()})
            only4 = len(keysets[0] - keysets[k])
            onlyk = len(keysets[k] - keysets[0])
            counts.append([R4.rule_names[r], f"{fmt(runs[k].lat, 0)} ms vs 4 ms", a, e, b, ddl, ddh, wb, ww, len(keysets[0]), len(keysets[k]), only4, onlyk])
    write_csv(f"{out}/latency-per-coin.csv.gz", ["exit", "lat_ms", "coin"] + list(COLS), rows)
    hdr = ["exit", "latency", "coins net $ above 4 ms", "equal", "below", "dd lower", "dd higher", "worst better", "worst worse", "fills at 4 ms", "fills at this latency", "fills only at 4 ms", "fills only at this latency"]
    write_csv(f"{out}/latency-counts.csv", hdr, counts)
    write_md(f"{out}/latency-counts.md", "Latency 4 / 3 / 2 ms (the owner: «задержку я сказал титровать до 2 мс»): coins above / equal / below 4 ms and the fills that change", hdr, [[str(v) for v in x] for x in counts],
             "The same pass at lat 3 and 2 (entries AND exits; the second grid, the order delay of every limit and market order). Counts of coins with a base fill at 4 ms.")


if __name__ == "__main__":
    main(*sys.argv[1:])
