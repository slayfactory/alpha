#!/usr/bin/env python3
"""TK-845: the Rust feature outputs of feat_m02.sh joined into table feat_m02 of tk845.sqlite, one row per candidate row (row_id of cand_m02).
f12.csv and all.csv are in (sym, level, sig_ms) order (all.csv row j = f12 row j) -> joined by that key; tcount / tsize / tox are in eps-key order (same sym, sig_ms, checked).
  python3 feat_to_db.py /data/p42-tk845"""
import sqlite3, sys
import pandas as pd
R = sys.argv[1]; F = f"{R}/feat"
db = sqlite3.connect(f"{R}/tk845.sqlite")
f12 = pd.read_csv(f"{F}/f12.csv"); al = pd.read_csv(f"{F}/all.csv"); key = pd.read_csv(f"{F}/eps-key.csv")
assert len(f12) == len(al) == len(key) and (al.ep_id.str[1:].astype(int).values == range(len(al))).all()
f = pd.concat([f12.reset_index(drop=True), al.drop(columns=["ep_id"]).reset_index(drop=True)], axis=1)
assert not f.columns.duplicated().any()
ids = pd.read_sql("select row_id, sym, level, sig_ms from cand_m02", db)
f = f.merge(ids, on=["sym", "level", "sig_ms"], how="left")
assert f.row_id.notna().all() and f.row_id.is_unique and len(f) == len(ids)
f = f.drop(columns=["ep_id", "ep_no"])  # ep_no = rank of the row inside the coin table (not a feature), ep_id built from it
for name, pre in (("tcount", "tc_"), ("tsize", "ts_"), ("tox", "tx_")):
    d = pd.read_csv(f"{F}/{name}.csv")
    assert len(d) == len(key) and (d.sym.values == key.sym.values).all() and (d.sig_ms.values == key.sig_ms.values).all()
    d = d.drop(columns=["sym", "sig_ms"]).add_prefix(pre); d["row_id"] = key.row_id.values
    f = f.merge(d, on="row_id", how="left")
f = f.sort_values("row_id").reset_index(drop=True)
f.to_sql("feat_m02", db, if_exists="replace", index=False)
db.execute("create unique index if not exists ix_feat_m02 on feat_m02(row_id)"); db.commit()
print(len(f), f.shape[1], "tick_ok false:", int((~f.tick_ok.astype(bool)).sum()))
