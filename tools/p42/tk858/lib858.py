"""TK-858 library (srv): trades of the base В-254 (prep.py), fill accounting, structure-stop rules, what-if stop simulation on the tape (MODEL).

Short side: lots enter above the level L, the stop is ABOVE. Money: engine $ at the 500 $ notional (lev 1, 250 $ per lot); owner money = × 3
(1 500 $ position), % of the 500 $ margin = $ lev 3 / 5. Fees: maker 1,4 bps, taker 3,5 bps, minus 10 % refund (п. 12) — limit fills maker,
market / cond / stop fills taker. The what-if never extends a trade: a stop only cuts the base path earlier (all rules are ≤ the cap, tighter
than or equal to the base 4 %), base fills after the cut are dropped, lot 2 is cancelled when lot 1 is out before lot 2 fills.
"""
import datetime as dt
import json

import numpy as np

PREP = "/data/p42-tk858/prep"
MAKER, TAKER = 1.4e-4 * 0.9, 3.5e-4 * 0.9
MULT = 3.0
A_HI, B_HI = dt.date(2026, 9, 24), dt.date(2026, 11, 24)


def day(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date()


def period(ms):
    d = day(ms)
    return "A" if d <= A_HI else "B" if d <= B_HI else "F"


def fee(typ, q):
    return q * (MAKER if typ == "limit" else TAKER)


class Trade:
    def __init__(self, r):
        self.__dict__.update(r)
        z = np.load(f"{PREP}/{r['i']}.npz")
        self.t, self.p, self.bars = z["t"], z["p"], z["bars"]
        self.L = int(round(r["lvl"] * 1e8))
        self.ent = {}
        for f in r["fills"]:
            if f[1] in ("e1", "e2"):
                self.ent[f[3]] = (f[0], f[4], f[5] / 1e6, f[2])
        self.exits = sorted([f for f in r["fills"] if f[1] not in ("e1", "e2")], key=lambda f: f[0])
        self.e1 = self.ent[0][1]
        self.per = period(r["entry_ms"])
        self.day = day(r["entry_ms"])
        bm = self.bars[:, 0]
        self.bmin = bm
        self.bh = self.bars[:, 2]
        self.bl = self.bars[:, 3]

    # ---- bars ------------------------------------------------------------------------------------------------
    def H(self, a, b):
        """max high of 1m bars with minute in [a, b); None if no bar."""
        i0, i1 = np.searchsorted(self.bmin, a, "left"), np.searchsorted(self.bmin, b, "left")
        return int(self.bh[i0:i1].max()) if i1 > i0 else None

    def Lo(self, a, b):
        i0, i1 = np.searchsorted(self.bmin, a, "left"), np.searchsorted(self.bmin, b, "left")
        return int(self.bl[i0:i1].min()) if i1 > i0 else None

    # ---- base accounting --------------------------------------------------------------------------------------
    def net_of(self, keep_exits, cut=None, lots=None):
        """net (engine $) of: entries of `lots`, the kept exit fills, plus forced exits `cut` {lot: (ms, px, q)} at taker."""
        lots = self.ent.keys() if lots is None else lots
        g = 0.0
        fz = 0.0
        for k in lots:
            _, px, q, typ = self.ent[k]
            fz += fee(typ, q)
        for f in keep_exits:
            _, px_e = self.ent[f[3]][1], f[4]
            q = f[5] / 1e6
            g += q * (1 - px_e / self.ent[f[3]][1])
            fz += fee(f[2], q)
        for k, (ms, px, q) in (cut or {}).items():
            g += q * (1 - px / self.ent[k][1])
            fz += fee("stop", q)
        return g - fz


def load():
    return [Trade(r) for r in json.load(open(f"{PREP}/trades.json"))]


def simulate(tr, sched, cap_pm, per_lot_sched=None, reentry=False):
    """What-if stop. sched: list of (active_from_ms, stop_px_e8) (common stop, the tightest active one applies), or per_lot_sched {lot: sched}.
    cap_pm: hard stop per lot in % ×1000 from the lot's entry. Returns (net $, info) — info: stopped lots {lot: (ms, px, q)}, kind."""
    cut, cut2, reent = {}, {}, []
    kept = []
    lots = []
    t, p = tr.t, tr.p
    out1_ms = None
    for k in sorted(tr.ent):
        ems, epx, q, _ = tr.ent[k]
        if k == 1 and out1_ms is not None and out1_ms < ems:
            continue                                  # lot 1 fully out before lot 2 fills -> lot 2 cancelled
        lots.append(k)
        cap = epx * (1 + cap_pm / 100_000)
        i0 = np.searchsorted(t, ems, "right")
        ss = np.full(len(t) - i0, np.inf)
        sc = per_lot_sched.get(k, sched) if per_lot_sched is not None else sched
        for a_ms, px in sc or []:                     # piecewise: each entry replaces the structure stop from its time on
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
                kept += before
                cut[k] = (hms, int(p[h]), rem)
                if k == 0:
                    out1_ms = hms
                if reentry:
                    # one re-entry: a limit sell of the remainder at the lot's own entry price when the price comes back to it (maker fee);
                    # then the base fills of this lot after the re-entry are kept, stopped again only by the cap from the same price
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
                            kept += aft
                            reent.append((k, rem))
                            if c2 is not None and left > 1e-9:
                                cut2[k] = (c2, int(p[r + capx[0]]), left)
                            if k == 0:
                                out1_ms = None if c2 is None else c2
                continue
        kept += exits
        if k == 0:
            out1_ms = max((f[0] for f in exits), default=None)
    net = tr.net_of(kept, cut, lots)
    for k, (ms_, px, q2) in cut2.items():
        net += q2 * (1 - px / tr.ent[k][1]) - fee("stop", q2)
    for k, q2 in reent:
        net -= fee("limit", q2)
    return net, cut, lots


def daily_dd(nets_by_day):
    """drawdown $ (lev 3) and the longest re-high (days) on the daily close curve."""
    ds = sorted(nets_by_day)
    if not ds:
        return 0.0, 0
    d0, d1 = ds[0], ds[-1]
    n = (d1 - d0).days + 1
    v = np.zeros(n)
    for d, x in nets_by_day.items():
        v[(d - d0).days] += x
    c = np.cumsum(v) * MULT
    peak = np.maximum.accumulate(np.r_[0, c])[1:]
    dd = float((peak - c).max())
    longest, cur = 0, 0
    hi = 0.0
    for x in c:
        if x >= hi - 1e-9:
            hi, cur = x, 0
        else:
            cur += 1
            longest = max(longest, cur)
    return dd, longest


def path_ext(tr):
    """МПП / МПУ (engine $) of the position on every tape trade entry .. last exit, TK-856 definition (realized + open lots marked at the
    trade price, minus all fees of the trade), computed from the tick store (TK-856 read the window zips; see TK-858 card)."""
    t, p = tr.t, tr.p.astype(np.float64)
    v = np.zeros(len(t))
    fz = sum(fee(typ, q) for _, _, q, typ in tr.ent.values()) + sum(fee(f[2], f[5] / 1e6) for f in tr.exits)
    for k, (ems, epx, q, _) in tr.ent.items():
        ex = sorted([f for f in tr.exits if f[3] == k])
        rem = np.full(len(t), 0.0)
        real = np.zeros(len(t))
        j0 = np.searchsorted(t, ems, "left")
        rem[j0:] = q
        for f in ex:
            j = np.searchsorted(t, f[0], "right")
            qq = f[5] / 1e6
            rem[j:] -= qq
            real[j:] += qq * (1 - f[4] / epx)
        v += real + np.maximum(rem, 0) * (1 - p / epx)
    v -= fz
    return float(v.max()), float(v.min())
