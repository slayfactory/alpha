#!/usr/bin/env python3
"""TK-846 smoke helper (not a study step): fake random fold scores in /data/p42-tk846/fits_fake so that stage1 / engine / report can be dry-run before the real fits end."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fit as F
M = F.load()[1]
FD = "/data/p42-tk846/fits_fake"
os.makedirs(FD, exist_ok=True)
rng = np.random.default_rng(5)
for i in range(8):
    tr, va, te, chk = F.fold_rows(M, i)
    for v in ("real", "plant", "shuf"):
        for h in ("huber", "stop"):
            for s in range(1, 6):
                tag = f"{v}_{h}_f{i}_s{s}"
                np.savez(f"{FD}/{tag}.npz", val_idx=va, test_idx=te, val_score=rng.normal(size=(1, len(va))).astype(np.float32), test_score=rng.normal(size=(1, len(te))).astype(np.float32))
                json.dump({"tag": tag, "variant": v, "head": h, "fold": i, "test_month": F.TEST[i], "rows": {"train": len(tr), "val": len(va), "test": len(te)}, "base_pass_rows": {"train": 0, "val": 0, "test": 0},
                           "stops": {"train": 0, "val": 0, "train_base_pass": 0, "val_base_pass": 0}, "delta": 1.0, "purge_check": chk,
                           "fits": [{"seed": s, "trees": 100, "iterations_run": 150, "bound_flag": [], "seconds": 1.0, "best_val_loss": 1.0}]}, open(f"{FD}/{tag}.json", "w"))
print("fake fits written")
