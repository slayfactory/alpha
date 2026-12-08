"""TK-965 pipeline check 2 (planted signal): copy <src> to <dst> with ONE market label replaced, on its usable rows, by
2 x feature <j> + noise (sd = std of the feature). Close times, censoring and every other label are kept. The same fit /
predict / score pipeline (tk965_mfit.py --extra <label>:0.5 --tag plant, then tk965_msanity.py <dst> plant) must then beat
its placebo twin widely.
Usage: python tk965_mplant.py <src dir> <dst dir> [label=U_5m] [feature=5] [seed=965]"""
import os
import shutil
import struct
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402
import tk965_mfit as M  # noqa: E402


def main():
    src, dst = sys.argv[1], sys.argv[2]
    label = sys.argv[3] if len(sys.argv) > 3 else "U_5m"
    j = int(sys.argv[4]) if len(sys.argv) > 4 else 5
    seed = int(sys.argv[5]) if len(sys.argv) > 5 else 965
    os.makedirs(dst, exist_ok=True)
    shutil.copy(os.path.join(src, "decisions.bin"), os.path.join(dst, "decisions.bin"))
    t, et, sg, X = F.read_dec(src)
    n, close, val, flags = M.read_mlab(src)
    li = M.ML_NAMES.index(label)
    f = np.nan_to_num(X[:, j].astype(np.float64), nan=0.0)
    rng = np.random.default_rng(seed)
    new = val.copy()
    ok = close[li] != M.I64MAX
    new[li, ok] = (2.0 * f[ok] + rng.normal(0.0, f[ok].std(), ok.sum())).astype(np.float32)
    with open(os.path.join(dst, "mlabels.bin"), "wb") as o:
        o.write(b"MLB1" + struct.pack("<I", 0) + struct.pack("<QQ", n, len(M.ML_NAMES)))
        o.write(np.ascontiguousarray(close, "<i8").tobytes())
        o.write(np.ascontiguousarray(new, "<f4").tobytes())
        o.write(np.ascontiguousarray(flags, "u1").tobytes())
    r = np.corrcoef(new[li, ok], f[ok])[0, 1]
    print(f"planted {label} = 2 x feature {j} + N(0, {f[ok].std():.4f}) on {int(ok.sum())} rows; corr {r:.3f}")


if __name__ == "__main__":
    sys.exit(main())
