"""TK-965 stage 2 gate: own Rust GBM vs LightGBM scratch (tk965_fit_ref.py) on one build dir.
Usage: python tk965_gate_gbm.py <build dir> <lightgbm out> <rust out> <models> [max_refits]
Per model and arm (real / placebo): s/refit both, Spearman Rust vs LightGBM per refit interval (median, min), prequential MSE
(prediction vs the realised clipped R of the interval's decisions) Rust / LightGBM, completeness count (assert)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402


def read_prd(p):
    b = open(p, "rb").read()
    n, nm = (int(x) for x in np.frombuffer(b[4:20], "<u8"))
    return np.frombuffer(b, "<f4", n * nm, 20).reshape(nm, n)


def rank(x):
    return np.argsort(np.argsort(x, kind="stable"), kind="stable").astype(float)


def read_fits(p):
    out = {}
    for ln in open(p).read().splitlines()[1:]:
        f = ln.split(",")
        out.setdefault(int(f[0]), []).append([float(x) for x in f[1:]])
    return {k: np.array(v) for k, v in out.items()}


def main():
    d, lo, ro, ms = sys.argv[1:5]
    first = int(sys.argv[5]) if len(sys.argv) > 5 else 10**9
    _, lab = F.read_lab(d)
    Pl, Pr = read_prd(os.path.join(lo, "preds.bin")), read_prd(os.path.join(ro, "preds.bin"))
    Ql, Qr = read_prd(os.path.join(lo, "preds_placebo.bin")), read_prd(os.path.join(ro, "preds_placebo.bin"))
    Fl, Fr = read_fits(os.path.join(lo, "fits.csv")), read_fits(os.path.join(ro, "fits.csv"))
    allrho, allratio = [], []
    for k in [int(x) for x in ms.split(",")]:
        net, r, _, _ = lab[k]
        ok = np.isfinite(net) & np.isfinite(r) & (r > 0)
        y = np.clip(np.where(ok, net / np.where(ok, r, 1.0), 0.0), -3, 3)
        fl, fr = Fl[k][:first], Fr[k][:first]
        assert (fl[:, 3] == fr[:, 3]).all() and (fl[:, 4] == fr[:, 4]).all(), "different schedules"
        a0 = int(fl[0, 3])
        print(f"model {k}: refits {len(fl)}")
        for arm, L, R, ci in (("real", Pl[k], Pr[k], 5), ("placebo", Ql[k], Qr[k], 6)):
            rho, el, er, cnt = [], 0.0, 0.0, 0
            for row in fl:
                a, b = int(row[3]), int(row[4])
                if b - a >= 20:
                    rho.append(np.corrcoef(rank(L[a:b]), rank(R[a:b]))[0, 1])
                m = ok[a:b]
                el += float(((L[a:b][m] - y[a:b][m]) ** 2).sum())
                er += float(((R[a:b][m] - y[a:b][m]) ** 2).sum())
                cnt += int(m.sum())
            ae = int(fl[-1, 4])
            comp = int(np.isfinite(L[a0:ae]).sum()), int(np.isfinite(R[a0:ae]).sum()), ae - a0
            assert comp[0] == comp[1] == comp[2], f"incomplete {comp}"
            print(f"  {arm}: s/refit lgbm {fl[:, ci].mean():.3f} rust {fr[:, ci].mean():.3f} (x{fl[:, ci].sum() / fr[:, ci].sum():.1f}); "
                  f"Spearman median {np.median(rho):.4f} min {np.min(rho):.4f} (n {len(rho)}); MSE lgbm {el / cnt:.5f} rust {er / cnt:.5f} "
                  f"ratio {er / el:.4f}; complete lgbm/rust/expected {comp}")
            allrho += rho
            allratio.append(er / el)
    print(f"ALL: Spearman median {np.median(allrho):.4f} min {np.min(allrho):.4f}; MSE ratio max {max(allratio):.4f}")


if __name__ == "__main__":
    main()
