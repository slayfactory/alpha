#!/usr/bin/env python3
"""TK-911 tick features of the spot hypotheses (prereg PS-1186): SP2, SP3, SP4, SP8, SP9, SP10, SP11, SP15 + SP13 (spot level age, klines dump).

  python3 tick.py feat <feat.csv of spot.py> <lvdir> <out.csv> [jobs]

Futures ticks: /data/tk901/tick-store (≤ 11.12.2025) and /data/p42-tk599/tick-store (≥ 12.12.2025); spot ticks: /data/spot/tick-store (TK-907). The `.tk` v2 decoder is tk701_tape's.
"""
import csv
import datetime as dt
import os
import struct
import sys
from multiprocessing import Pool

import numpy as np
import pyarrow as pa

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
import nested as N  # noqa: E402
import tk701_tape as TT  # noqa: E402

FUT25, FUT26, SPOT = "/data/tk901/tick-store", "/data/p42-tk599/tick-store", "/data/spot/tick-store"
DAY = 86_400_000
MIN = 60_000
TF = ["sp2", "sp2_lag", "sp8", "sp3", "sp3_60", "sp4", "sp9", "sp9_1", "sp10p", "sp11", "sp15", "sp15_r10", "sp15_r30", "sp15_r60", "sp13", "tick_nodata"]


def read_tk(path, d):
    """(t ms, price e8, $ value, taker buy) of one coin-day or None."""
    try:
        with open(path, "rb") as f:
            head = f.read(96)
            if len(head) < 96 or head[:4] != b"TK42":
                return None
            ver, _, _, _, n = struct.unpack_from("<IQqII", head, 4)
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            if ver != 2 or flags & 7 or qty_dec > 18:
                raise RuntimeError(f"{path}: flags {flags} ver {ver}")
            body, qbody = f.read(comp_a), f.read(comp_q)
    except FileNotFoundError:
        return None
    t, p, bm, ok = TT._decode_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, d * DAY)
    q, ok2 = TT._decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
    if not (ok and ok2):
        raise RuntimeError(f"{path}: decode failed")
    return t, p, p / 1e8 * (q / 10.0 ** qty_dec), bm == 0


class Tape:
    def __init__(self, kind, sym):
        self.kind, self.sym, self.memo = kind, sym, {}

    def day(self, d):
        if d not in self.memo:
            date = (dt.date(1970, 1, 1) + dt.timedelta(days=d)).isoformat()
            root = SPOT if self.kind == "spot" else FUT25 if date <= "2025-12-11" else FUT26
            self.memo[d] = read_tk(f"{root}/{self.sym}/{self.sym}-{date}.tk", d)
        return self.memo[d]

    def span(self, a, b):
        """Ticks with a ≤ t < b, or None if a day is missing."""
        out = []
        for d in range(a // DAY, (b - 1) // DAY + 1):
            x = self.day(d)
            if x is None:
                return None
            t = x[0]
            i0, i1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "left")
            out.append(tuple(c[i0:i1] for c in x))
        return tuple(np.concatenate([o[k] for o in out]) for k in range(4))


def last_px(t, p, at):
    """Last price with t ≤ at (float e8) or nan."""
    i = np.searchsorted(t, at, "right") - 1
    return float(p[i]) if i >= 0 else float("nan")


def one(job):
    rows, lvdir = job
    out = []
    ft, st = {}, {}
    for r in rows:
        x = {k: "" for k in TF}
        out.append(x)
        if r["listed"] != "1":
            continue
        sym, spot, mult = r["sym"], r["spot"], int(r["mult"])
        base = N.ms(r["t0"])
        ts, te, L = int(r["sig_abs"]), base + int(r["ent_rel"]), float(r["lvl_px"])
        F = ft.setdefault(sym, Tape("fut", sym)).span(ts - 60 * MIN, te + 30 * MIN + 1)
        S = st.setdefault(spot, Tape("spot", spot)).span(ts - 15 * MIN - DAY, te + 30 * MIN + 1)
        if F is None or S is None or not len(F[0]) or not len(S[0]):
            x["tick_nodata"] = 1
            continue
        x["tick_nodata"] = 0
        fT, fP, fV, fB = F
        sT, sP, sV, sB = S
        sP = sP * mult
        marks = ts - 60 * MIN + MIN * np.arange(60)
        fl = np.array([last_px(fT, fP, m) for m in marks])
        sl = np.array([last_px(sT, sP, m) for m in marks])
        ok = np.isfinite(fl) & np.isfinite(sl)
        if not ok.any():
            x["tick_nodata"] = 2
            continue
        b = float(np.mean(sl[ok] / fl[ok]))
        Ls = L * b
        basis = fl / sl - 1
        # SP8 (PS-1187: spot position relative to futures) / SP11 at the signal
        f_s, s_s = last_px(fT, fP, ts), last_px(sT, sP, ts)
        x["sp8"] = ((s_s / Ls - 1) - (f_s / L - 1)) * 1e4
        early = ok & (marks <= ts - 5 * MIN)
        x["sp11"] = ((f_s / s_s - 1) - float(np.mean(basis[early]))) * 1e4 if early.any() else ""
        # SP2 (PS-1187): who prints below the level first after the entry, within 30 min
        def first_below(T, P, lvl):
            i0, i1 = np.searchsorted(T, te, "left"), np.searchsorted(T, te + 30 * MIN, "right")
            k = np.nonzero(P[i0:i1] < lvl)[0]
            return int(T[i0 + k[0]]) if len(k) else None
        tF, tS = first_below(fT, fP, L), first_below(sT, sP, Ls)
        if tF is None and tS is None:
            x["sp2"] = "neither"
        elif tF is None or tS is None:
            x["sp2"] = "spot first" if tF is None else "futures first"
        else:
            lag = tF - tS
            x["sp2_lag"] = lag
            x["sp2"] = "spot first" if lag > 1000 else "futures first" if lag < -1000 else "together"
        # SP3 / SP9 / SP10 volumes
        def vol(T, V, a, b_):
            i0, i1 = np.searchsorted(T, a, "left"), np.searchsorted(T, b_, "left")
            return i0, i1, float(V[i0:i1].sum())
        _, _, s15 = vol(sT, sV, ts - 15 * MIN, ts)
        _, _, f15 = vol(fT, fV, ts - 15 * MIN, ts)
        _, _, s60 = vol(sT, sV, ts - 60 * MIN, ts)
        _, _, f60 = vol(fT, fV, ts - 60 * MIN, ts)
        x["sp3"] = s15 / (s15 + f15) if s15 + f15 > 0 else ""
        x["sp3_60"] = s60 / (s60 + f60) if s60 + f60 > 0 else ""
        for nm, w in (("sp9", 5), ("sp9_1", 1)):
            i0, i1, tot = vol(sT, sV, ts - w * MIN, ts)
            x[nm] = float(sV[i0:i1][~sB[i0:i1]].sum()) / tot if tot > 0 else ""
        i0, i1, _ = vol(sT, sV, ts - 15 * MIN - DAY, ts - 15 * MIN)
        if i1 > i0:
            p99 = float(np.percentile(sV[i0:i1], 99))
            k0, k1, _ = vol(sT, sV, ts - 15 * MIN, ts)
            x["sp10p"] = int(bool(np.any(sV[k0:k1][~sB[k0:k1]] >= p99)))
        # SP4 basis at entry
        f_e, s_e = last_px(fT, fP, te), last_px(sT, sP, te)
        x["sp4"] = (f_e / s_e - 1) * 1e4
        # SP15 follow-through
        for sec in (10, 30, 60):
            fr = last_px(fT, fP, te + sec * 1000) / f_e - 1
            sr = last_px(sT, sP, te + sec * 1000) / s_e - 1
            x[f"sp15_r{sec}"] = sr / fr if abs(fr) >= 2e-4 else ""
            if sec == 30:
                x["sp15"] = "futures flat" if abs(fr) < 2e-4 else "follows" if sr / fr >= 0.5 else "lags"
    return out


def sp13(rows, lvdir):
    """Age (h) at t of the youngest spot short level alive within 25 bp of L (Y(25) trades only)."""
    dumps = {}
    for r in rows:
        r["sp13"] = ""
        if r.get("sp25") != "1":
            continue
        w = r["w"]
        if w not in dumps:
            dumps[w] = N.load_dump(f"{lvdir}/{w}/s30s.csv")
        t, L, mult = int(r["sig_min"]), int(r["lvl_px"]), int(r["mult"])
        ages = []
        for born, end, segs in dumps[w].get(r["sym"], []):
            if born <= t < end:
                k = max(i for i, (f, _) in enumerate(segs) if f <= t) if any(f <= t for f, _ in segs) else 0
                if abs(segs[k][1] * mult / L - 1) <= 25e-4:
                    ages.append((t - born) / 60)
        r["sp13"] = min(ages) if ages else ""


def cmd_feat(inp, lvdir, out, jobs=4):
    rows = list(csv.DictReader(open(inp)))
    ent = {}
    for _, w, t0, lo, hi, d, _ in N.windows():
        for cell in N.CELLS:
            for r, _ in N.trades_of(d, cell, N.ms(t0), lo, hi, w):
                ent[(w, cell, r["sym"], r["sig_min"])] = r["entry_ms"]
    for r in rows:
        r["ent_rel"] = ent[(r["w"], r["cell"], r["sym"], r["sig_min"])]
    by = {}
    for i, r in enumerate(rows):
        by.setdefault(r["sym"], []).append(i)
    jobs_ = [([rows[i] for i in ix], lvdir) for ix in by.values()]
    with Pool(int(jobs)) as p:
        res = p.map(one, jobs_, chunksize=1)
    for ix, xs in zip(by.values(), res):
        for i, x in zip(ix, xs):
            rows[i].update(x)
    sp13(rows, lvdir)
    with open(out, "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(rows[0]))
        wr.writeheader()
        wr.writerows(rows)
    import collections
    print("tick_nodata", collections.Counter(r["tick_nodata"] for r in rows))
    for k in TF:
        print(k, sum(r[k] != "" for r in rows))


if __name__ == "__main__":
    a = sys.argv
    cmd_feat(a[2], a[3], a[4], a[5] if len(a) > 5 else 4)
