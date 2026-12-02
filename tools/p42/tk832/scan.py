"""TK-832: sweeps (закол) of short setups on Binance minute bars and what the price does after the return.

Short side only (R2 = short). Setup = support from 30m pivot lows (k=2, depth d=0.8 %: a later 30m high reaches P*(1+d) before a 30m close below P),
members within tau=0.2 % below the newest (newest = main/near level, lm=1),
unpierced (1m low not below member*(1-tol)) from the member to the newest's confirmation, all within 7 days.
Events per setup, from newest confirm + 30 min (fw), up to 48 h:
  first break  = first 1m low < near*(1-tol)            (control C1, entry X = near*(1-tol))
  sweep        = after the break a 1m close > near within 60 min  (else: no sweep)
  re-break L   = after the return, first 1m low < near*(1-tol) within 24 h (reading «swept level again»)
  re-break X   = after the return, first 1m low < sweep extreme within 24 h (reading «break of the sweep extreme»)
  chance C2    = same symbol, minute b + 1440, entry = 1m close
Outcome per entry, horizons 15/60/240 min from the entry minute (inclusive of later minutes only):
  fp  = first passage: X*(1-NATR) before X*(1+NATR) (same minute -> adverse) ; 1 / 0 / -1 (neither)
  mfe, mae in NATR units. NATR = engine NATR: mean 1m true range of the last 30 minutes / close (data.rs natr_of), minute b-1.
Minute resolution, not ticks (deviation, card).
"""
import os, sys, json, datetime as dt
import numpy as np
from multiprocessing import Pool

WIN = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11",
       "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25"}
ROOT = "/data/p42-tk621"
TOL = 0.0005; D = 0.002; DEP = 0.008; K = 2; TF = 30; FW = 30; RET = 60; LOOK = 48 * 60; RB = 24 * 60; HS = (15, 60, 240)
LAST_DAY = (dt.date(2026, 11, 24) - dt.date(1970, 1, 1)).days
FIRST_DAY = (dt.date(2026, 1, 1) - dt.date(1970, 1, 1)).days


def day0(s):
    return (dt.date.fromisoformat(s) - dt.date(1970, 1, 1)).days


def load(path):
    with open(path, "rb") as f:
        h = f.read(8)
    n = int.from_bytes(h[4:8], "little")
    a = np.fromfile(path, dtype="<i8", offset=8, count=5 * n).reshape(5, n)
    return a[0].astype(float), a[1].astype(float), a[2].astype(float), a[3].astype(float)


def own_days():
    """exclusive day ranges: day -> window with the latest T0 such that T0 + 8 <= day < T0 + len."""
    lens = {}
    for w in WIN:
        p = os.path.join(ROOT, w, "cache")
        f = sorted(os.listdir(p))[0]
        with open(os.path.join(p, f), "rb") as fh:
            lens[w] = int.from_bytes(fh.read(8)[4:8], "little") // 1440
    own = {}
    for w in sorted(WIN, key=lambda x: WIN[x]):
        t0 = day0(WIN[w])
        for d in range(t0 + 8, t0 + lens[w]):
            own[d] = w
    return own


def natr_series(o, h, l, c):
    n = len(c) // 60
    hh = np.full(n, np.nan); ll = np.full(n, np.nan); cc = np.full(n, np.nan)
    for i in range(n):
        s = slice(i * 60, i * 60 + 60); ok = o[s] != 0
        if ok.any():
            hh[i] = h[s][ok].max(); ll[i] = l[s][ok].min(); cc[i] = c[s][ok][-1]
    pc = np.r_[np.nan, cc[:-1]]
    tr = np.fmax(hh - ll, np.fmax(np.abs(hh - pc), np.abs(ll - pc)))
    out = np.full(n, np.nan)
    for i in range(30, n):
        v = tr[i - 30:i]
        if np.isfinite(v).sum() >= 20 and np.isfinite(cc[i - 1]):
            out[i] = np.nanmean(v) / cc[i - 1]
    return out  # natr known at the start of hour i


def outcome(h, l, m, X, nt):
    res = []
    for H in HS:
        e = min(len(l), m + 1 + H)
        hi = h[m + 1:e]; lo = l[m + 1:e]
        if len(lo) < H:
            res += [np.nan, np.nan, np.nan]; continue
        dn = lo <= X * (1 - nt); up = hi >= X * (1 + nt)
        idn = np.argmax(dn) if dn.any() else 10 ** 9; iup = np.argmax(up) if up.any() else 10 ** 9
        fp = -1 if idn == iup == 10 ** 9 else (1 if idn < iup else 0)
        res += [fp, (X - lo.min()) / X / nt, (hi.max() - X) / X / nt]
    return res


def scan(job):
    w, sym, own = job
    p = os.path.join(ROOT, w, "cache", sym + ".b42")
    try:
        o, h, l, c = load(p)
    except Exception:
        return []
    t0 = day0(WIN[w]); n = len(c)
    h = np.where(o == 0, np.nan, h); l = np.where(o == 0, np.nan, l); c = np.where(o == 0, np.nan, c)
    nb = n // TF
    lb = np.array([np.nanmin(l[i * TF:(i + 1) * TF]) if np.isfinite(l[i * TF:(i + 1) * TF]).any() else np.nan for i in range(nb)])
    piv = [i for i in range(K, nb - K) if np.isfinite(lb[i]) and all(lb[i] < lb[i - j] for j in range(1, K + 1)) and all(lb[i] < lb[i + j] for j in range(1, K + 1))]
    cb = np.array([c[min(n - 1, (i + 1) * TF - 1)] for i in range(nb)])
    hb = np.array([np.nanmax(h[i * TF:(i + 1) * TF]) if np.isfinite(h[i * TF:(i + 1) * TF]).any() else np.nan for i in range(nb)])
    piv2 = []; dconf = {}
    for i in piv:
        P = lb[i]
        for j in range(i + 1, nb):
            if hb[j] >= P * (1 + DEP):
                piv2.append(i); dconf[i] = max(i + K + 1, j + 1); break
            if cb[j] < P:
                break
    piv = piv2
    pivset = set(piv)
    pc = np.r_[np.nan, c[:-1]]
    tr = np.fmax(h - l, np.fmax(np.abs(h - pc), np.abs(l - pc)))
    trs = np.where(np.isfinite(tr), tr, 0.0); cnt = np.isfinite(tr).astype(float)
    cs_tr = np.r_[0.0, np.cumsum(trs)]; cs_n = np.r_[0.0, np.cumsum(cnt)]
    def natr1(m):
        a = max(0, m - 30); s_ = cs_tr[m] - cs_tr[a]; k_ = cs_n[m] - cs_n[a]
        cl = c[m - 1] if m >= 1 else np.nan
        return s_ / k_ / cl if k_ >= 15 and np.isfinite(cl) else np.nan
    lf = np.where(np.isfinite(l), l, np.inf); hf = np.where(np.isfinite(h), h, -np.inf)
    out = []; seen = set()
    for a, i in enumerate(piv):
        P = lb[i]; conf = dconf[i] * TF  # minute index of confirmation (k bars + depth d)
        mem = [(i, P)]
        for j in piv[:a][::-1]:
            if (i - j) * TF > 7 * 1440:
                break
            q = lb[j]
            if P * (1 - D) <= q <= P * (1 + TOL):
                if np.nanmin(l[j * TF + TF:conf]) >= q * (1 - TOL):
                    mem.append((j, q))
        if len(mem) < 2:
            continue
        near = max(x[1] for x in mem); far = min(x[1] for x in mem); oldest = min(mem)[1]
        lvl = near * (1 - TOL)
        st = conf + FW
        if st >= n:
            continue
        seg = lf[st:min(n, st + LOOK)]
        # setup must be unbroken from confirmation to start
        if np.nanmin(lf[conf:st]) < lvl:
            continue
        hit = np.nonzero(seg < lvl)[0]
        if not len(hit):
            continue
        b = st + int(hit[0])
        if b in seen:
            continue
        seen.add(b)
        nt = natr1(b)
        if not np.isfinite(nt) or nt <= 0:
            continue
        day = t0 + b // 1440
        if own.get(day) != w or day < FIRST_DAY or day > LAST_DAY:
            continue
        rec = dict(sym=sym, w=w, day=int(day), b=int(b), near=near, far=far, oldest=oldest, nmem=len(mem), natr=float(nt),
                   width=(near - far) / near)
        rec["c1"] = outcome(h, l, b, lvl, nt)
        bb = b + 1440
        nt2 = natr1(bb) if bb < n else np.nan
        rec["c2"] = outcome(h, l, bb, c[bb], nt2) if bb < n and np.isfinite(c[bb]) and np.isfinite(nt2) and nt2 > 0 else [np.nan] * 9
        cs = c[b + 1:min(n, b + 1 + RET)]
        rr = np.nonzero(cs > near)[0]
        if not len(rr):
            rec["sweep"] = 0; out.append(rec); continue
        r = b + 1 + int(rr[0])
        ext = float(np.nanmin(l[b:r + 1])); mext = b + int(np.nanargmin(l[b:r + 1]))
        rec.update(sweep=1, r=int(r), ext=ext, tb=int(r - b), dep_far=(far - ext) / far, dep_old=(oldest - ext) / oldest,
                   dep_near=(near - ext) / near, ext_piv=int((mext // TF) in pivset and abs(lb[mext // TF] - ext) < 1e-12))
        seg2 = lf[r + 1:min(n, r + 1 + RB)]
        qL = np.nonzero(seg2 < lvl)[0]; qX = np.nonzero(seg2 < ext)[0]
        hseg = hf[r + 1:min(n, r + 1 + RB)]
        if len(qL):
            m = r + 1 + int(qL[0]); rec["qL"] = int(m - r); ntL = natr1(m); rec["ntL"] = ntL
            rec["L"] = outcome(h, l, m, lvl, ntL) if np.isfinite(ntL) and ntL > 0 else [np.nan] * 9
            rec["above_before_L"] = float((np.max(hseg[:int(qL[0]) + 1]) - near) / near / nt)
        if len(qX):
            m = r + 1 + int(qX[0]); rec["qX"] = int(m - r); ntX = natr1(m)
            rec["X"] = outcome(h, l, m, ext, ntX) if np.isfinite(ntX) and ntX > 0 else [np.nan] * 9
        out.append(rec)
    return out


def main():
    own = own_days()
    jobs = []
    for w in WIN:
        for f in sorted(os.listdir(os.path.join(ROOT, w, "cache"))):
            if f.endswith(".b42"):
                jobs.append((w, f[:-4], own))
    with Pool(6) as pool, open(sys.argv[1], "w") as fo:
        for res in pool.imap_unordered(scan, jobs, chunksize=4):
            for r in res:
                fo.write(json.dumps(r, default=float) + "\n")


if __name__ == "__main__":
    main()
