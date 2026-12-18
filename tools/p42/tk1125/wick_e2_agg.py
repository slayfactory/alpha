#!/usr/bin/env python3
"""TK-1125 E2: tables of the second exit list on the E1 composed base (srv; reads `run.npz` of `wick_e2.py`; the E1 run for the candidate check).
Every per-coin row of every table is `wick_e1_metrics.coin_metrics` (percent of the coin's capital, Sharpe, drawdown, best / worst, losses in a row, win rate, MFE / MAE; $ last). Month = entries 14.10-13.11.2026 UTC, times GMT+4, per coin, never pooled; counts of coins are counts.
Usage: python wick_e2_agg.py <run dir> <out dir> [<E1 run.npz> [<noise-band.csv>]]"""
import csv
import gzip
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_e1_agg as a1
from wick_e1_agg import Run, metrics_rule, compare_counts, row_of, write_csv, write_md, fmt, hhmm, episodes, MAT_PCT, EQ_USD
from wick_e1_metrics import MS0, MS1, DAY, COLS

# the episodes of the brief (times GMT+4): the first three as in E1 (the base's own episode chained within 60 s), IRYS 23.10 23:10 = the first chain that starts in 23:00-23:30
EPISODES = (("UAI 08.11 05:20", "UAIUSDT", MS0 + 25 * DAY + 3_600_000 * 1 + 600_000, MS0 + 25 * DAY + 3_600_000 * 1 + 1_800_000, "start"),
            ("SIREN 16.10", "SIRENUSDT", MS0 + DAY - 4 * 3_600_000 + DAY, MS0 + 2 * DAY - 4 * 3_600_000 + DAY, "worst"),
            ("Q 27.10", "QUSDT", MS0 + 13 * DAY - 4 * 3_600_000, MS0 + 14 * DAY - 4 * 3_600_000, "worst"),
            ("IRYS 23.10 23:10", "IRYSUSDT", MS0 + 9 * DAY + 19 * 3_600_000, MS0 + 9 * DAY + 19 * 3_600_000 + 1_800_000, "start"))
FAMS_ALONE = ("CTR", "PCT", "RR", "NAT")
FAM_TEXT = {"CTR": "centre variants (frozen at the leg start / partial distance / time cap)", "PCT": "fixed profit take in % of the entry", "RR": "risk-reward (take = k x stop distance)", "NAT": "NATR exits (take, stop, risk-reward in NATR units)",
            "ST": "stop4d (E1)", "CU": "cut2d (E1)", "TS": "trailing stop a0.5 b1 (E1)"}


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
        out[name] = (sym, [i for i in R.by_coin[c] if ep[int(i)] == gid])
    return out


def load_noise(path, R):
    """-> {coin index: half width of the noise band in net % points} or None. The P1a file is not in this tree when the run was made; tolerant: a column named band_pct / half_width_pct / spread_pct / range_pct per coin.
    A band given as a full range (min .. max over the phases) is used as given: a rule is «outside» when the change of the coin's net % against the base is larger than the band."""
    if not path or not os.path.exists(path):
        return None
    with open(path, encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return None
    col = next((k for k in ("band_pp", "band_pct", "half_width_pct", "spread_pct", "range_pct", "band", "range") if k in rows[0]), None)
    ck = next((k for k in ("coin", "sym", "symbol") if k in rows[0]), None)
    if col is None or ck is None:
        return None
    sym2c = {s: i for i, s in enumerate(R.syms)}
    out = {}
    for r in rows:
        c = sym2c.get(r[ck])
        try:
            v = float(r[col])
        except ValueError:
            continue
        if c is not None:
            out[c] = abs(v)
    return out or None


def check_against_e1(R, e1path, out):
    """The base of this run against the E1 run: the same candidates (key, exit time, net) and the same base net in X[:, 0]."""
    z = np.load(e1path, allow_pickle=True)
    C1, cc1 = z["C"], list(z["ccols"])
    i1 = {c: i for i, c in enumerate(cc1)}
    z.close()
    m1 = (C1[:, i1["t_in"]] >= MS0) & (C1[:, i1["t_in"]] < MS1)
    k1 = {(int(r[i1["coin"]]), int(r[i1["D"]]), int(r[i1["sd"]]), int(r[i1["rung"]]), int(r[i1["t_in"]])): (r[i1["t_out0"]], r[i1["net0"]]) for r in C1[m1]}
    ix = R.ix
    k2 = {(int(r[ix["coin"]]), int(r[ix["D"]]), int(r[ix["sd"]]), int(r[ix["rung"]]), int(r[ix["t_in"]])): (r[ix["t_out0"]], r[ix["net0"]]) for r in R.C[R.month]}
    eq = sum(1 for k, v in k2.items() if k in k1 and v[0] == k1[k][0] and abs(v[1] - k1[k][1]) < 1e-9)
    xb = float(np.abs(R.X[:, 0, 4] - R.C[:, ix["net0"]]).max()) if len(R.C) else 0.0
    nn = int(np.isnan(R.C[R.month, ix["natp"]]).sum())
    ci = int(np.isnan(R.C[R.month, ix["tcap_is"]]).sum())
    cc = int(np.isnan(R.C[R.month, ix["tcap_c"]]).sum())
    txt = (f"month base fills: this run {len(k2)}, E1 run {len(k1)}; equal key + exit time + net {eq}; only here {sum(1 for k in k2 if k not in k1)}, only in E1 {sum(1 for k in k1 if k not in k2)}; max |X[base] - net0| = {xb:.3g} bps\n"
           f"month fills without NATR {nn}, without the in-sample time cap {ci}, without the causal time cap (fewer than 5 closed fills of the coin before the entry) {cc} of {len(k2)}")
    open(f"{out}/reconcile-to-e1.txt", "w", encoding="utf-8").write(txt + "\n")
    print(txt, flush=True)
    return eq == len(k2) == len(k1)


def rule_table(R, out, noise):
    names, fams = R.rule_names, R.rule_fams
    nR = len(names)
    base = metrics_rule(R, 0)
    ep = episodes(R)
    named = named_episode_ids(R, ep)
    cap_base = {c: base[c]["capital"] for c in R.coins}
    rows_pc, counts = [], []
    allm = {0: base}
    for r in range(nR):
        m = base if r == 0 else metrics_rule(R, r)
        allm[r] = m
        for c in R.coins:
            dpc = (m[c]["net_pct"] if m[c]["trades"] else 0.0) - base[c]["net_pct"] if base[c]["trades"] else float("nan")
            bd = noise.get(c) if noise is not None else None
            mark = "" if bd is None or dpc != dpc else ("above outside" if dpc > bd else ("below outside" if dpc < -bd else "inside"))
            rows_pc.append([names[r], fams[r] or "base", R.syms[c]] + row_of("", m[c])[1:] + [fmt(dpc, 2), fmt(bd, 2) if bd is not None else "", mark])
        a, e, b, ddl, ddh, wb, ww, mu, md = compare_counts(base, m)
        ao = bo = ""
        if noise is not None:
            ao = bo = 0
            for c in R.coins:
                if c not in noise or base[c]["trades"] == 0:
                    continue
                dp = (m[c]["net_pct"] if m[c]["trades"] else 0.0) - base[c]["net_pct"]
                ao += dp > noise[c]
                bo += dp < -noise[c]
        epn = []
        for nm, (sym, ids) in named.items():
            usd = 500.0 * R.X[ids, r, 4].sum() / 1e4
            epn.append((usd, 100.0 * usd / cap_base[R.sym2c[sym]] if cap_base[R.sym2c[sym]] else float("nan")))
        counts.append([r, names[r], fams[r] or "base", len(R.coins), a, e, b, a - b, ddl, ddh, wb, ww, mu, md, ao, bo] + [x for pair in epn for x in (fmt(pair[1], 1), fmt(pair[0], 0))])
    write_csv(f"{out}/exit-grid-per-coin.csv.gz", ["rule", "family", "coin"] + list(COLS) + ["delta_net_pct_vs_base_pp", "p1a_band_pp", "vs_p1a_band"], rows_pc)
    ep_names = list(named.keys())
    hdr = ["#", "rule", "family", "coins", "net $ above base", "equal", "below", "above - below", "dd lower", "dd higher", "worst better", "worst worse", f"net % up >= {MAT_PCT:g} pp", "net % down", "above outside band", "below outside band"]
    for n in ep_names:
        hdr += [f"{n} net % of coin capital", f"{n} net $"]
    write_csv(f"{out}/exit-grid-counts.csv", hdr, counts)
    srt = sorted(counts, key=lambda x: (-x[7], x[6], x[0]))
    note = ("Counts over the coins with a base fill in the month (rows of coins, not sums of $); equal = |Δ net $| ≤ 0.5; capital moves with the rule (concurrent positions), so net % and net $ are both counted. "
            + ("Band: the coin's half width from the P1a noise-band file; «outside» = the change of the coin's net % against the base is larger than it. " if noise is not None else
               "NO noise band: the P1a file `p1a-phase-step/noise-band.csv` does not exist in this tree, the columns «outside band» are empty; the count of coins by ≥ 1 pp is my cut, not a band. ")
            + "Episodes = the base's own episode (fills chained within 60 s): " + "; ".join(f"{n} = {nm[0]} {len(nm[1])} fills from {hhmm(R.col('t_in')[nm[1][0]])}" for n, nm in named.items())
            + ". Episode % = the episode's net $ over the coin's BASE capital (max concurrent x 500 $), the same denominator for every rule.")
    write_md(f"{out}/exit-grid-counts.md", "Exit grid E2 — rules against the centre exit, coins above / equal / below, sorted by above - below", hdr, [[str(v) for v in x] for x in srt], note)
    return allm, counts, srt, named, base


def family_tables(R, out, counts, named):
    """Per family (alone and each pairing): the number of rules, the range of coins above / below, the best rule by the E1 rule (>= 10 coins changed, largest above - below) and the episodes under it."""
    ep_names = list(named.keys())
    fam_of = {}
    for x in counts:
        fam_of.setdefault(x[2], []).append(x)
    hdr = ["family", "what", "rules", "above min-max", "below min-max", "rules with above - below > 0", "best rule (>= 10 coins changed)", "above / equal / below", "net % of coins up >= 1 pp / down"] + [f"{n} net % / $ under the best" for n in ep_names] + [f"{n} range of $ over the family" for n in ep_names]
    rows = []
    order = list(FAMS_ALONE) + [f"{f}+{k}" for f in FAMS_ALONE for k in ("ST", "CU", "TS")] + ["ST", "CU", "TS"]
    for fam in order:
        lst = fam_of.get(fam)
        if not lst:
            continue
        pos = [x for x in lst if x[7] > 0]
        cand = sorted([x for x in lst if x[4] + x[6] >= 10], key=lambda x: (-x[7], x[6], -x[8], x[0]))
        best = cand[0] if cand else None
        what = FAM_TEXT.get(fam) or " + ".join(FAM_TEXT.get(p, p).split(" (")[0] for p in fam.split("+"))
        eps_b = [f"{x} / {y}" for x, y in zip(best[16::2], best[17::2])] if best else [""] * len(ep_names)
        rng = []
        for j in range(len(ep_names)):
            v = [float(x[17 + 2 * j]) for x in lst if x[17 + 2 * j] != ""]
            rng.append(f"{min(v):.0f} … {max(v):.0f}" if v else "")
        rows.append([fam, what, len(lst), f"{min(x[4] for x in lst)}-{max(x[4] for x in lst)}", f"{min(x[6] for x in lst)}-{max(x[6] for x in lst)}", len(pos),
                     best[1] if best else "none changes ≥ 10 coins", f"{best[4]} / {best[5]} / {best[6]}" if best else "", f"{best[12]} / {best[13]}" if best else ""] + eps_b + rng)
    write_csv(f"{out}/family-summary.csv", hdr, rows)
    base_ep = [(x[16 + 2 * j], x[17 + 2 * j]) for x in counts[:1] for j in range(len(ep_names))]
    write_md(f"{out}/family-summary.md", "Families — E2 exit rules against the centre exit",
             hdr, [[str(v) for v in r] for r in rows],
             "Base episodes (net % of the coin's capital / net $): " + "; ".join(f"{n} {a} % / {b} $" for n, (a, b) in zip(ep_names, base_ep)) + ". Best = the E1 rule: among the rules that change at least 10 coins (above + below ≥ 10) the largest above - below. Counts of coins in the month, not sums.")
    return rows


def curves(R, out, counts):
    """The curves of the families as tables of the alone rules in the order of their parameter: coins above / equal / below, the median and worst net % change of the coin against the base."""
    base = metrics_rule(R, 0)
    names = R.rule_names
    rows = []
    for x in counts:
        if x[2] not in FAMS_ALONE:
            continue
        r = x[0]
        m = metrics_rule(R, r)
        d = [(m[c]["net_pct"] if m[c]["trades"] else 0.0) - base[c]["net_pct"] for c in R.coins if base[c]["trades"]]
        hows = R.X[R.month, r, 3].astype(int)
        rows.append([x[2], names[r], x[4], x[5], x[6], fmt(float(np.median(d)), 2), fmt(float(np.min(d)), 1), fmt(float(np.max(d)), 1), int((hows == 14).sum()), int((hows == 8).sum()), int((hows == 7).sum()), int((hows == 0).sum()), int((hows == 1).sum()), int((hows == 3).sum())])
    write_csv(f"{out}/curves.csv", ["family", "rule", "above", "equal", "below", "median Δ net % of a coin", "min Δ net %", "max Δ net %", "exits by time cap", "by stop", "by take", "by centre", "taker at arrival", "end of tape"], rows)
    write_md(f"{out}/curves.md", "Curves of the E2 families (alone), per rule", ["family", "rule", "above", "equal", "below", "median Δ net % of a coin", "min Δ net %", "max Δ net %", "time cap", "stop", "take", "centre", "arrival", "tape end"], [[str(v) for v in r] for r in rows],
             "Δ net % = the coin's net % under the rule minus under the centre exit (percentage points of the coin's own capital); the last six columns count the month fills by how they ended. Counts of coins and of fills, not sums.")


def layer(R, rule, rund, pos=500.0):
    """The run directory of the Trades-tab exporter: the base fills under the exit `rule` (setting 4; `how` 8 written as 5 = stop, 14 (time cap) written as 3 = end of tape would be wrong: it is written as 5 as well, a taker exit)."""
    os.makedirs(rund, exist_ok=True)
    C, ix = R.C, R.ix
    MULT = a1.MULT
    rows = []
    for c in R.coins:
        for i in R.by_coin[c]:
            how = int(R.X[i, rule, 3])
            how = 5 if how in (8, 14) else how
            net = float(R.X[i, rule, 4])
            rows.append([c, int(C[i, ix["D"]]), 4, 0, int(C[i, ix["sd"]]), int(C[i, ix["rung"]]), MULT[int(C[i, ix["rung"]])], MULT[int(C[i, ix["rung"]])], int(C[i, ix["t_in"]]), C[i, ix["p_in"]], int(R.X[i, rule, 1]), R.X[i, rule, 2], how, net,
                         C[i, ix["level"]], C[i, ix["centre"]], net * pos / 1e4, R.syms[c], 0, pos])
    hdr = ["coin", "D", "setting", "vid", "sd", "rung", "d_sig", "mult", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "usd", "sym", "k", "pos"]
    write_csv(f"{rund}/fills.csv.gz", hdr, rows)
    per = {}
    for r in rows:
        per[r[17]] = per.get(r[17], 0.0) + r[16]
    write_csv(f"{rund}/per-coin-last-2-months.csv", ["coin", "e2_usd"], [[k, repr(v)] for k, v in sorted(per.items())])
    print("e2 layer fills", len(rows), "coins", len(per), "usd", round(sum(per.values()), 2), flush=True)


def main(rund, out, e1path=None, noisepath=None):
    os.makedirs(out, exist_ok=True)
    R = Run(rund)
    R.sym2c = {s: i for i, s in enumerate(R.syms)}
    print(f"candidates {len(R.C)}, month {int(R.month.sum())}, coins {len(R.coins)}, rules {len(R.rule_names)}", flush=True)
    if e1path:
        ok = check_against_e1(R, e1path, out)
        print("candidates equal to E1:", ok, flush=True)
    noise = load_noise(noisepath, R)
    print("noise band:", "loaded for %d coins" % len(noise) if noise else "none", flush=True)
    base = metrics_rule(R, 0)
    write_csv(f"{out}/base-per-coin.csv", ["coin"] + list(COLS), [[R.syms[c]] + row_of("", base[c])[1:] for c in R.coins])
    allm, counts, srt, named, base = rule_table(R, out, noise)
    family_tables(R, out, counts, named)
    curves(R, out, counts)
    pos = [x for x in counts if x[0] != 0 and x[7] > 0]
    ranked = sorted([x for x in pos if x[4] + x[6] >= 10], key=lambda x: (-x[7], x[6], -x[8], x[0]))
    print("rules with above - below > 0:", len(pos), [(x[1], x[4], x[5], x[6]) for x in pos[:12]], flush=True)
    anatomy(R, out, [x[1] for x in counts if x[2] == "CTR" and x[1].startswith("ctrfrz")])
    lay_c = [x for x in (ranked or sorted(pos, key=lambda x: (-x[7], x[6], x[0]))) if "CU" not in x[2].split("+")]       # the tab draws one exit order per fill: a half cut (two exit legs) is not a layer
    np.save(f"{out}/layer-candidates.npy", np.array([x[0] for x in lay_c[:10]], dtype=np.int64))
    if lay_c:
        lay = lay_c[0][0]
        layer(R, lay, f"{out}/layer-run")
        np.save(f"{out}/layer-rule.npy", np.array([lay]))
        print("layer exit:", R.rule_names[lay], flush=True)
    else:
        print("no rule is above on more coins than below: no layer", flush=True)


def anatomy(R, out, rules):
    """How the frozen-centre rules end their fills (the base's live-centre exit against the rule on the SAME fills) and the hold times; the worst fills of each rule. Fill counts and bps of a position, never pooled across coins in a claim."""
    names = R.rule_names
    C, X, ix = R.C, R.X, R.ix
    m = R.month
    r0 = 0
    hb = (X[m, r0, 1] - C[m, ix["t_in"]]) / 1000.0
    lines = ["# Frozen-centre rules — how the fills end (month, the 1 998 base fills; the same fills under the live-centre exit for comparison)", "",
             "| rule | how | fills | mean net bps rule | sum net $ rule | mean net bps same fills, base | sum net $ same fills, base |", "|---|---|---|---|---|---|---|"]
    hold = ["", "| rule | hold median s (base) | hold median s (rule) | p90 s (rule) | max s (rule) |", "|---|---|---|---|---|"]
    worst = ["", "| rule | coin | side | entered (GMT+4) | entry | exit (GMT+4) | exit price | how | net bps (rule) | net bps (base) |", "|---|---|---|---|---|---|---|---|---|---|"]
    for nm in rules:
        r = names.index(nm)
        how = X[m, r, 3].astype(int)
        net, nb = X[m, r, 4], X[m, r0, 4]
        for h, lab in ((0, "0 target (frozen level)"), (1, "1 taker at arrival"), (3, "3 end of tape")):
            sel = how == h
            if sel.any():
                lines.append(f"| {nm} | {lab} | {int(sel.sum())} | {net[sel].mean():.0f} | {500.0 * net[sel].sum() / 1e4:.0f} | {nb[sel].mean():.0f} | {500.0 * nb[sel].sum() / 1e4:.0f} |")
        hr = (X[m, r, 1] - C[m, ix["t_in"]]) / 1000.0
        hold.append(f"| {nm} | {np.median(hb):.0f} | {np.median(hr):.0f} | {np.percentile(hr, 90):.0f} | {hr.max():.0f} |")
        idx = np.nonzero(m)[0]
        for i in idx[np.argsort(X[idx, r, 4])[:6]]:
            worst.append(f"| {nm} | {R.syms[int(C[i, ix['coin']])]} | {'long' if C[i, ix['sd']] > 0 else 'short'} | {hhmm(C[i, ix['t_in']])} | {C[i, ix['p_in']]:.6g} | {hhmm(X[i, r, 1])} | {X[i, r, 2]:.6g} | {int(X[i, r, 3])} | {X[i, r, 4]:.0f} | {X[i, 0, 4]:.0f} |")
    open(f"{out}/frozen-centre-anatomy.md", "w", encoding="utf-8").write("\n".join(lines + hold + worst) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:5])
