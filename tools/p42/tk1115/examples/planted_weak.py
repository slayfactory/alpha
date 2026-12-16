"""A WEAK PLANTED SIGNAL for the power check of the family null (TK-1117 proof v3; the strong one is `planted_leak.py`) — a leak by construction, never a feature: the value is the realised net of the signal
under the table's base exit config (`ref_net` of `xtable.bin`, known only after the trade) plus noise of sd(net) * sqrt(1 / 0.05^2 - 1) (`MULT`, about 19.97), so corr(value, net) = 0.05 in the population.
The prefix probe cannot see it (a row's value does not depend on other rows; the data come from a file outside the signal arrays). The family p of this feature is power against a weak signal."""
import json
import os
import zlib

import numpy as np

SEED = 98
CORR = 0.05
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
    return {"planted_weak": ref + sd * MULT * rng.standard_normal(w.n)}
