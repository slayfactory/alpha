#!/usr/bin/env python3
"""TK-1108 part C: parity of the Rust rule columns (`breakout xcols`: `xcols.json` + `xcols.bin` beside `xtable.bin`) against the Python 1D / 2A scripts they port.

  srv:  /data/tk592/venv/bin/python -I xcols_parity.py <tables root> --code <dir with tools/p42/{tk985,tk1107}> [--path /data/tk1107/path/out] [--n 50 --seed 1108]
        [--windows y08,m01,...] [--ticks <root> --ticks <root>] [--list-mismatches]
  <tables root> = a directory laid out <root>/<window>/<entry id>/{xtable.*,xcols.*}   (the lead's `/data/tk1108/run4/tables`, entry id `x_e25_cn`)

Signals = rows of the tables that are also rows of the 1D table `path_trades.csv` (key sym + signal epoch ms), `--n` of them drawn at random (seed), `--n 0` = all.
Reference of every column (the Python function it ports; every reference reads the 1D arrays `path/<id>.npz` or the raw ticks, never the Rust output):
  pre_atr1m_bps · pre_flow15_kusd   npz `b60_atr[14] / b60_c[14]`, `np.sum(b60_sv[:15])` (`w2a_rules.Path.atr1` / `.U`)
  bc*_dL_atr · bc*_adv_atr · bc*_ms npz `b{tf}_c / _atr / _t0 / _k_ent` = `w2a_rules.c1_bars` (and the CSV `bc*_below_L_atr`)
  age_*                             CSV `age_lt_L_ms / age_le_L_ms / age_mfe10_ms` of path_trades.csv, and the raw ticks (first print below L / at or below L / ...)
  nobelowL_T · nofav10_T · underwater_T   CSV `belowL_T` = 0 · `mfe_T_bps` < 10 · `ret_T_bps` < 0 (the flags `count_age.py` reads) at T = 30 s / 60 s / 5 m / 30 m
  btc_bounce_*                      `w2a_rules.bounce_fire_ms` on npz `btc_c[59:]` (life cap removed)
  absorb_* · dies_*                 `w2a_rules.a5_absorb` / `a5_dies` on `Path(tr, z)` (life cap removed: `ext` set to entry + 24 h + 10 s)
  burst_*                           the flow factor of `a5_absorb` on the same `Path` windows (no 2A function of its own)
  stuck_*                           raw ticks, an independent numpy implementation of the written rule
  timer_*                           signal / entry ms from the CSV
  *.fill_ms / *.fill_p              raw ticks (`ev_tape.Store`): the first tick after the entry with ms >= fire + latx on the exit side (taker buy for a short)
A fire column equals when the epoch ms is equal or both never; a value column equals when the integers are equal (fixed point = round half away from zero of python x scale)."""
from __future__ import annotations

import argparse
import csv
import json
import os
import random
import struct
import sys

import numpy as np

ap = argparse.ArgumentParser()
ap.add_argument("tables")
ap.add_argument("--code", required=True)
ap.add_argument("--path", default="/data/tk1107/path/out")
ap.add_argument("--n", type=int, default=50)
ap.add_argument("--seed", type=int, default=1108)
ap.add_argument("--windows", default="")
ap.add_argument("--entry", default="x_e25_cn")
ap.add_argument("--ticks", action="append", default=[])
ap.add_argument("--list-mismatches", action="store_true")
A = ap.parse_args()
sys.path.insert(0, os.path.join(A.code, "tools", "p42", "tk985"))
sys.path.insert(0, os.path.join(A.code, "tools", "p42", "tk1107"))
import ev_tape as T  # noqa: E402
import w2a_rules as R  # noqa: E402

DAY = 86_400_000
LAST_MS = 20_798 * DAY
T.LAST_MS = LAST_MS
ROOT25 = "/data/tk1055/r/tk904w/ticks"
ROOT26 = "/data/p42-tk599/tick-store"
ROOT47 = "/data/tk1055/r/tk947w/ticks"
BARS = (("5m", 300), ("30m", 1800), ("1h", 3600))
AGES = ((30, "30s"), (60, "60s"), (300, "5m"), (1800, "30m"))
NEVER = (1 << 63) - 1
UNK = -(1 << 31)
NEVER32 = (1 << 31) - 1


def load_xcols(d):
    m = json.load(open(f"{d}/xcols.json"))
    b = open(f"{d}/xcols.bin", "rb").read()
    fields = []
    for c in m["cols"]:
        fields.append((c["name"], "<i4" if c["kind"] == "i32" else "<i8"))
    dt = np.dtype(fields)
    assert dt.itemsize == m["row_bytes"], (dt.itemsize, m["row_bytes"])
    arr = np.frombuffer(b, dt, m["rows"])
    return m, arr


def load_table_sigs(d):
    m = json.load(open(f"{d}/xtable.json"))
    b = open(f"{d}/xtable.bin", "rb").read()
    _mg, _ver, ns, nl, _nt, _nf = struct.unpack_from("<4sIIIII", b, 0)
    sdt = np.dtype([("sig_ms", "<i8"), ("lp", "<i8"), ("utp", "<i8"), ("utr", "<i8"), ("ref_net", "<f8"), ("ref_exit", "<i8"), ("level", "<u4"), ("lot_lo", "<u4"), ("kid", "<u4"),
                    ("ent_day", "<i4"), ("sym", "<u2"), ("flags", "<u2"), ("rk", "u1"), ("pad", "V3")])
    ldt = np.dtype([("present", "u1"), ("imm", "u1"), ("eod", "u1"), ("pre", "u1"), ("entry_ms", "<i8"), ("p0", "<i8"), ("e", "<i8"), ("trig", "<i8"), ("last_ms", "<i8"), ("last_p", "<i8"),
                    ("tlo", "<u4"), ("thi", "<u4"), ("flo", "<u4"), ("fhi", "<u4")])
    sg = np.frombuffer(b, sdt, ns, 24)
    lots = np.frombuffer(b, ldt, nl, 24 + ns * 72)
    return m, sg, lots


def rnd(x, scale):
    """the fixed-point convention of the producer: round half away from zero (Rust `f64::round`)"""
    y = x * scale
    return int(np.sign(y) * np.floor(abs(y) + 0.5))


def first_none(mask):
    i = np.flatnonzero(mask)
    return int(i[0]) if i.size else None


class Ref:
    """the Python references of one signal"""

    def __init__(self, row, tr, z, st, t0, latx, horizon):
        self.row, self.tr, self.z, self.st, self.t0, self.latx, self.horizon = row, tr, z, st, t0, latx, horizon
        self.ent, self.e8, self.L8 = tr["ent"], tr["e8"], tr["L8"]
        self.span = None

    def ticks(self):
        if self.span is None:
            t, p, v, bf, okd = self.st.span(self.tr["sym"], self.ent - 24 * 3600_000, min(self.ent + 25 * 3600_000, LAST_MS))
            self.span = (t, p, v, bf)
        return self.span

    # ── value columns ──
    def values(self):
        z, tr = self.z, self.tr
        out = {}
        out["pre_atr1m_bps"] = rnd(float(z["b60_atr"][14]) / int(z["b60_c"][14]) * 1e4, 1000)
        out["pre_flow15_kusd"] = rnd(float(np.sum(z["b60_sv"][:15])) / 1000.0, 1)
        for nm, tf in BARS:
            k, t0 = int(z[f"b{tf}_k_ent"]), int(z[f"b{tf}_t0"])
            c, atr, ok = int(z[f"b{tf}_c"][k]), float(z[f"b{tf}_atr"][k]), bool(z[f"b{tf}_ok"][k])
            if ok and atr == atr and atr > 0:
                out[f"bc{nm}_dL_atr"] = rnd((self.L8 - c) / atr, 1000)
                out[f"bc{nm}_adv_atr"] = rnd((c - self.e8) / atr, 1000)
                out[f"_bc{nm}_ms"] = t0 + (k + 1) * tf * 1000
            else:
                out[f"bc{nm}_dL_atr"] = out[f"bc{nm}_adv_atr"] = UNK
                out[f"_bc{nm}_ms"] = None
        # ages from the raw ticks (independent of the Rust code and of the npz)
        t, p, _v, _bf = self.ticks()
        ie = int(np.searchsorted(t, self.ent, "right"))
        j24 = int(np.searchsorted(t[ie:], self.ent + 24 * 3600_000, "right")) + ie
        tp, pp = t[ie:j24], p[ie:j24]

        def age(m):
            i = first_none(m)
            return NEVER32 if i is None else int(tp[i] - self.ent)
        e8 = self.e8
        out["age_lt_L_ms"] = age(pp < self.L8)
        out["age_le_L_ms"] = age(pp <= self.L8)
        out["age_mfe10_ms"] = age(pp <= e8 - e8 * 10 // 10_000)
        out["age_fav10_ms"] = age((e8 - pp) / e8 * 1e4 >= 10)
        return out

    # ── fire columns, as epoch ms or None ──
    def fires(self):
        z, tr, row = self.z, self.tr, self.row
        out = {}
        ent = self.ent
        for nm, tf in BARS:
            out[f"bc{nm}_ms"] = self._bar_fire(nm, tf)
        for T_s, nm in AGES:
            out[f"nobelowL_{T_s}s"] = ent + T_s * 1000 if int(row[f"belowL_{nm}"]) == 0 else None
            out[f"nofav10_{T_s}s"] = ent + T_s * 1000 if float(row[f"mfe_{nm}_bps"]) < 10 else None
            out[f"underwater_{T_s}s"] = ent + T_s * 1000 if float(row[f"ret_{nm}_bps"]) < 0 else None
        cb = z["btc_c"][59:]
        rb = int(z["btc_m0"]) + 59
        for D in (0, 30, 60):
            for X in (5, 10, 20, 30):
                out[f"btc_bounce_D{D}_X{X}"] = R.bounce_fire_ms(cb, rb, 1 << 62, D, X)
        tr2 = dict(tr)
        tr2["ext"] = ent + 24 * 3600_000 + 10_000
        P = R.Path(tr2, z)
        dec = lambda k: None if k is None else int(ent + (k + 1) * 1000)  # noqa: E731
        for a in (2, 3, 5):
            for lab, tk, tv in (("t1bp", "bp", 1), ("t0.1atr", "atr", 0.1), ("t0.25atr", "atr", 0.25)):
                for Z in (None, 0, 50, 100):
                    f = R.a5_absorb(P, a, tk, tv, Z)
                    out[f"absorb_a{a}_{lab}_Z{'none' if Z is None else Z}"] = dec(None if f is None else f[0])
        for W in (30, 60):
            for r in (3, 5, 10):
                for Z in (None, 0, 50, 100):
                    out[f"dies_W{W}_r{r}_Z{'none' if Z is None else Z}_U15"] = dec(R.a5_dies(P, W, r, Z, "U15"))
        out["dies_W30_r3_Znone_U1"] = dec(R.a5_dies(P, 30, 3, None, "U1"))
        for a in (2, 3, 5):
            for W in (30, 60):
                w = P.win(W)
                f = None
                if w is not None and P.U > 0:
                    S, _rmin, _hmax, _flo, kk = w
                    i = first_none(S >= a * (P.U * W / 900.0))
                    f = None if i is None else int(kk[i])
                out[f"burst_a{a}_W{W}"] = dec(f)
        # stuck: no new strict minimum for T s (start = the table's p0 = the fill print), a tick at the deadline counts as in time
        t, p, _v, _bf = self.ticks()
        ie = int(np.searchsorted(t, ent, "right"))
        j24 = int(np.searchsorted(t[ie:], ent + 24 * 3600_000, "right")) + ie
        pw = p[ie:j24]
        pm = np.minimum.accumulate(np.concatenate(([self.p0_tab], pw)))
        ext = [ent] + [int(x) for x in t[ie:j24][pw < pm[:-1]]]
        data_end = int(t[-1]) if len(t) else ent
        for T_s in (30, 60, 120, 300, 600):
            f = None
            for i, te in enumerate(ext):
                due = te + T_s * 1000
                nxt = ext[i + 1] if i + 1 < len(ext) else None
                if (nxt > due) if nxt is not None else (data_end >= due and due <= ent + 24 * 3600_000):
                    f = due
                    break
            out[f"stuck_{T_s}s"] = f
        for T_s in (30, 60, 120, 300, 530, 900, 1800, 3600):
            out[f"timer_sig_{T_s}s"] = int(tr["sig"]) + T_s * 1000
            out[f"timer_ent_{T_s}s"] = ent + T_s * 1000
        return out

    def _bar_fire(self, nm, tf):
        z = self.z
        k, t0 = int(z[f"b{tf}_k_ent"]), int(z[f"b{tf}_t0"])
        c, atr, ok = int(z[f"b{tf}_c"][k]), float(z[f"b{tf}_atr"][k]), bool(z[f"b{tf}_ok"][k])
        return t0 + (k + 1) * tf * 1000 if (ok and atr == atr and atr > 0) else None

    def fill(self, fire_epoch):
        """first tick after the entry with ms >= fire + latx on the exit side (taker buy: `bf` True), not later than entry + horizon"""
        t, p, _v, bf = self.ticks()
        ie = int(np.searchsorted(t, self.ent, "right"))
        j = max(int(np.searchsorted(t, fire_epoch + self.latx, "left")), ie)
        end = self.ent + self.horizon
        while j < len(t) and t[j] <= end:
            if bf[j]:
                return int(t[j]), -int(p[j])
            j += 1
        return None


def main():
    wins = [w for w in sorted(os.listdir(A.tables)) if os.path.isdir(f"{A.tables}/{w}/{A.entry}/")]
    if A.windows:
        wins = [w for w in wins if w in A.windows.split(",")]
    paths = {(r["sym"], r["sig"]): r for r in csv.DictReader(open(f"{A.path}/path_trades.csv", encoding="utf-8"))}
    pool = []
    for w in wins:
        d = f"{A.tables}/{w}/{A.entry}"
        if not os.path.exists(f"{d}/xcols.bin"):
            print("no xcols in", d)
            continue
        m, sg, lots = load_table_sigs(d)
        for i in range(len(sg)):
            if sg[i]["lot_lo"] == 0xFFFFFFFF:
                continue
            key = (m["syms"][int(sg[i]["sym"])], str(m["t0_epoch_ms"] + int(sg[i]["sig_ms"])))
            if key in paths and os.path.exists(f"{A.path}/path/{paths[key]['id']}.npz"):
                pool.append((w, d, i, key))
    print(f"windows {len(wins)} · table signals also in the 1D table {len(pool)}")
    random.Random(A.seed).shuffle(pool)
    pick = pool if A.n == 0 else pool[: A.n]
    cache = {}
    stats = {}
    mism = []
    sigs_checked = 0
    for (w, d, i, key) in sorted(pick, key=lambda x: (x[0], x[3])):
        if d not in cache:
            cache.clear()
            cache[d] = (load_xcols(d), load_table_sigs(d))
        (xm, xa), (tm, sg, lots) = cache[d]
        row = paths[key]
        z = dict(np.load(f"{A.path}/path/{row['id']}.npz"))
        tr = dict(id=row["id"], sym=row["sym"], sig=int(row["sig"]), ent=int(row["ent"]), ext=int(row["ext"]), e8=int(row["e8"]), L8=int(row["L8"]), lot2=0, p2=0, pxe=int(row["e8"]), pnl=0.0)
        fam = ROOT25 if w in T.W2025 else (ROOT47 if w.startswith("m0") else ROOT26)
        roots = A.ticks if A.ticks else ([fam, ROOT26, ROOT25] if fam != ROOT26 else [ROOT26, ROOT25])
        st = T.Store(roots[0], roots[1], keep=4)
        lot = lots[sg[i]["lot_lo"]]
        t0 = tm["t0_epoch_ms"]
        ref = Ref(row, tr, z, st, t0, tm["latx_ms"], tm["horizon_ms"])
        ref.p0_tab = -int(lot["p0"])
        sigs_checked += 1
        assert int(t0 + lot["entry_ms"]) == tr["ent"], ("entry differs", row["id"])
        rv, rf = ref.values(), ref.fires()
        x = xa[i]
        for name, v in rv.items():
            if name.startswith("_"):
                continue
            ok = int(x[name]) == v
            s = stats.setdefault(name, [0, 0, 0])
            s[0] += 1
            s[2] += v not in (UNK, NEVER32)
            if not ok:
                s[1] += 1
                mism.append((row["id"], name, int(x[name]), v))
        for name, f in rf.items():
            r = int(x[name])
            rust = None if r == NEVER else r + t0
            s = stats.setdefault(name, [0, 0, 0])
            s[0] += 1
            s[2] += f is not None
            if rust != f:
                s[1] += 1
                mism.append((row["id"], name, rust, f))
            # the fill, from the raw ticks, for the Rust fire (so a fire mismatch does not hide a fill mismatch)
            fl = ref.fill(rust) if rust is not None else None
            rm, rp = int(x[name + ".fill_ms"]), int(x[name + ".fill_p"])
            exp = (NEVER, 0) if (rust is None or fl is None) else (fl[0] - t0, fl[1])
            sf = stats.setdefault(name + ".fill", [0, 0, 0])
            sf[0] += 1
            sf[2] += exp[0] != NEVER
            if (rm, rp) != exp:
                sf[1] += 1
                mism.append((row["id"], name + ".fill", (rm, rp), exp))
    fam = {}
    for name, (n, b, nt) in stats.items():
        g = name.split(".")[0]
        g = g.rstrip("0123456789s")
        for pre in ("absorb", "dies", "burst", "btc_bounce", "stuck", "timer_sig", "timer_ent", "nobelowL", "nofav10", "underwater", "bc", "age", "pre_"):
            if name.startswith(pre):
                g = pre + (".fill" if name.endswith(".fill") else "")
                break
        a = fam.setdefault(g, [0, 0, 0, 0])
        a[0] += 1
        a[1] += n
        a[2] += b
        a[3] += nt
    print(f"signals checked {sigs_checked}")
    print("group | columns | comparisons | of them non-trivial (the reference fires / has a value) | mismatches")
    for g, (nc, n, b, nt) in sorted(fam.items()):
        print(f"{g} | {nc} | {n} | {nt} | {b}")
    tot_n = sum(v[0] for v in stats.values())
    tot_b = sum(v[1] for v in stats.values())
    tot_nt = sum(v[2] for v in stats.values())
    print(f"TOTAL comparisons {tot_n} · non-trivial {tot_nt} · mismatches {tot_b}")
    if A.list_mismatches or tot_b:
        for m in mism[:60]:
            print("MISMATCH", *m)
    sys.exit(1 if tot_b else 0)


if __name__ == "__main__":
    main()
