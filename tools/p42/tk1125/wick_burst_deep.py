"""TK-1125 wick-only v3, second look (written AFTER the first tables, said in the README): is the burst-scaled spacing better than the fixed-sigma spacing AT THE SAME DEPTH?
The critic of v2: the v2 per-fill gain is depth (the base's own fills at >= 38 sigma earn 6.57 $ a fill), not the live machinery. So here only the v3 fills at a realized depth >= 38 sigma are compared, per coin, per fill,
with (a) the v2 headline's fills on the same episodes (they are all 40 / 55 / 80 sigma) and (b) the base's deep fills (d_sig >= 38) on the same episodes; the sign test over coins. Beside it, per depth bucket, the pooled count,
mean $ a fill and the share of fills up of every row, the v2 headline, the v2 always-armed ladder A and the base - a DESCRIPTION of where the money sits by depth, never a headline.
Usage: python wick_burst_deep.py <v3 kb dir> <v2 kb dir> <out dir>"""
import os
import sys

import numpy as np
import pandas as pd

import wick_burst_agg as ba

M2_START = ba.M2_START
EDGES = (15.0, 27.0, 38.0, 47.0, 66.0, 120.0, 1e9)
LABELS = ("15-27", "27-38", "38-47", "47-66", "66-120", ">=120")


def deep_counts(F3, V2, since=None):
    """Per v3 row (and the cap row): coins with a deep fill (>= 38 sigma), per-fill wins / losses against the v2 headline and the base's deep fills on the same episodes, with the one-sided sign-test p."""
    if since is not None:
        F3, V2 = F3[F3["t_in"] >= since], V2[V2["t_in"] >= since]
    head = V2[V2["setting"] == 4]
    bdeep = V2[(V2["setting"] == 0) & (V2["d_sig"] >= ba.DEEP)]
    v2g = head.groupby(["sym", "k"])["usd"].agg(n2="size", u2="sum")
    bg = bdeep.groupby(["sym", "k"])["usd"].agg(nb="size", ub="sum")
    rows = []
    for s in sorted(F3["setting"].unique()):
        if s == 0:
            continue
        d3 = F3[(F3["setting"] == s) & (F3["depth"] >= ba.DEEP)]
        if not len(d3):
            continue
        g3 = d3.groupby(["sym", "k"])["usd"].agg(n3="size", u3="sum")
        m = g3.join(v2g, how="left").join(bg, how="left").fillna(0.0)
        c = m.groupby(level=0).sum()
        q2 = c[c["n2"] > 0]
        qb = c[c["nb"] > 0]
        w2 = int((q2["u3"] / q2["n3"] > q2["u2"] / q2["n2"] + 0.005).sum())
        l2 = int((q2["u3"] / q2["n3"] < q2["u2"] / q2["n2"] - 0.005).sum())
        wb_ = int((qb["u3"] / qb["n3"] > qb["ub"] / qb["nb"] + 0.005).sum())
        lb = int((qb["u3"] / qb["n3"] < qb["ub"] / qb["nb"] - 0.005).sum())
        rows.append(dict(setting=s, coins_with_deep_fill=len(c), up=int((c["u3"] > 1e-9).sum()), down=int((c["u3"] < -1e-9).sum()), deep_fills=int(c["n3"].sum()),
                         vs_v2_per_fill=f"{w2} / {l2} of {len(q2)}", vs_v2_p=ba.sign(w2, l2)[2], vs_base_deep_per_fill=f"{wb_} / {lb} of {len(qb)}", vs_base_deep_p=ba.sign(wb_, lb)[2]))
    return pd.DataFrame(rows)


def bucket_table(F3, V2):
    """Pooled description by realized depth: fills, mean $, share up, worst fill."""
    parts = [(f"v3 setting {s}", F3[F3["setting"] == s]["depth"], F3[F3["setting"] == s]["usd"]) for s in sorted(F3["setting"].unique()) if s > 0]
    for nm, st in (("v2 headline (setting 4)", 4), ("v2 always-armed ladder A (setting 2)", 2), ("base (setting 0)", 0)):
        x = V2[V2["setting"] == st]
        parts.append((nm, x["d_sig"], x["usd"]))
    rows = []
    for nm, d, u in parts:
        b = pd.cut(d, bins=list(EDGES), labels=list(LABELS), right=False)
        for lab in LABELS:
            m = (b == lab).to_numpy()
            if m.sum():
                x = u.to_numpy()[m]
                rows.append(dict(row=nm, depth_sigma=lab, fills=int(m.sum()), mean_usd=float(x.mean()), share_up=float((x > 0).mean()), worst=float(x.min())))
    return pd.DataFrame(rows)


def main(v3dir, v2dir, out):
    os.makedirs(out, exist_ok=True)
    F3 = pd.read_csv(f"{v3dir}/fills.csv.gz", usecols=["sym", "k", "setting", "usd", "t_in", "depth", "how"])
    F3 = pd.concat([F3, ba.add_cap(pd.read_csv(f"{v3dir}/fills.csv.gz", usecols=["sym", "k", "setting", "usd", "t_in", "depth", "how", "sd", "rung"]), ba.wb.headline_id())[["sym", "k", "setting", "usd", "t_in", "depth", "how"]]], ignore_index=True)
    V2 = pd.read_csv(f"{v2dir}/fills.csv.gz", usecols=["sym", "k", "setting", "usd", "t_in", "d_sig", "how"])
    names = ba.settings_names()
    for tag, since in (("all", None), ("last-2-months", M2_START)):
        D = deep_counts(F3, V2, since)
        D["name"] = D["setting"].map(names)
        D.to_csv(f"{out}/deep-fills-vs-v2-and-base-{tag}.csv", index=False)
        print(tag)
        print(D.drop(columns=["name"]).to_string(), flush=True)
    B = bucket_table(F3, V2)
    B.to_csv(f"{out}/depth-buckets-pooled-description.csv", index=False)
    print(B[B["row"].isin(["v3 setting 3", "v3 setting 9", "v3 setting 5", "v2 headline (setting 4)", "v2 always-armed ladder A (setting 2)", "base (setting 0)"])].to_string(), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:4])
