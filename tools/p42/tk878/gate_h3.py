#!/usr/bin/env python3
"""TK-878 gate of the h3 column (before the run, no P&L read): h3 / l685_n of the engine candidate tables (`ftab_<w>.csv` of run_cells.sh) against
(a) the TK-874 executor's `feat436.csv` on the 436 traded candidates (exact tape: max relative difference of l685_n; the static H3 set = l685_n >= 1.25 must equal the table's h3 = 1 set),
(b) the TK-874 tables `ftab_<w>.csv` (h1 / h2 / l685_n for NATR30 <= 3 only): l685_n of the same candidate must be identical, h1 must equal h3 AND natr30 <= 3.

  python3 gate_h3.py <batch root> <feat436.csv> <TK-874 batch root>          (srv; venv python with pandas)
"""
import datetime as dt
import sys

import numpy as np
import pandas as pd

T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01",
      "n1": "2026-10-25", "fwd": "2026-11-05"}


def load(root, hist_only):
    rows = []
    for w, d in T0.items():
        if hist_only and w == "fwd":
            continue
        try:
            f = pd.read_csv(f"{root}/ftab_{w}.csv")
        except FileNotFoundError:
            continue
        f["abs"] = int(dt.datetime.strptime(d, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000) + f["sig_ms"]
        f["w"] = w
        rows.append(f)
    return pd.concat(rows)


def main(root, feat, root874):
    ft = load(root, False)
    e = pd.read_csv(feat)
    m = e.merge(ft.drop_duplicates(["sym", "abs"]), left_on=["sym", "sig"], right_on=["sym", "abs"], how="left", suffixes=("", "_t"))
    got = m["w"].notna()
    print(f"traded {len(e)}, matched to a table row {int(got.sum())}, unmatched {int((~got).sum())}")
    tk = m[got & (m["src"] == "tick")]
    for a, b in (("l685_n", "l685_n_t"), ("l685_qv", "l685_qv_t")):
        ok = tk[b].notna()
        d = ((tk[a] - tk[b]).abs() / tk[a].abs()).where(ok)
        print(f"{a}: rows src=tick {len(tk)}, column defined {int(ok.sum())}, max rel diff {d.max():.3e}")
    ref = m["l685_n"] >= 1.25
    a = set(m.index[got & (m["h3"] == 1)])
    b = set(m.index[ref & (m["src"] == "tick")])
    a_t = {i for i in a if m.loc[i, "src"] == "tick"}
    print(f"h3: table set among traded {len(a)} (src=tick {len(a_t)}), executor static set (src=tick) {len(b)}, only table {sorted(a_t - b)}, only executor {sorted(b - a_t)}")
    for i in sorted(a_t ^ b):
        r = m.loc[i]
        print(f"    i {int(r['i'])} {r['sym']} natr30 {r['natr30']:.4f} l685_n {r['l685_n']:.6f} / {r.get('l685_n_t', np.nan):.6f}")
    rest = m[m["src"] == "rest"]
    print("src=rest rows (forward trades, 1-minute klines):", len(rest), [(r["sym"], round(r["l685_n"], 3), None if pd.isna(r.get("l685_n_t")) else round(r["l685_n_t"], 3), r.get("h3_t", None) if "h3_t" in r else r.get("h3")) for _, r in rest.iterrows()][:20])
    print("candidates in tables:", len(ft), "h3 = 1:", int((ft["h3"] == 1).sum()), "h3 empty:", int(ft["h3"].isna().sum()), "natr30 empty:", int(ft["natr30"].isna().sum()))
    # (b) TK-874 tables
    o = load(root874, False)
    j = ft.merge(o[["sym", "abs", "l685_n", "n60", "nc24", "h1"]], on=["sym", "abs"], how="inner", suffixes=("", "_874"))
    has = j["l685_n_874"].notna()
    d = ((j["l685_n"] - j["l685_n_874"]).abs() / j["l685_n_874"].abs()).where(has)
    print(f"vs TK-874 tables: joined {len(j)}, l685_n defined there {int(has.sum())}, max rel diff {d.max():.3e}; n60 equal {bool((j.loc[has, 'n60'] == j.loc[has, 'n60_874']).all())}, nc24 equal {bool((j.loc[has, 'nc24'] == j.loc[has, 'nc24_874']).all())}")
    h1x = ((j["h3"] == 1) & (j["natr30"] <= 3)).astype(int)
    h1ok = j["h1"].notna()
    print(f"h1 (TK-874) == h3 AND natr30 <= 3: mismatches {int((h1x[h1ok] != j.loc[h1ok, 'h1']).sum())} of {int(h1ok.sum())}")


if __name__ == "__main__":
    main(*sys.argv[1:4])
