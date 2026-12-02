#!/usr/bin/env python3
"""TK-845 step 4: the Rust feature outputs of feat_all.sh joined into table f_<w> of tk845.sqlite, one row per candidate row (row_id of c_<w>).
f12.csv and flow.csv are in (sym, level, sig_ms) order (flow row j = f12 row j) -> joined by that key; tcount / tsize / tox are in eps-key order (same sym, sig_ms, checked).
Dropped columns (named in the card): emp_coin (look-ahead, gate c), ep_no / ep_id (row rank), n_sig_ep, last_sig_ms (constants of this route); the deriv family is not built (ruling 4).
Silence rule: for windows with days from 01.04.2026 only the column count, row count, NaN-free flags and the tick_ok count are printed.
  python3 feat_to_db_all.py [root] [windows ...]   -> root/featb/join.json"""
import json, sqlite3, sys, time
import pandas as pd

R = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk845"
WINS = sys.argv[2:] or ["m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1"]
DROP = ["ep_id", "ep_no", "emp_coin", "n_sig_ep", "last_sig_ms"]
DERIV = ["oi_c1", "oi_c4", "oi_c24", "loi_turn", "ls_tc", "ls_ts", "ls_a", "dls_tc", "dls_ts", "dls_a", "fund_last", "fund_chg24", "fund_int", "basis"]  # the `flow` output carries them (NaN before 17.06.2026): dropped for the whole study (ruling 4)
DROP = DROP + DERIV
db = sqlite3.connect(f"{R}/tk845.sqlite")
out = {}
for w in WINS:
    t = time.time(); F = f"{R}/featb/{w}"
    f12 = pd.read_csv(f"{F}/f12.csv"); fl = pd.read_csv(f"{F}/flow.csv"); key = pd.read_csv(f"{F}/eps-key.csv")
    assert len(f12) == len(fl) == len(key) and (fl.ep_id.str[1:].astype(int).values == range(len(fl))).all(), w
    f = pd.concat([f12.reset_index(drop=True), fl.drop(columns=["ep_id"]).reset_index(drop=True)], axis=1)
    assert not f.columns.duplicated().any()
    ids = pd.read_sql(f"select row_id, sym, level, sig_ms from c_{w}", db)
    f = f.merge(ids, on=["sym", "level", "sig_ms"], how="left")
    assert f.row_id.notna().all() and f.row_id.is_unique and len(f) == len(ids), w
    f = f.drop(columns=DROP)
    for name, pre in (("tcount", "tc_"), ("tsize", "ts_"), ("tox", "tx_")):
        d = pd.read_csv(f"{F}/{name}.csv")
        assert len(d) == len(key) and (d.sym.values == key.sym.values).all() and (d.sig_ms.values == key.sig_ms.values).all(), (w, name)
        d = d.drop(columns=["sym", "sig_ms"]).add_prefix(pre); d["row_id"] = key.row_id.values
        f = f.merge(d, on="row_id", how="left")
    f = f.sort_values("row_id").reset_index(drop=True)
    f.to_sql(f"f_{w}", db, if_exists="replace", index=False)
    db.execute(f"create unique index if not exists ix_f_{w} on f_{w}(row_id)"); db.commit()
    out[w] = {"rows": int(len(f)), "columns": int(f.shape[1]), "tick_ok_false": int((~f.tick_ok.astype(bool)).sum()), "seconds": round(time.time() - t, 1)}
    print(w, json.dumps(out[w]), flush=True)
json.dump(out, open(f"{R}/featb/join.json", "w"), indent=1)
