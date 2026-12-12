#!/usr/bin/env python3
"""TK-1028 pass (stage 2): one read of the tick path of every window, the first-passage vectors of every level (`fp_kernel.vectors`) + funding stamps of the engine's rows.

Objects: base = the 626 rows of the cell `x_e25_cn` (615 first-come + 11 not; the object of the map is the 615, the pool feeds the capacity read);
T0 = the month twin of TK-1026 (`collect.null_recs` re-used, seed 1026, same draw stream over the same 615 rows in the same order);
T2 = the local twin (same coin, random time in [ent - 72 h, ent - 25 h], 3 draws, seed 1028, 6 tries; the window ends >= 1 h before our entry).
Per base row also: the TK-1026 inclusive extremes (gate G0), `pre24` (the coin's move over the 24 h before the entry fill, A14), the wild flag (raw 24 h MAE >= 90 %, A4).

  srv: PYTHONPATH=/data/tk1028/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python fp_collect.py <out dir> [--smoke N]   (one process, systemd-run)
"""
import json
import os
import struct
import sys
import time

import numpy as np

import collect as C26                 # tools/p42/tk1026/collect.py (copied beside on srv): path, full, ext, null_recs, SEED
import fp_kernel as K

L, T = C26.L, C26.T
H1, H4, H24 = 3_600_000, C26.H4, C26.H24
M42 = "/data/bars/m42"
SEED2 = 1028
_fc: dict = {}


def frows(sym: str) -> np.ndarray:
    """the engine's funding rows (abs_min, rate_e8, mark_e8) of a coin: header + funding block of the merged store (format of tools/p42/bars42.py `read_store`)."""
    if sym not in _fc:
        p = f"{M42}/{sym}.m42"
        rows = np.zeros((0, 3), np.int64)
        if os.path.exists(p):
            with open(p, "rb") as f:
                head = f.read(12)
                assert head[:4] == b"M42\x01", p
                nd, nf = struct.unpack_from("<II", head, 4)
                f.seek(12 + 12 * nd)
                rows = np.frombuffer(f.read(24 * nf), "<i8").reshape(-1, 3).astype(np.int64)
        _fc[sym] = rows
    return _fc[sym]


def path_b(per, sym, a, b):
    """ticks of [a, b) with the exit-side flag: (t, p, flag, {day: file read OK})."""
    t, p, _v, bf, okd = C26.STORES[per].span(sym, a, b)
    return t, p, bf, okd


def window(vec_t, vec_p, vec_b, ent: int, e8: int, sym: str, full3) -> dict:
    """first-passage vectors + funding stamps of one window (prints strictly after the entry)."""
    v = K.vectors(vec_t, vec_p, vec_b, ent, e8)
    off, val, k = K.stamps(frows(sym), ent, e8)
    v.update(fund_off=off, fund_val=val, nst=np.array([k], np.int64), full=np.array(full3, np.int8), e8=np.array([e8], np.int64))
    return v


def base_row(r, per):
    a, e8, sym = r["ent"], r["ent_px"], r["sym"]
    t, p, bf, okd = path_b(per, sym, a, a + H24)
    full3 = (C26.full(okd, a, a + H1), C26.full(okd, a, a + H4), C26.full(okd, a, a + H24))
    x24, x4 = C26.ext(t, p, a, a + H24, e8), C26.ext(t, p, a, a + H4, e8)
    i0 = int(np.searchsorted(t, a, "right"))
    v = window(t[i0:], p[i0:], bf[i0:], a, e8, sym, full3)
    tp, pp, _ = C26.path(per, sym, a - H24, a - H24 + 600_000)
    pre24 = (e8 - int(pp[0])) / float(pp[0]) * 100.0 if len(tp) else float("nan")
    mae24 = (x24[0] - e8) / e8 * 100.0 if x24 else float("nan")
    meta = dict(sym=sym, per=per, mo=r["mo"], day=r["day"], ent=a, ext=r["ext"], e8=e8, kind=r["kind"], pnl=r["pnl"], fund_eng=r["fund"], fc=int(r["fc"]),
                w=r["w"], level=r["level"], sig=r["sig"], pre24=pre24, mae24=mae24, wild=int(mae24 >= 90.0), n_prints=int(len(t) - i0))
    for nm, x in (("h24", x24), ("h4", x4)):
        for k, key in enumerate(("pmax", "pmin", "tmax", "tmin", "pend")):
            meta[f"{nm}_{key}"] = x[k] if x else ""
    return v, meta


def twin_vec(t, p, bf, a, e_raw, sym):
    e8 = e_raw * 9999 // 10000                                        # 1 bp adverse entry slip (the base e8 holds it)
    return window(t[1:], p[1:], bf[1:], a, e8, sym, (1, 1, 1)), e8


def t0_draws(r, per, rng):
    """the TK-1026 draws (collect.null_recs as it is), the path of each accepted draw captured from its own `path` call."""
    cap = {}
    orig = C26.path

    def grab(per_, sym, a, b):
        t, p, bf, okd = path_b(per_, sym, a, b)
        cap[a] = (t, p, bf, okd)
        return t, p, okd

    C26.path = grab
    try:
        recs = C26.null_recs(r, per, rng)
    finally:
        C26.path = orig
    res = []
    for rec in recs:
        t, p, bf, _okd = cap[rec["a"]]
        v, e8 = twin_vec(t, p, bf, rec["a"], rec["e8"], r["sym"])
        res.append((v, dict(sym=r["sym"], per=per, mo=r["mo"], a=rec["a"], e8_raw=rec["e8"], e8=e8, draw=rec["draw"])))
    return res


def t2_draws(r, per, rng):
    """local twin: same coin, a uniform in [ent - 72 h, ent - 25 h], window [a, a + 24 h) complete, first print within 10 min."""
    res, skipped = [], 0
    for d in range(C26.DRAWS):
        done = False
        for _try in range(6):
            a = int(rng.integers(r["ent"] - 72 * 3_600_000, r["ent"] - 25 * 3_600_000))
            t, p, bf, okd = path_b(per, r["sym"], a, a + H24)
            if not C26.full(okd, a, a + H24) or len(t) == 0 or int(t[0]) - a > 600_000:
                continue
            v, e8 = twin_vec(t, p, bf, a, int(p[0]), r["sym"])
            res.append((v, dict(sym=r["sym"], per=per, mo=r["mo"], a=a, e8_raw=int(p[0]), e8=e8, draw=d)))
            done = True
            break
        skipped += 0 if done else 1
    return res, skipped


def main(out, smoke=0):
    os.makedirs(out, exist_ok=True)
    pool = [r for r in T.load_cell(C26.NEW, C26.BASE) if r["day"] <= L.LAST_DAY]
    per_of = lambda r: "2025" if r["mo"] < "2026" else "2026"
    fc = sorted([r for r in pool if r["fc"]], key=lambda r: (per_of(r), r["sym"], r["ent"]))
    rest = sorted([r for r in pool if not r["fc"]], key=lambda r: (per_of(r), r["sym"], r["ent"]))
    if smoke:
        fc, rest = fc[:smoke], rest[:2]
    print("pool", len(pool), "fc", len(fc), "rest", len(rest), flush=True)
    rng0, rng2 = np.random.default_rng(C26.SEED), np.random.default_rng(SEED2)
    B, Bm, W0, W0m, W2, W2m = [], [], [], [], [], []
    skip2 = 0
    t0 = time.time()
    for i, r in enumerate(fc + rest):
        per = per_of(r)
        v, m = base_row(r, per)
        m["pool_idx"] = len(B)
        B.append(v)
        Bm.append(m)
        if r["fc"]:
            for v0, m0 in t0_draws(r, per, rng0):
                m0["trade"] = m["pool_idx"]
                W0.append(v0)
                W0m.append(m0)
            res, sk = t2_draws(r, per, rng2)
            skip2 += sk
            for v2, m2 in res:
                m2["trade"] = m["pool_idx"]
                W2.append(v2)
                W2m.append(m2)
        if i % 50 == 0:
            print(i, len(fc) + len(rest), len(W0), len(W2), round(time.time() - t0, 1), "s", flush=True)
    for nm, vs, ms in (("base", B, Bm), ("t0", W0, W0m), ("t2", W2, W2m)):
        np.savez_compressed(f"{out}/{nm}.npz", **K.stack(vs))
        with open(f"{out}/{nm}_meta.json", "w", encoding="utf-8") as f:
            json.dump(ms, f, ensure_ascii=False)
    with open(f"{out}/run.json", "w", encoding="utf-8") as f:
        json.dump(dict(pool=len(pool), fc=len(fc), rest=len(rest), t0=len(W0), t2=len(W2), t2_skipped_trades=skip2, seconds=round(time.time() - t0, 1),
                       levels=dict(S_BP=K.S_BP.tolist(), T_BP=K.T_BP.tolist(), LIQ_BP=K.LIQ_BP.tolist())), f)
    print("done", len(B), "base", len(W0), "t0", len(W2), "t2", "skipped t2 draws", skip2, round(time.time() - t0, 1), "s", flush=True)


if __name__ == "__main__":
    sm = int(sys.argv[sys.argv.index("--smoke") + 1]) if "--smoke" in sys.argv else 0
    main(sys.argv[1], sm)
