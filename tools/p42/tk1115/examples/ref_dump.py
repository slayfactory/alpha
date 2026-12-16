"""A DUMP, not a feature (TK-1117 proof v4b): writes the rows the engine hands over, with the realised net of each (`ref_net` of `xtable.bin`, the same lookup as `planted_corr.py`), to `PLANT_LOG_DIR/ref_dump.jsonl`,
so the intra-day correlation of the net can be measured on exactly the population the day-wide noise features see (`family_v4b_stats.py`). The value it returns is a seeded random number per signal (a harmless column
in the family `calib-rd`, never pooled with the noise). Per window the record with the most rows is the one the stats keep (a window may be handed over cut)."""
import json
import os
import zlib

import numpy as np

NAME = "ref_dump"
SEED = 4242
SCALE = {NAME: 1000000}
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
    log_dir = os.environ.get("PLANT_LOG_DIR")
    if log_dir:
        rec = {"name": NAME, "window": w.window, "rows": int(w.n), "ms": [int(x) for x in w.sig_epoch_ms], "day": [int(x) // 86400000 for x in w.sig_epoch_ms], "sym": [str(s) for s in w.sym],
               "ref": [float(r) if np.isfinite(r) else None for r in ref]}
        with open(os.path.join(log_dir, NAME + ".jsonl"), "a", encoding="utf-8") as fh:
            fh.write(json.dumps(rec) + "\n")
    rng = np.random.default_rng([SEED, zlib.crc32(w.window.encode())])
    return {NAME: rng.random(w.n)}
