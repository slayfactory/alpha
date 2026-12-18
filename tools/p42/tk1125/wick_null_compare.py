#!/usr/bin/env python3
"""TK-1125: the equality check of the Rust nulls (`alpha-wicknull null` / `metrics`) against the Python tables of the stored P5b / P7b / P9 runs (glue only).

  p5b <rust out dir (null.tsv, verdict.tsv, summary.tsv)> <stored summary-phase-base-cell.csv> [<wick_null_pyref.py csv: the same nulls at full precision>]
  p7b <rust out dir> <stored agg dir: null-phase-cell.csv, reading-by-cell.csv>
  p9  <rust out dir> <stored agg dir>

The stored csv files carry 4 decimals (`float_format="%.4f"`), so a number matches when |rust - stored| <= 5.1e-5 (the rounding); the pyref csv is the Python at full precision (matches at 1e-9).
Prints, per column, the largest absolute difference and the number of rows compared; the verdict columns (booleans, «k of n phases») count mismatches; exit code 1 on any verdict mismatch or a number beyond its tolerance."""
import re
import sys

import numpy as np
import pandas as pd

TOL_CSV = 5.1e-5
TOL_FULL = 1e-9
UAI = "UAIUSDT"
P5B_NUM = {   # stored column -> (job kind, mode, statistic, column of null.tsv)
    "q": ("share", "episode", "episodes < -2 % ex-UAI", "q"),
    "null_eps_obs": ("share", "episode", "episodes < -2 % ex-UAI", "obs"), "null_eps_p5": ("share", "episode", "episodes < -2 % ex-UAI", "p5"), "null_eps_p95": ("share", "episode", "episodes < -2 % ex-UAI", "p95"),
    "null_w10_obs": ("share", "episode", "ten worst episodes, loss pp ex-UAI", "obs"), "null_w10_p5": ("share", "episode", "ten worst episodes, loss pp ex-UAI", "p5"), "null_w10_p95": ("share", "episode", "ten worst episodes, loss pp ex-UAI", "p95"),
    "null_book_obs": ("share", "episode", "book dd % of book capital", "obs"), "null_book_p5": ("share", "episode", "book dd % of book capital", "p5"),
    "null_money_obs": ("share", "episode", "ex-UAI money $", "obs"), "null_money_p5": ("share", "episode", "ex-UAI money $", "p5"), "null_money_p95": ("share", "episode", "ex-UAI money $", "p95"),
    "null_money_fill_p95": ("share", "fill", "ex-UAI money $", "p95"),
    "q_matched": ("money", "episode", "episodes < -2 % ex-UAI", "q"),
    "m_eps_p5": ("money", "episode", "episodes < -2 % ex-UAI", "p5"), "m_eps_p50": ("money", "episode", "episodes < -2 % ex-UAI", "p50"),
    "m_w10_p5": ("money", "episode", "ten worst episodes, loss pp ex-UAI", "p5"), "m_w10_p50": ("money", "episode", "ten worst episodes, loss pp ex-UAI", "p50"),
    "m_dd_p5": ("money", "episode", "largest dd % ex-UAI", "p5"), "m_dd_p50": ("money", "episode", "largest dd % ex-UAI", "p50"), "m_dd_obs": ("money", "episode", "largest dd % ex-UAI", "obs"),
}
P5B_FLAG = {"low_i": ("share", "low_i"), "low_ii": ("share", "low_ii"), "lower": ("share", "lower"), "eps_above_p95": ("share", "eps_above_p95"), "money_below_p5": ("share", "money_below_p5"),
            "sel_i": ("money", "low_i"), "sel_ii": ("money", "low_ii"), "selective": ("money", "lower"), "sel_dd": ("money", "low_dd")}
P5B_SUM = ("fills", "coins", "dd_max", "dd_max_exUAI", "mtm_max", "mtm_max_exUAI", "book_dd_pct", "book_dd_pct_exUAI", "eps", "eps_lt2", "eps_lt2_exUAI", "eps_lt5", "worst10_loss_pp", "worst10_loss_pp_exUAI", "money_usd", "money_exUAI_usd")
bad = []


def report(name, rust, stored, tol, key_desc=None):
    a, b = np.asarray(rust, float), np.asarray(stored, float)
    both_nan = np.isnan(a) & np.isnan(b)
    d = np.where(both_nan, 0.0, np.abs(a - b))
    d = np.where(np.isnan(d), np.inf, d)
    mx = float(d.max()) if len(d) else 0.0
    ok = mx <= tol
    print(f"{'ok ' if ok else 'BAD'} {name:28s} rows {len(d):6d}  max |diff| {mx:.3e}")
    if not ok:
        bad.append(name)
    return mx


def p5b_frames(rust):
    nl = pd.read_csv(f"{rust}/null.tsv", sep="\t")
    nl[["phase_ms", "base"]] = nl.phase.str.split("|", expand=True)
    nl["phase_ms"] = nl.phase_ms.astype(int)
    nl["stack_cell"] = nl.cell.str.split("|", n=2).str[2]
    vd = pd.read_csv(f"{rust}/verdict.tsv", sep="\t")
    vd[["phase_ms", "base"]] = vd.phase.str.split("|", expand=True)
    vd["phase_ms"] = vd.phase_ms.astype(int)
    vd["stack_cell"] = vd.cell.str.split("|", n=2).str[2]
    sm = pd.read_csv(f"{rust}/summary.tsv", sep="\t")
    sm["phase_ms"] = sm.cell.str.extract(r"^ph(\d+)\|")[0].astype(float)
    sm = sm.dropna(subset=["phase_ms"])
    sm["phase_ms"] = sm.phase_ms.astype(int)
    sm["base"] = sm.cell.str.split("|").str[1]
    sm["stack_cell"] = sm.cell.str.split("|", n=2).str[2]
    return nl, vd, sm


def rust_p5b(nl, vd, sm):
    idx = ["phase_ms", "base", "stack_cell"]
    out = {}
    for col, (kind, mode, stat, c) in P5B_NUM.items():
        sub = nl[(nl.qkind == kind) & (nl["mode"] == mode) & (nl.stat == stat)].set_index(idx)[c]
        out[col] = sub
    for col, (kind, f) in P5B_FLAG.items():
        sub = vd[(vd.qkind == kind) & (vd["mode"] == "episode")].set_index(idx)[f]
        out[col] = sub.astype(bool)
    for col in P5B_SUM:
        out[col] = sm.set_index(idx)[col]
    return pd.DataFrame(out)


def compare_p5b(rust, stored, pyref=None):
    nl, vd, sm = p5b_frames(rust)
    R = rust_p5b(nl, vd, sm)
    idx = ["phase_ms", "base", "stack_cell"]
    S = pd.read_csv(stored).set_index(idx)
    for label, other, tol in (("stored csv (4 decimals)", S, TOL_CSV), ("python at full precision", None if pyref is None else pd.read_csv(pyref).set_index(idx), TOL_FULL)):
        if other is None:
            continue
        print(f"== P5b: rust against the {label}")
        common = R.index.intersection(other.index)
        print(f"   cells in rust {len(R)}, in the reference {len(other)}, compared {len(common)}")
        for col in list(P5B_NUM) + list(P5B_SUM):
            if col in other.columns:
                report(col, R.loc[common, col], other.loc[common, col], tol)
        for col in P5B_FLAG:
            if col in other.columns:
                mm = int((R.loc[common, col].astype(bool) != other.loc[common, col].astype(bool)).sum())
                print(f"{'ok ' if mm == 0 else 'BAD'} {col:28s} rows {len(common):6d}  verdict mismatches {mm}")
                if mm:
                    bad.append(col)
        # the per-cell verdict over the phases: the number of phases at which the cell is lower / selective, per base and cell
        for col in ("lower", "selective", "sel_dd", "eps_above_p95", "money_below_p5"):
            if col in other.columns:
                a = R.loc[common, col].astype(int).groupby(["base", "stack_cell"]).sum()
                b = other.loc[common, col].astype(int).groupby(["base", "stack_cell"]).sum()
                mm = int((a != b).sum())
                print(f"{'ok ' if mm == 0 else 'BAD'} k-of-4 {col:20s} cells {len(a):6d}  mismatches {mm}")
                if mm:
                    bad.append("k-of-4 " + col)


def strip(s):
    return s.split("|", 1)[1] if "|" in s else s


def compare_null_table(rust, stored_dir, label):
    nl = pd.read_csv(f"{rust}/null.tsv", sep="\t")
    nl["phase_ms"] = nl.phase.astype(int)
    nl["cell"] = nl.cell.map(strip)
    nl["ref"] = nl.ref.map(strip)
    nl = nl.rename(columns={"mode": "mode", "share_draws_at_least_as_good": "share"}) if "share" not in nl.columns else nl
    nl = nl.drop_duplicates(["phase_ms", "cell", "ref", "excl", "mode", "stat"])
    S = pd.read_csv(f"{stored_dir}/null-phase-cell.csv")
    S = S.rename(columns={"share_draws_at_least_as_good": "share"})
    key = ["phase_ms", "cell", "ref", "excl", "mode", "stat"]
    Rk, Sk = nl.set_index(key), S.set_index(key)
    print(f"== {label}: null rows, rust {len(Rk)} (both exclusions requested) / stored {len(Sk)}")
    miss = Sk.index.difference(Rk.index)
    print(f"{'ok ' if len(miss) == 0 else 'BAD'} stored rows missing in rust: {len(miss)}")
    if len(miss):
        bad.append("missing rows")
        print(list(miss[:3]))
    common = Sk.index.intersection(Rk.index)
    real = [k for k in common if k[4] != "none"]
    for col in ("q", "obs", "p5", "p50", "p95", "share"):
        report(f"null {col}", Rk.loc[real, col], Sk.loc[real, col], TOL_CSV)
    return nl


def k_of_n(vk, cell, ref, excl_spec, mode):
    r = vk[(vk.cell == cell) & (vk.ref == ref) & (vk.excl_spec == excl_spec) & (vk["mode"] == mode)]
    if not len(r):
        return "no null"
    r = r.iloc[0]
    return f"{int(r.k_lower_tol)} of {int(r.n_phases)}" if int(r.n_phases) else "no null"


def compare_readings(rust, stored_dir, label, tags, nl):
    vk = pd.read_csv(f"{rust}/verdict-k.tsv", sep="\t")
    for c in ("cell", "ref"):
        vk[c] = vk[c].map(strip)
    R = pd.read_csv(f"{stored_dir}/reading-by-cell.csv")
    L0, L1 = "live-nogate-capnone-reoff", "live-gate0.33-capnone-reoff"
    refname = {"L1": L1, "L0": L0}
    n = mm = 0
    for _, row in R.iterrows():
        for tag in tags:
            ref = refname[tag] if tag != "SU" else row["cell"].replace("-gate0.33", "-nogate")
            for mode in ("episode", "fill"):
                for exk in ("UAI", "worst"):
                    col = f"lower_{tag}_{mode}_{exk}"
                    if col not in R.columns:
                        continue
                    n += 1
                    mine = k_of_n(vk, row["cell"], ref, UAI if exk == "UAI" else "@worst", mode)
                    if mine != row[col]:
                        mm += 1
                        print("   mismatch", row["cell"], col, "rust", mine, "stored", row[col])
        # money above the null's p95 (P7b / P9: `obs > p95 + 1e-9` on the episode null without UAI), at L1 (P7b) or the selector's own ungated list (P9)
        for tag, col in (("L1", "money_above_p95_L1"), ("SU", "money_above_p95_SU")):
            if col in R.columns:
                ref = L1 if tag == "L1" else row["cell"].replace("-gate0.33", "-nogate")
                g = nl[(nl.cell == row["cell"]) & (nl.ref == ref) & (nl["mode"] == "episode") & (nl.excl == UAI) & (nl.stat == "ex-UAI money $")]
                mine = f"{int((g.obs > g.p95 + 1e-9).sum())} of {len(g)}" if len(g) else "no null"
                n += 1
                if mine != row[col]:
                    mm += 1
                    print("   mismatch", row["cell"], col, "rust", mine, "stored", row[col])
    print(f"{'ok ' if mm == 0 else 'BAD'} {label}: «beats the null at k of n phases» cells x columns compared {n}, mismatches {mm}")
    if mm:
        bad.append("k of n")


if __name__ == "__main__":
    cmd, a = sys.argv[1], sys.argv[2:]
    if cmd == "p5b":
        compare_p5b(a[0], a[1], a[2] if len(a) > 2 else None)
    elif cmd in ("p7b", "p9"):
        nl = compare_null_table(a[0], a[1], cmd.upper())
        compare_readings(a[0], a[1], cmd.upper(), ("L1", "L0") if cmd == "p7b" else ("SU", "L1", "L0"), nl)
    else:
        sys.exit(__doc__)
    print("RESULT", "BAD: " + ", ".join(bad) if bad else "all columns match")
    sys.exit(1 if bad else 0)
