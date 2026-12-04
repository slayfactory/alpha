"""TK-859 (srv): the 45 stop variants of TK-858 (prereg PS-1156) as FILL LISTS for the leverage run.

Each emitter is a copy of its TK-858 simulator (lib858.simulate for the model.py lines, s_model.sim for the PS-1154 cells S1–S8) that
returns the fills [(ms, lot, px, q engine $, fee type, is_entry)] instead of a sum; `build` asserts per trade that the fills give the TK-858
net exactly. A re-entered lot is a new lot (id + 10) at its re-entry price. Fee type "none" = no fee (lib858 leaves a re-entered remainder
open when neither the cap nor the base fills close it: zero P&L there, emitted as a close at the re-entry price).
"""
import sys

import numpy as np

sys.path.insert(0, "/data/p42-tk858/code")
import lib858 as LB  # noqa: E402

MODEL_RE = ("o1_c5", "o2_c5x2", "c15", "t30_c5x2")
S_CELLS = ["S1a", "S1b", "S2", "S3a", "S3b", "S4", "S5", "S6", "S7", "S8"]


def _fx(f, lot):
    return (f[0], lot, f[4], f[5] / 1e6, f[2], 0)


def f_model(tr, sched, cap_pm, per_lot_sched=None, reentry=False):
    """= lib858.simulate, emitting fills."""
    fl = []
    t, p = tr.t, tr.p
    out1_ms = None
    for k in sorted(tr.ent):
        ems, epx, q, typ = tr.ent[k]
        if k == 1 and out1_ms is not None and out1_ms < ems:
            continue
        fl.append((ems, k, epx, q, typ, 1))
        cap = epx * (1 + cap_pm / 100_000)
        i0 = np.searchsorted(t, ems, "right")
        ss = np.full(len(t) - i0, np.inf)
        sc = per_lot_sched.get(k, sched) if per_lot_sched is not None else sched
        for a_ms, px in sc or []:
            j = np.searchsorted(t[i0:], a_ms, "left")
            ss[j:] = px
        st = np.maximum(np.minimum(ss, cap), epx + 1)
        hit = np.nonzero(p[i0:] >= st)[0]
        exits = [f for f in tr.exits if f[3] == k]
        if len(hit):
            h = i0 + hit[0]
            hms = int(t[h])
            before = [f for f in exits if f[0] < hms]
            rem = q - sum(f[5] / 1e6 for f in before)
            if rem > 1e-9:
                fl += [_fx(f, k) for f in before]
                fl.append((hms, k, int(p[h]), rem, "stop", 0))
                if k == 0:
                    out1_ms = hms
                if reentry:
                    later = [f for f in exits if f[0] >= hms]
                    if later:
                        back = np.nonzero(p[h + 1:] <= epx)[0]
                        if len(back) and int(t[h + 1 + back[0]]) < later[-1][0]:
                            r = h + 1 + back[0]
                            rms = int(t[r])
                            capx = np.nonzero(p[r:] >= cap)[0]
                            c2 = int(t[r + capx[0]]) if len(capx) else None
                            aft = [f for f in later if f[0] > rms and (c2 is None or f[0] < c2)]
                            left = rem - sum(f[5] / 1e6 for f in aft)
                            kk = k + 10
                            fl.append((rms, kk, epx, rem, "limit", 1))
                            fl += [_fx(f, kk) for f in aft]
                            if c2 is not None and left > 1e-9:
                                fl.append((c2, kk, int(p[r + capx[0]]), left, "stop", 0))
                            elif left > 1e-9:
                                fl.append((later[-1][0], kk, epx, left, "none", 0))
                            if k == 0:
                                out1_ms = None if c2 is None else c2
                continue
        fl += [_fx(f, k) for f in exits]
        if k == 0:
            out1_ms = max((f[0] for f in exits), default=None)
    return fl


def f_s(tr, stop_sched=None, force=None, reentry=None, CAP=0.03):
    """= s_model.sim, emitting fills."""
    t, p = tr.t, tr.p
    fl = []
    out0 = None
    for k in sorted(tr.ent):
        ems, epx, q, typ = tr.ent[k]
        if k == 1 and out0 is not None and out0 < ems:
            continue
        fl.append((ems, k, epx, q, typ, 1))
        cap = epx * (1 + CAP)
        i0 = int(np.searchsorted(t, ems, "right"))
        ss = np.full(len(t) - i0, np.inf)
        for a_ms, px in (stop_sched or {}).get(k, []):
            ss[np.searchsorted(t[i0:], a_ms, "left"):] = px
        st = np.maximum(np.minimum(ss, cap), epx + 1)
        hit = np.nonzero(p[i0:] >= st)[0]
        h = i0 + int(hit[0]) if len(hit) else None
        fk = (force or {}).get(k)
        hf = int(np.searchsorted(t, fk, "left")) if fk is not None else None
        if hf is not None and hf >= len(t):
            hf = None
        forced = hf is not None and (h is None or hf < h)
        if forced:
            h = max(hf, i0)
        exits = [f for f in tr.exits if f[3] == k]
        if h is not None:
            hms = int(t[h])
            before = [f for f in exits if f[0] < hms]
            left = q - sum(f[5] / 1e6 for f in before)
            if left > 1e-9:
                fl += [_fx(f, k) for f in before]
                fl.append((hms, k, int(p[h]), left, "stop", 0))
                if k == 0:
                    out0 = hms
                if reentry and k == 0 and not forced and (hms - ems) <= reentry["max_age"]:
                    later = [f for f in exits if f[0] >= hms]
                    if later:
                        rp = epx * reentry["mult"]
                        j = np.nonzero(p[h + 1:] <= rp)[0]
                        if len(j):
                            r = h + 1 + int(j[0])
                            rms = int(t[r])
                            if rms - hms <= reentry["win"] and rms < later[-1][0]:
                                kk = 10
                                fl.append((rms, kk, rp, left, "limit", 1))
                                cap2 = rp * (1 + CAP)
                                c = np.nonzero(p[r:] >= cap2)[0]
                                c2 = r + int(c[0]) if len(c) else None
                                c2ms = int(t[c2]) if c2 is not None else None
                                rem2 = left
                                for f in later:
                                    if f[0] <= rms or (c2ms is not None and f[0] >= c2ms):
                                        continue
                                    qq = min(f[5] / 1e6, rem2)
                                    fl.append((f[0], kk, f[4], qq, f[2], 0))
                                    rem2 -= qq
                                if c2 is not None and rem2 > 1e-9:
                                    fl.append((c2ms, kk, int(p[c2]), rem2, "stop", 0))
                                elif rem2 > 1e-9:
                                    lf = later[-1]
                                    fl.append((lf[0], kk, lf[4], rem2, lf[2], 0))
                continue
        fl += [_fx(f, k) for f in exits]
        if k == 0:
            out0 = max((f[0] for f in exits), default=None)
    return fl


def fills_net(fl):
    """net (engine $) of a fill list — the same accounting as lib858 / s_model."""
    epx = {f[1]: f[2] for f in fl if f[5]}
    n = 0.0
    for ms, k, px, q, typ, ent in fl:
        if not ent:
            n += q * (1 - px / epx[k])
        n -= 0.0 if typ in ("none", "liq") else LB.fee(typ, q)
    return n


def names():
    import model as M  # /data/p42-tk858/code
    R = M.rules()
    return ["base4"] + list(R) + [n + "_re" for n in MODEL_RE] + S_CELLS


def s_extras(T):
    """S5 / S8 force times and the S6 / S7 skip sets, computed once as in s_model.main."""
    import s_model as SM
    f5 = {tr.i: SM.s5_force(tr) for tr in T}
    f8 = {tr.i: SM.s8_force(tr)[0] for tr in T}
    feats6 = {tr.i: SM.s6_feat(tr) for tr in T}
    feats7 = {tr.i: SM.s7_feat(tr) for tr in T}
    TT = {tr.i: tr for tr in T}
    A6 = [i for i in feats6 if TT[i].per == "A" and feats6[i] is not None]
    cols = [np.array([feats6[i][c] for i in A6]) for c in range(3)]

    def rank(i):
        f = feats6[i]
        return np.mean([np.searchsorted(np.sort(cols[c]), f[c], "right") / len(cols[c]) for c in range(3)])
    comp = {i: rank(i) for i in feats6 if feats6[i] is not None}
    cut = np.quantile([comp[i] for i in A6], 2 / 3)
    skip6 = {i for i in comp if comp[i] >= cut}
    skip7 = {i for i in feats7 if feats7[i] is not None and feats7[i] >= 15}
    return {"f5": f5, "f8": f8, "skip6": skip6, "skip7": skip7}


def build(name, T, ex):
    """{trade i: fills} for the variant (skipped trades absent), with the per-trade TK-858 net asserted."""
    import model as M
    import s_model as SM
    R = M.rules()
    MIN = 60000
    out = {}
    for tr in T:
        if name == "base4":
            fl, ref = f_model(tr, None, 4000), LB.simulate(tr, None, 4000)[0]
        elif name in R or (name.endswith("_re") and name[:-3] in R):
            re_ = name.endswith("_re")
            sched, pl = R[name[:-3] if re_ else name](tr)
            fl = f_model(tr, sched, M.CAP, pl, reentry=re_)
            ref = LB.simulate(tr, sched, M.CAP, pl, reentry=re_)[0]
        else:
            kw = {}
            if name in ("S6", "S7") and tr.i in ex["skip6" if name == "S6" else "skip7"]:
                continue
            if name == "S1a":
                kw = dict(reentry={"mult": 1.01, "win": 60 * MIN, "max_age": 10 ** 15})
            elif name == "S1b":
                kw = dict(reentry={"mult": 1.0, "win": 60 * MIN, "max_age": 10 ** 15})
            elif name == "S2":
                kw = dict(reentry={"mult": 1.01, "win": 60 * MIN, "max_age": 15 * MIN})
            elif name in ("S3a", "S3b"):
                kw = dict(stop_sched=SM.s3_sched(tr, 20 if name == "S3a" else 30))
            elif name == "S4":
                kw = dict(stop_sched=SM.s4_sched(tr))
            elif name == "S5":
                f5 = ex["f5"][tr.i]
                kw = dict(force={0: f5, 1: f5} if f5 else None)
            elif name == "S8":
                f8 = ex["f8"][tr.i]
                kw = dict(force={0: f8} if f8 else None)
            fl, ref = f_s(tr, **kw), SM.sim(tr, **kw)[0]
        fl.sort(key=lambda x: (x[0], -x[5]))
        assert abs(fills_net(fl) - ref) < 1e-9, (name, tr.i, fills_net(fl), ref)
        out[tr.i] = fl
    return out
