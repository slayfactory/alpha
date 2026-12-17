#!/usr/bin/env python3
"""TK-1125 H7: the per-coin tables of `wick_h7.py` - base vs v2 vs v2r (v2 recounted under the H7 size rule) vs H7, fills and $, for 14.10-13.11.2026 and for 14.09-13.11.2026 (entries, UTC). Per coin only: no pooled sum, no average.
Columns (per period): base = setting 0 of the v3 kb; v2 = the v2 headline as stored (500 $ every fill); v2r = the same fills, each counted min(500, 10 % x P) $ (a fill under 50 $ not counted); h7 = the SIZED order (S before the touch from the coin's earlier through-prints, counted min(S, 10 % x P));
$ = net bps x counted size / 1e4. `fills` = fills that count; `*_cut` = v2 fills that do not count; `size_med` = the coin's median counted size; `P_med` = the coin's median notional printed at or through the limit within 1 s of the touch (all its v2 fills).
`a25` columns = the same two rules at a 25 % share (sensitivity, not a second headline). Usage: python wick_h7_agg.py <h7 out dir> <kb out dir> <v3 kb dir>"""
import os
import sys

import numpy as np
import pandas as pd

HEAD, BASE = 3, 0
PERIODS = {"last-month": ("2026-10-14", "2026-11-13"), "last-2-months": ("2026-09-14", "2026-11-13")}
POS = 500.0


def ms(d, end=False):
    t = pd.Timestamp(d, tz="UTC")
    return float(t.value // 10**6 + (86_400_000 - 1 if end else 0))


def rows_of(d, col):
    """Fills of `d` counted under the size column `col` -> DataFrame (sym, t_in, usd, size)."""
    c = d[d[col] > 0]
    return pd.DataFrame({"sym": c.sym, "t_in": c.t_in, "usd": c.net * c[col] / 1e4, "size": c[col]})


def table(d, base, v2, per):
    a, b = PERIODS[per]
    lo, hi = ms(a), ms(b, True)
    inp = lambda x: x[(x.t_in >= lo) & (x.t_in <= hi)]
    d = inp(d)
    parts = []
    for name, x in (("base", inp(base)), ("v2", inp(v2))):
        g = x.groupby("sym")["usd"]
        parts.append(pd.DataFrame({f"{name}_fills": g.size(), f"{name}_usd": g.sum(), f"{name}_worst": g.min()}))
    for tag in ("a10", "a25"):
        for name in ("v2r", "h7"):
            r = rows_of(d, f"{name}_{tag}")
            g = r.groupby("sym")
            p = pd.DataFrame({f"{name}_{tag}_fills": g.size(), f"{name}_{tag}_usd": g["usd"].sum(), f"{name}_{tag}_worst": g["usd"].min(), f"{name}_{tag}_size_med": g["size"].median()})
            p[f"{name}_{tag}_cut"] = d.groupby("sym").size().reindex(p.index).fillna(0) - p[f"{name}_{tag}_fills"]
            parts.append(p)
    parts.append(pd.DataFrame({"P_med": d.groupby("sym")["P"].median(), "v2_touches": d.groupby("sym").size()}))
    out = pd.concat(parts, axis=1)
    for tag in ("a10", "a25"):                                                      # a coin with no counted fill: 0 fills, 0 $ (cut = all its v2 fills)
        for name in ("v2r", "h7"):
            out[f"{name}_{tag}_cut"] = out[f"{name}_{tag}_cut"].fillna(out["v2_touches"])
    out = out.fillna({c: 0 for c in out.columns if c not in ("P_med",) and not c.endswith("size_med")})
    out["h7_vs_v2r"] = out["h7_a10_usd"] - out["v2r_a10_usd"]
    out["h7_vs_v2"] = out["h7_a10_usd"] - out["v2_usd"]
    out["v2r_vs_v2"] = out["v2r_a10_usd"] - out["v2_usd"]
    return out.reset_index().rename(columns={"sym": "coin"}).sort_values("h7_vs_v2r", ascending=False)


def main(argv):
    outd, kbout, v3kb = argv[:3]
    os.makedirs(kbout, exist_ok=True)
    d = pd.read_csv(f"{outd}/h7-fills.csv.gz", float_precision="round_trip")
    st = pd.read_csv(f"{v3kb}/fills.csv.gz", usecols=["coin", "sym", "setting", "t_in", "usd", "net", "sd", "rung"])
    base, v2 = st[st.setting == BASE], st[st.setting == HEAD]
    # reconcile: the fills of this run are the stored v2 headline fills, and v2 $ recomputed = stored
    chk = d.merge(v2[["coin", "t_in", "sd", "rung", "usd", "net"]], on=["coin", "t_in", "sd", "rung"], how="outer", suffixes=("", "_st"), indicator=True)
    rec = dict(v2_fills_stored=len(v2), fills_in_run=len(d), unmatched=int((chk["_merge"] != "both").sum()), max_abs_net_diff_bps=float((chk.net - chk.net_st).abs().max()), coins=int(d.sym.nunique()))
    pd.DataFrame([rec]).to_csv(f"{kbout}/reconcile.csv", index=False)
    print(rec, flush=True)
    d["v2_usd"] = d.net * POS / 1e4
    tabs = {per: table(d, base, v2, per) for per in PERIODS}
    for per, t in tabs.items():
        t.to_csv(f"{kbout}/per-coin-{per}.csv", index=False)
    with open(f"{kbout}/tables.md", "w", encoding="utf-8") as fh:
        for per, t in tabs.items():
            a, b = PERIODS[per]
            fh.write(f"### {per} ({a} .. {b}, entries UTC), share 10 % - per coin, no pooled sum\n\n")
            cols = ["coin", "base_fills", "base_usd", "v2_fills", "v2_usd", "v2r_a10_fills", "v2r_a10_usd", "h7_a10_fills", "h7_a10_usd", "h7_a10_size_med", "P_med", "h7_vs_v2r"]
            fh.write("| " + " | ".join(cols) + " |\n|" + "---|" * len(cols) + "\n")
            for _, r in t.iterrows():
                fh.write("| " + " | ".join([str(r["coin"])] + [(f"{r[c]:.0f}" if c.endswith("fills") or c in ("h7_a10_size_med", "P_med") else f"{r[c]:+.0f}") if pd.notna(r[c]) else "-" for c in cols[1:]]) + " |\n")
            fh.write("\n")
    print("agg done: fills", len(d), "coins", d.sym.nunique(), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
