"""TK-965 sanity table before any fit (coordinator / owner 08.12: «4 часа прогонов без проверки?»).
Stream: rows per kind, price / qty min and max over positive rows, zero / negative counts, exchange-time order breaks
(inside each hourly file, raw order; the engine sorts by T), receive − exchange lag. Build: decisions, label counts,
label (net / R, clipped ±3) by side — mean, share > 0, share at the clip — and the build log lines (crossed, late,
dropped rows). Optional second build dir (the void build) is shown next to it.
Usage (srv): python3 tk965_sanity.py <stream dir> <build dir> [<other build dir>] > sanity.md
"""
import os
import sys

import numpy as np
import zstandard

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402

KINDS = ["snap", "diff", "trade", "liq", "oi", "mark"]


def stream_table(d):
    acc = {k: dict(rows=0, px_min=np.inf, px_max=-np.inf, px0=0, pxneg=0, q_min=np.inf, q_max=-np.inf, q0=0, order=0)
           for k in range(6)}
    lag = []
    nf = 0
    for f in sorted(os.listdir(d)):
        if not f.endswith(".evc.zst"):
            continue
        nf += 1
        b = zstandard.ZstdDecompressor().decompress(open(os.path.join(d, f), "rb").read(), max_output_size=1 << 34)
        n = int(np.frombuffer(b[4:12], "<u8")[0])
        a = np.frombuffer(b[12:], "<i8").reshape(10, n)
        ts, ex, kind, px, q = a[0], a[1], a[2], a[4], a[5]
        for k in range(6):
            m = kind == k
            if not m.any():
                continue
            r = acc[k]
            p, qq, e = px[m], q[m], ex[m]
            r["rows"] += int(m.sum())
            pos = p[p > 0]
            if len(pos):
                r["px_min"] = min(r["px_min"], pos.min() / 1e8)
                r["px_max"] = max(r["px_max"], pos.max() / 1e8)
            r["px0"] += int((p == 0).sum())
            r["pxneg"] += int((p < 0).sum())
            qp = qq[qq > 0]
            if len(qp):
                r["q_min"] = min(r["q_min"], qp.min() / 1e8)
                r["q_max"] = max(r["q_max"], qp.max() / 1e8)
            r["q0"] += int((qq == 0).sum())
            r["order"] += int((np.diff(e) < 0).sum())
        t = kind == 2
        if t.any():
            lag.append(np.percentile((ts[t] - ex[t]) / 1e6, [50, 99]))
    out = [f"Stream `{d}`: {nf} hourly files.", "",
           "| kind | rows | price min | price max | price = 0 | price < 0 | qty min (> 0) | qty max | qty = 0 | T order breaks (raw) |",
           "|---|---|---|---|---|---|---|---|---|---|"]
    for k, r in acc.items():
        out.append(f"| {KINDS[k]} | {r['rows']:,} | {r['px_min']:.6g} | {r['px_max']:.6g} | {r['px0']:,} | {r['pxneg']:,} | "
                   f"{r['q_min']:.6g} | {r['q_max']:.6g} | {r['q0']:,} | {r['order']:,} |")
    if lag:
        lag = np.array(lag)
        out += ["", f"Trade receive − exchange lag, ms: hourly median of medians {np.median(lag[:, 0]):.0f}, max hourly p99 {lag[:, 1].max():.0f}."]
    out += ["", "Note: qty = 0 is normal for depth diffs (level removed) and mark rows (no qty); price = 0 is valid only for OI rows "
            "(value in aux). Trade rows with price or qty ≤ 0 are dropped by the engine and counted in the build log."]
    return out


def build_stats(d):
    F.init(d)
    t, X = F.G["t"], F.G["X"]
    s = dict(decisions=len(t), t_sorted=bool((np.diff(t) >= 0).all()), feat_nan=int(np.isnan(X).sum()),
             feat_inf=int(np.isinf(X).sum()))
    ms = [int(x) for x in open(os.path.join(d, "models.txt")).read().split(",")]
    for side, name in [(0, "long"), (1, "short")]:
        ys, closed = [], 0
        for k in ms:
            if k % 2 != side:
                continue
            net, r, last, _ = F.G["lab"][k]
            ok = np.isfinite(net) & np.isfinite(r) & (r > 0)
            closed += int(ok.sum())
            ys.append(np.clip(net[ok] / r[ok], -3, 3))
        y = np.concatenate(ys) if ys else np.array([])
        s[f"{name} labels"] = closed
        s[f"{name} mean label (R)"] = round(float(y.mean()), 4) if len(y) else np.nan
        s[f"{name} share > 0"] = round(float((y > 0).mean()), 4) if len(y) else np.nan
        s[f"{name} share at +3 R clip"] = round(float((y >= 3).mean()), 4) if len(y) else np.nan
        s[f"{name} share at −3 R clip"] = round(float((y <= -3).mean()), 4) if len(y) else np.nan
    log = open(os.path.join(d, "build.log")).read().splitlines()
    s["build log"] = " / ".join(x[:160] for x in log if x.startswith(("pass:", "fill bias skipped", "labels:")))
    return s


def main():
    out = ["# TK-965 sanity", ""] + stream_table(sys.argv[1]) + [""]
    dirs = sys.argv[2:]
    stats = [build_stats(d) for d in dirs]
    out += ["| build | " + " | ".join(f"`{d}`" for d in dirs) + " |", "|---|" + "---|" * len(dirs)]
    for k in stats[0]:
        out.append(f"| {k} | " + " | ".join(str(s.get(k, "")) for s in stats) + " |")
    print("\n".join(out))


if __name__ == "__main__":
    main()
