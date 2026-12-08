"""TK-965 speed gate: warm (continue boosting) vs scratch predictions of the same models on one build dir.
Usage: python tk965_gate.py <build dir> <scratch out> <warm out> <models> [first_refits]
Per model and arm (real / placebo): s/refit, Spearman warm vs scratch per refit interval (median, min), prequential MSE
(prediction vs the realised clipped R of the decisions of the interval) warm / scratch, completeness count."""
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
    d, so, wo, ms = sys.argv[1:5]
    first = int(sys.argv[5]) if len(sys.argv) > 5 else 10**9
    _, lab = F.read_lab(d)
    Ps, Pw = read_prd(os.path.join(so, "preds.bin")), read_prd(os.path.join(wo, "preds.bin"))
    Qs, Qw = read_prd(os.path.join(so, "preds_placebo.bin")), read_prd(os.path.join(wo, "preds_placebo.bin"))
    Fs, Fw = read_fits(os.path.join(so, "fits.csv")), read_fits(os.path.join(wo, "fits.csv"))
    for k in [int(x) for x in ms.split(",")]:
        net, r, _, _ = lab[k]
        ok = np.isfinite(net) & np.isfinite(r) & (r > 0)
        y = np.clip(np.where(ok, net / np.where(ok, r, 1.0), 0.0), -3, 3)
        fs, fw = Fs[k][:first], Fw[k][:first]
        assert (fs[:, 3] == fw[:, 3]).all()
        a0 = int(fs[0, 3])
        print(f"model {k}: refits {len(fs)}, rows last {int(fs[-1, 2])}")
        for arm, S, W, ci in (("real", Ps[k], Pw[k], 5), ("placebo", Qs[k], Qw[k], 6)):
            rho, es, ew, cnt = [], 0.0, 0.0, 0
            for row in fs:
                a, b = int(row[3]), int(row[4])
                if b - a >= 20:
                    rho.append(np.corrcoef(rank(S[a:b]), rank(W[a:b]))[0, 1])
                m = ok[a:b]
                es += float(((S[a:b][m] - y[a:b][m]) ** 2).sum())
                ew += float(((W[a:b][m] - y[a:b][m]) ** 2).sum())
                cnt += int(m.sum())
            ae = int(fs[-1, 4])
            comp = int(np.isfinite(S[a0:ae]).sum()), int(np.isfinite(W[a0:ae]).sum()), ae - a0
            print(f"  {arm}: s/refit scratch {fs[:, ci].mean():.3f} warm {fw[:, ci].mean():.3f} (x{fs[:, ci].sum() / fw[:, ci].sum():.1f}); "
                  f"Spearman median {np.median(rho):.3f} min {np.min(rho):.3f} (n {len(rho)}); MSE scratch {es / cnt:.5f} warm {ew / cnt:.5f} "
                  f"ratio {ew / es:.4f}; complete scr/warm/expected {comp}")
        print(f"  total sec real scratch {fs[:, 5].sum():.0f} warm {fw[:, 5].sum():.0f}; placebo {fs[:, 6].sum():.0f} / {fw[:, 6].sum():.0f}")


if __name__ == "__main__":
    main()
