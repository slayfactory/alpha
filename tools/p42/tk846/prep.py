#!/usr/bin/env python3
"""TK-846 (PS-1142 step 6, PS-1143): the exact feature list X and the compact fit cache from the TK-845 tables (read-only).
Rule of PS-1143: X = every column of the feature table f_<w> except the identifier / meta columns (univ side sym level sig_ms day half row_id tick_ok) and the
dropped ones (already absent from f_<w>), plus the part-1 item 10 columns of the label table: the signal minute of the hour, the sens.window value (wait_min),
the sens pass flags and base_pass. NEVER in X: every y_* column, no_fill, kind*, rej_why, end, first_bar, born, owned, warm, win, exit_ms_xp0, level_px_e8, pass_zone (constant 1).
  /opt/venv/bin/python prep.py     -> /data/p42-tk846/{xlist.txt, xlist.sha256, X.npy, meta.pkl, prep.json}
"""
import hashlib, json, sqlite3, sys, time
import numpy as np, pandas as pd

SRC = "/data/p42-tk845/tk845.sqlite"
OUT = "/data/p42-tk846"
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25"}
META = ["univ", "side", "sym", "level", "sig_ms", "day", "half", "row_id", "tick_ok"]
CEXTRA = ["sig_min_hour", "wait_min", "pass_live", "pass_turn", "pass_window", "base_pass"]
t0 = time.time()
db = sqlite3.connect(f"file:{SRC}?mode=ro", uri=True)
fcols = [r[1] for r in db.execute("pragma table_info(f_m02)")]
for w in T0:
    assert [r[1] for r in db.execute(f"pragma table_info(f_{w})")] == fcols, w
xf = [c for c in fcols if c not in META]
X_NAMES = xf + CEXTRA
assert len(fcols) == 108 and len(xf) == 99 and len(X_NAMES) == 105
open(f"{OUT}/xlist.txt", "w").write("\n".join(X_NAMES) + "\n")
sha = hashlib.sha256(open(f"{OUT}/xlist.txt", "rb").read()).hexdigest()
open(f"{OUT}/xlist.sha256", "w").write(sha + "  xlist.txt\n")
cc = "row_id, sym, level, sig_ms, sig_day, dist_e8, no_fill, y_usd, y_stop, y_exit_ms, kind, y_usd_xp0, y_stop_xp0, exit_ms_xp0, kind_xp0, " + ", ".join(CEXTRA)
metas, xs = [], []
for w, t in T0.items():
    c = pd.read_sql(f"select {cc} from c_{w} order by row_id", db)
    f = pd.read_sql(f"select row_id, sym as fsym, level as flevel, sig_ms as fsig, {', '.join(xf)} from f_{w} order by row_id", db)
    assert len(c) == len(f) and (c.row_id.values == f.row_id.values).all(), w
    assert (c.sym.values == f.fsym.values).all() and (c.level.values == f.flevel.values).all() and (c.sig_ms.values == f.fsig.values).all(), w
    off = int(pd.Timestamp(t).value // 10**6)
    m = pd.DataFrame({"win": w, "sym": c.sym, "level": c.level, "sig_ms": c.sig_ms, "sig_abs": c.sig_ms.astype("int64") + off, "day": c.sig_day, "dist_e8": c.dist_e8,
                      "no_fill": c.no_fill, "y": c.y_usd, "y_stop": c.y_stop, "exit_abs": c.y_exit_ms + off, "kind": c.kind, "y0": c.y_usd_xp0, "ys0": c.y_stop_xp0,
                      "base_pass": c.base_pass, "sig_min_hour": c.sig_min_hour, "off": off})
    xs.append(np.concatenate([f[xf].to_numpy(dtype=np.float32), c[CEXTRA].to_numpy(dtype=np.float32)], axis=1))
    metas.append(m)
    print(w, len(m), round(time.time() - t0), flush=True)
M = pd.concat(metas, ignore_index=True)
M["month"] = M.day.str.slice(0, 7)
X = np.concatenate(xs)
assert X.shape == (len(M), 105)
np.save(f"{OUT}/X.npy", X)
M.to_pickle(f"{OUT}/meta.pkl")
json.dump({"n_rows": int(len(M)), "n_x": len(X_NAMES), "sha256": sha, "seconds": round(time.time() - t0, 1), "months": M.groupby("month").size().to_dict()}, open(f"{OUT}/prep.json", "w"), indent=1)
print("done", len(M), sha)
