#!/usr/bin/env python3
"""TK-955: read the data of one setup window from the coin-hour files (`<root>/h/<sym>/<YYYY-MM-DD-HH>.tk955`).

Each hour file starts with a keyframe (reset + the whole ±1,5 % view of the mid at the hour start), then the view's changes in file
order (bt, bk: 0 ask / 1 bid / 2 reset, bp in ticks of g·1e-8, bq in 1e-3), the clean trades (tt, tid, tp ticks, tq, tbm) and the
liquidations (lt, lsell, lp / lavg 1e-8, lq / llast / lfill 1e-3, lfilled).

  w = Window(root, meta)            # meta = a line of <root>/meta.jsonl
  w.book_at([T1, T2, …])            # -> [(T, bids {px: qty}, asks {px: qty}), …] floats, after every row with t < T
  w.old_format(t)                   # the TK-930 ±60 s window dict around t (init_*, u_*, tr_*, norm*), floats — TK-930 / TK-950 readers
  w.trades / w.liqs                 # dicts of float arrays over [w0, w1]
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pack955  # noqa: E402

WIN = 60_000


def load_hours(root, names):
    """-> (book rows t, k, p (1e-8 units), q (1e-3 units); trades; liqs; metas), concatenated in hour order."""
    B, T, L, M = [], [], [], []
    for n in names:
        meta, c = pack955.read(f"{root}/h/{n}")
        g = meta["g"]
        B.append((c["bt"], c["bk"], c["bp"] * g, c["bq"]))
        if "tt" in c:
            T.append(dict(t=c["tt"], id=c["tid"], p=c["tp"] * g, q=c["tq"], bm=c["tbm"].astype(bool)))
        if "lt" in c:
            L.append({k[1:]: v for k, v in c.items() if k.startswith("l")})
        M.append(meta)
    cat = lambda parts: {k: np.concatenate([p[k] for p in parts]) for k in parts[0]} if parts else None  # noqa: E731
    book = tuple(np.concatenate([b[i] for b in B]) for i in range(4)) if B else tuple(np.zeros(0, np.int64) for _ in range(4))
    return book, cat(T), cat(L), M


class Window:
    def __init__(self, root, meta):
        self.meta = meta
        self.w0, self.w1 = int(meta["w0"]), int(meta["w1"])
        (self.bt, self.bk, self.bp, self.bq), tr, lq, self.hours = load_hours(root, meta["files"])
        self.px, self.qx = (self.hours[0]["px"], self.hours[0]["qx"]) if self.hours else (10 ** 8, 10 ** 3)
        self.trades = self._cut(tr)
        self.liqs = self._cut(lq)
        nf = f"{root}/n/{meta['sym']}-{meta['anchor']}.npz"
        self.norm = dict(np.load(nf)) if os.path.exists(nf) else {}

    def _cut(self, d):
        if d is None:
            return None
        m = (d["t"] >= self.w0) & (d["t"] <= self.w1)
        out = {k: v[m] for k, v in d.items()}
        for k in ("p", "avg"):
            if k in out:
                out[k] = out[k] / self.px
        for k in ("q", "last", "fill"):
            if k in out:
                out[k] = out[k] / self.qx
        return out

    def book_at(self, times, raw=False):
        """the view after every row with t < T (file order, the tk930/l2 rule); floats (raw=True: int units); copies."""
        b, a, out = {}, {}, []
        rows = zip(self.bt.tolist(), self.bk.tolist(), self.bp.tolist(), self.bq.tolist())
        nxt = next(rows, None)
        for T in times:
            while nxt is not None and nxt[0] < T:
                _, k, p, q = nxt
                if k == 2:
                    b.clear()
                    a.clear()
                else:
                    side = b if k == 1 else a
                    if q == 0:
                        side.pop(p, None)
                    else:
                        side[p] = q
                nxt = next(rows, None)
            if raw:
                out.append((T, dict(b), dict(a)))
            else:
                out.append((T, {p / self.px: q / self.qx for p, q in b.items()}, {p / self.px: q / self.qx for p, q in a.items()}))
        return out

    def old_format(self, t, win=WIN):
        """TK-930 window format around t: the book at t − win (the ±1,5 % view), every view change with t − win <= t_row <= t + win as
        u_* rows (a reset becomes deletions of the levels held then; u_snap False, u_u 0), trades in [t − win, t + win], the normals."""
        _, b, a = self.book_at([t - win], raw=True)[0]
        z = {}
        for k, side in (("b", b), ("a", a)):
            ps = sorted(side)
            z[f"init_{k}_px"] = np.array(ps, dtype=np.float64) / self.px
            z[f"init_{k}_q"] = np.array([side[p] for p in ps], dtype=np.float64) / self.qx
        held = {1: set(b), 0: set(a)}
        T, BID, PX, Q = [], [], [], []
        for t_, k, p, q in zip(self.bt.tolist(), self.bk.tolist(), self.bp.tolist(), self.bq.tolist()):
            if not (t - win <= t_ <= t + win):
                continue
            if k == 2:
                for s in (1, 0):
                    for x in sorted(held[s]):
                        T.append(t_), BID.append(s == 1), PX.append(x), Q.append(0)
                    held[s] = set()
                continue
            T.append(t_), BID.append(k == 1), PX.append(p), Q.append(q)
            if q:
                held[k].add(p)
            else:
                held[k].discard(p)
        z.update(u_t=np.array(T, np.int64), u_snap=np.zeros(len(T), bool), u_u=np.zeros(len(T)), u_bid=np.array(BID, bool),
                 u_px=np.array(PX, np.float64) / self.px, u_qty=np.array(Q, np.float64) / self.qx)
        tr = self.trades
        if tr is None:
            z.update(tr_t=np.zeros(0, np.int64), tr_px=np.zeros(0), tr_qty=np.zeros(0), tr_bm=np.zeros(0, bool))
        else:
            m = (tr["t"] >= t - win) & (tr["t"] <= t + win)
            z.update(tr_t=tr["t"][m], tr_px=tr["p"][m], tr_qty=tr["q"][m], tr_bm=tr["bm"][m])
        z.update(self.norm)
        return z
