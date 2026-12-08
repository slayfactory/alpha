"""TK-965: merge shard prediction files into <dir>/preds.bin (PRD1, all slots, NaN for unused) and assert completeness.
Usage: python tk965_merge.py <build dir> <shard out dir> [<shard out dir> ...]   (each shard dir has preds.bin + fits.csv + shard models in shardN.txt)
A model is complete when every decision after its first fit time has a finite prediction and none is finite before it."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402


def read_prd(p):
    b = np.memmap(p, mode="r")
    assert bytes(b[:4]) == b"PRD1"
    n, nm = (int(x) for x in np.frombuffer(b[4:20], "<u8"))
    return np.frombuffer(b, "<f4", n * nm, 20).reshape(nm, n)


d, shards = sys.argv[1], sys.argv[2:]
ms = [int(x) for x in open(os.path.join(d, "models.txt")).read().split(",")]
first = {}
P = None
for s in shards:
    A = read_prd(os.path.join(s, "preds.bin"))
    if P is None:
        P = np.full(A.shape, np.nan, np.float32)
    for ln in open(os.path.join(s, "fits.csv")).read().splitlines()[1:]:
        f = ln.split(",")
        if int(f[1]) == 0:
            first[int(f[0])] = int(f[4])
    for k in range(A.shape[0]):
        if np.isfinite(A[k]).any():
            assert not np.isfinite(P[k]).any(), f"model {k} present in two shards"
            P[k] = A[k]
assert set(first) == set(ms), f"models missing: {sorted(set(ms) - set(first))} extra: {sorted(set(first) - set(ms))}"
n = P.shape[1]
for k in ms:
    a0 = first[k]
    assert np.isfinite(P[k][a0:]).all() and not np.isfinite(P[k][:a0]).any(), f"model {k}: incomplete"
assert not any(np.isfinite(P[k]).any() for k in range(P.shape[0]) if k not in set(ms)), "unused slot filled"
F.write_prd(os.path.join(d, "preds.bin"), P)
print(f"merged {len(ms)} models x {n} decisions into {d}/preds.bin ({P.shape[0]} slots); all complete")
