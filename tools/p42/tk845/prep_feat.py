#!/usr/bin/env python3
"""TK-845: inputs of the TK-671 Rust feature builders from the candidate table (m02): sigsx.csv (engine dump format, one row per candidate, sorted by sym, sig_ms, level),
eps-ts.csv (sym,sig_ms), eps-key.csv (row_id,sym,sig_ms,level_px_e8). Position i of every builder output = row i of eps-key.csv (as tools TK-671 `tk671_prep.py`).
  python3 prep_feat.py <candidate sigsx csv> <tk845.sqlite> <out dir> [table, default cand_m02]
"""
import os, sqlite3, sys
import pandas as pd
sg = pd.read_csv(sys.argv[1], keep_default_na=False)
db = sqlite3.connect(sys.argv[2])
tab = sys.argv[4] if len(sys.argv) > 4 else "cand_m02"
ids = pd.read_sql(f"select row_id, sym, level, sig_ms from {tab}", db)
sg = sg.sort_values(["sym", "sig_ms", "level"], kind="stable").reset_index(drop=True)
sg = sg.merge(ids, on=["sym", "level", "sig_ms"], how="left")
assert sg.row_id.notna().all() and len(sg) == len(ids), (len(sg), len(ids))
empty = sg["members"] == ""
sg["members"] = sg["members"].where(~empty, sg["first_bar"].astype("int64").astype(str) + ":" + sg["level_px_e8"].astype("int64").astype(str))
o = sys.argv[3]
os.makedirs(o, exist_ok=True)
sg[["sym", "level", "sig_ms", "dist_e8", "level_px_e8", "born", "end", "first_bar", "natr_e8", "members"]].to_csv(f"{o}/sigsx.csv", index=False)
sg[["sym", "sig_ms"]].to_csv(f"{o}/eps-ts.csv", index=False)
sg[["row_id", "sym", "sig_ms", "level_px_e8"]].to_csv(f"{o}/eps-key.csv", index=False)
print(len(sg), sg.sym.nunique())
