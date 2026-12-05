#!/usr/bin/env python3
"""TK-874 gate of the feature columns: h1 / h2 / l685_* of the engine candidate tables (`ftab_<w>.csv` of run_cells.sh) against the executor's `feat436.csv` on the 436 traded candidates.

  python3 gate_h.py <batch root> <feat436.csv>          (srv; venv python with pandas)

Match = (sym, abs signal ms) where abs = T0 of the window + sig_ms. Reports: matched rows, max relative difference of l685_n / l685_qv on the rows with src = tick (exact tape), the sets of
the static cells (H1 = natr30 <= 3 and l685_n >= 1.25; H2 = l685_qv >= 1.0) from the table against feat436, the rows with src = rest (14 F trades: 1 minute klines, rounded) are listed.
"""
import datetime as dt
import sys

import numpy as np
import pandas as pd

T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01",
      "n1": "2026-10-25", "fwd": "2026-11-05"}


def main(root, feat):
    rows = []
    for w, d in T0.items():
        try:
            f = pd.read_csv(f"{root}/ftab_{w}.csv")
        except FileNotFoundError:
            continue
        base = int(dt.datetime.strptime(d, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        f["abs"] = base + f["sig_ms"]
        f["w"] = w
        rows.append(f)
    ft = pd.concat(rows).drop_duplicates(["sym", "abs"])
    e = pd.read_csv(feat)
    m = e.merge(ft, left_on=["sym", "sig"], right_on=["sym", "abs"], how="left", suffixes=("", "_t"))
    got = m["w"].notna()
    print(f"traded {len(e)}, matched to a table row {int(got.sum())}, unmatched {int((~got).sum())}")
    tk = m[got & (m["src"] == "tick")]
    for a, b in (("l685_n", "l685_n_t"), ("l685_qv", "l685_qv_t")):
        ok = tk[b].notna()
        d = ((tk[a] - tk[b]).abs() / tk[a].abs()).where(ok)
        print(f"{a}: rows src=tick {len(tk)}, column defined {int(ok.sum())}, max rel diff {d.max():.3e}")
    nat = (m["natr30_t"].fillna(m["natr30"]) if "natr30_t" in m else m["natr30"])
    for name, mine, ref in (("h1", m["h1"], (m["natr30"] <= 3) & (m["l685_n"] >= 1.25)), ("h2", m["h2"], (m["natr30"] <= 3) & (m["l685_qv"] >= 1.0))):
        ok = got & mine.notna()
        a = set(m.index[ok & (mine == 1)])
        b = set(m.index[ref.fillna(False)])
        print(f"{name}: table sets {len(a)} of traded, executor static set {len(b)}, only table {sorted(a - b)}, only executor {sorted(b - a)}")
        for i in sorted((a ^ b)):
            r = m.loc[i]
            print(f"    i {int(r['i'])} {r['sym']} src {r['src']} natr30 {r['natr30']:.4f} l685_n {r['l685_n']:.4f} / {r.get('l685_n_t', np.nan):.4f} l685_qv {r['l685_qv']:.4f} / {r.get('l685_qv_t', np.nan):.4f}")
    rest = m[m["src"] == "rest"]
    print("src=rest rows (14 F trades expected):", len(rest), "table l685_n diff:", [(r["sym"], round(r["l685_n"], 3), None if pd.isna(r.get("l685_n_t")) else round(r["l685_n_t"], 3)) for _, r in rest.iterrows()])
    print("candidates in tables:", len(ft), "h1 = 1:", int((ft["h1"] == 1).sum()), "h2 = 1:", int((ft["h2"] == 1).sum()), "h1 empty:", int(ft["h1"].isna().sum()), "natr30 empty:", int(ft["natr30"].isna().sum()))


if __name__ == "__main__":
    main(*sys.argv[1:3])
