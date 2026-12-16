"""A PLANTED SIGNAL of a chosen strength, for the power curve of the family null (TK-1117 proof v4; `planted_weak.py` is the same construction at corr 0.05 with one fixed seed, `planted_leak.py` the strong one).
A TEMPLATE: `family_calib.sh PLANTS="<corr>:<seed> ..."` copies it with `__NAME__` (the column), `__CORR__` and `__SEED__` filled in, so every planted feature has its own code hash and its own draw stream.

A leak by construction, never a feature: the value is the realised net of the signal under the table's base exit config (`ref_net` of `xtable.bin`, known only after the trade) plus noise of sd(net) * sqrt(1 / CORR^2 - 1),
so corr(value, net) = CORR in the population. The REALISED correlation of the rows the engine hands over is logged per window (`PLANT_LOG_DIR/<name>.jsonl`: rows handed over, n rows with a net, sums of x, y, xx, yy, xy over those) and the stats pool
it: a seed's realised corr differs from CORR by about 1 / sqrt(n). The prefix probe cannot see the leak (a row's value does not depend on other rows; the data come from a file outside the signal arrays)."""
import json
import os
import zlib

import numpy as np

NAME = "__NAME__"
SEED = __SEED__
CORR = __CORR__
MULT = (1.0 / CORR ** 2 - 1.0) ** 0.5  # noise sd in sd(net) units for corr(value, net) = CORR
BATCH = os.environ.get("PLANT_BATCH", "/data/tk1115/sets/u16/{w}/batch")
DT = np.dtype([("sig_ms", "<i8"), ("lp", "<i8"), ("utp", "<i8"), ("utr", "<i8"), ("ref_net", "<f8"), ("ref_exit_ms", "<i8"), ("level", "<u4"), ("lot_lo", "<u4"), ("kid", "<u4"), ("ent_day", "<i4"),
               ("sym", "<u2"), ("flags", "<u2"), ("kind", "u1"), ("pad", "u1", (3,))])
assert DT.itemsize == 72  # `table::SIG_BYTES`


def feature(w):
    d = BATCH.replace("{w}", w.window) + "/super"
    meta = json.load(open(d + "/xtable.json", encoding="utf-8"))
    ns = int(meta["n_sig"])
    raw = open(d + "/xtable.bin", "rb").read(24 + 72 * ns)
    sigs = np.frombuffer(raw, dtype=DT, count=ns, offset=24)
    syms = meta["syms"]
    ref_of = {(syms[int(s["sym"])], int(s["sig_ms"])): float(s["ref_net"]) for s in sigs}
    ref = np.array([ref_of.get((str(sy), int(t)), np.nan) for sy, t in zip(w.sym, w.sig_ms)])
    sd = float(np.nanstd(sigs["ref_net"])) or 1.0  # of the whole table, not of the rows handed over: a row's value must not change when later rows are cut away
    rng = np.random.default_rng([SEED, zlib.crc32(w.window.encode())])
    val = ref + sd * MULT * rng.standard_normal(w.n)
    log_dir = os.environ.get("PLANT_LOG_DIR")
    if log_dir:  # the realised correlation: sums per window (the same window may be handed over cut, the stats keep the largest n)
        m = np.isfinite(ref) & np.isfinite(val)
        x, y = val[m], ref[m]
        rec = {"name": NAME, "window": w.window, "rows": int(w.n), "n": int(m.sum()), "sx": float(x.sum()), "sy": float(y.sum()), "sxx": float((x * x).sum()), "syy": float((y * y).sum()), "sxy": float((x * y).sum())}
        with open(os.path.join(log_dir, NAME + ".jsonl"), "a", encoding="utf-8") as fh:
            fh.write(json.dumps(rec) + "\n")
    return {NAME: val}
