"""TK-965: split fight/models.txt between machines by measured per-model cost (cost ~ closed labels: refits are clock-limited at ~173,
rows per refit grow with the labels), longest first inside a shard.
Usage: python tk965_shard.py <build dir> <share0>:<share1>  -> <dir>/shard0.txt, shard1.txt (comma lists), prints the cost split."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402

d, sh = sys.argv[1], [float(x) for x in sys.argv[2].split(":")]
_, lab = F.read_lab(d)
ms = [int(x) for x in open(os.path.join(d, "models.txt")).read().split(",")]
w = {k: int((np.isfinite(lab[k][0]) & np.isfinite(lab[k][1]) & (lab[k][1] > 0)).sum()) for k in ms}
cap = [x / sum(sh) * sum(w.values()) for x in sh]
load, out = [0.0] * len(sh), [[] for _ in sh]
for k in sorted(ms, key=lambda k: -w[k]):  # LPT against the target shares
    i = min(range(len(sh)), key=lambda i: load[i] / cap[i])
    out[i].append(k)
    load[i] += w[k]
for i, o in enumerate(out):
    open(os.path.join(d, f"shard{i}.txt"), "w").write(",".join(str(k) for k in o))
    print(f"shard{i}: {len(o)} models, cost share {load[i] / sum(w.values()):.3f}")
