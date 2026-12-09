#!/usr/bin/env python3
"""TK-955 checks of the trimmed coin-hour files.

  python3 validate955.py full <tk955 out> <rawdir> <sym> <YYYY-MM-DD-HH> [...]   — against tk930/l2 on the kept raw hours
  python3 validate955.py old  <tk955 out> <out csv> [old run dir:kind ...]         — against the TK-930 / TK-943 ±60 s windows

full: tk930/l2.Book (floats, independent code; a fresh Book at every chain break — RefBook) replays the raw orderbook hours from the
      file's replay start (meta seg0); at EVERY
      distinct event time T of the hour the stored view (rows with t < T) is compared with l2's book after rows with t < T:
      best bid, best ask, Σ size and Σ $ of bids >= (1 − 1,5 %)·mid and of asks <= (1 + 1,5 %)·mid, and the level sets themselves.
old:  per old window, every 1 s in [t − 60 s, t + 60 s]: the old file's book (its ±3 % of L) vs the new view, both cut to ±1,5 % of
      the mid, only where that range lies inside the old ±3 % of L. Levels in new only = the new replay started earlier (warmer);
      levels missing in new / sizes differing = errors. Trades: old rows with price > 0 and size > 0 vs new, as multisets.
"""
import collections
import csv
import zlib
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk930"))
sys.path.insert(0, HERE)
import l2  # noqa: E402
import pack955  # noqa: E402
import replay955 as R  # noqa: E402
import window  # noqa: E402

H = 3_600_000
SHARD = tuple(map(int, os.environ["TK955_SHARD"].split("/"))) if os.environ.get("TK955_SHARD") else None  # "i/n": coins with crc32 % n == i


def view_int(b, a, kb, ka):
    """int dicts -> (bb, ba, view bids, view asks) by the IntBook bound rule."""
    if not b or not a:
        return None
    bb, ba = max(b), min(a)
    s = bb + ba
    lo, hi = -((-kb * s) // 2000), (ka * s) // 2000
    return bb, ba, {p: q for p, q in b.items() if p >= lo}, {p: q for p, q in a.items() if p <= hi}


def gap_pieces(ds):
    """l2.load dicts in file order -> [(restart, piece)]: cut before every chain-break message (the IntBook / tk930 l2 chain rule)."""
    out, last_u, cur_u, in_snap, after_snap = [], None, None, False, False
    for d in ds:
        u, pu, sn = d["u"], d["pu"], d["snap"]
        if not len(u):
            continue
        ch = np.ones(len(u), bool)
        ch[1:] = (u[1:] != u[:-1]) | (sn[1:] != sn[:-1])
        cuts = []
        for i in np.flatnonzero(ch).tolist():
            if sn[i]:
                if not in_snap or u[i] != cur_u:
                    after_snap = True
                in_snap, cur_u = True, u[i]
            else:
                if u[i] != cur_u or in_snap:
                    if last_u is not None and pu[i] == pu[i] and pu[i] != last_u and not (after_snap and pu[i] < last_u <= u[i]):
                        cuts.append(i)
                    after_snap = False
                in_snap, cur_u = False, u[i]
            last_u = u[i]
        b = [0] + cuts + [len(u)]
        for j in range(len(b) - 1):
            if b[j + 1] > b[j]:
                out.append((j > 0, {k: v[b[j]: b[j + 1]] for k, v in d.items() if not k.startswith("_")}))
    return out


class RefBook:
    """tk930/l2.Book over gap pieces, restarted (a fresh Book) at every chain break; run(T) applies every row with t < T."""

    def __init__(self, ds):
        self.p, self.j, self.bk, self.gaps = gap_pieces(ds), 0, l2.Book(), []

    def run(self, T):
        while self.j < len(self.p):
            restart, d = self.p[self.j]
            if d["t"][0] >= T:
                break
            if restart and not d.get("_started"):
                self.bk = l2.Book()
                self.gaps.append(int(d["t"][0]))
            d["_started"] = True
            self.bk.run(d, until=T)
            if d["t"][-1] < T:
                self.j += 1
            else:
                break
        return self.bk


def full(out, raw, sym, *hours):
    kb, ka = 1000 - R.VIEW_PM, 1000 + R.VIEW_PM
    tot = collections.Counter()
    for hn in hours:
        meta, c = pack955.read(f"{out}/h/{sym}/{hn}.tk955")
        h, seg0, g = meta["h"], meta["seg0"], meta["g"]
        cols = [(c["bt"], c["bk"].astype(np.int64), c["bp"] * g, c["bq"])]
        pf = f"{out}/h/{sym}/{window_name(h - H)}.tk955"
        if os.path.exists(pf):  # as the reader: the previous hour's file first (CHFT files overlap by a few ms at the hour edge)
            pm, pc_ = pack955.read(pf)
            cols.insert(0, (pc_["bt"], pc_["bk"].astype(np.int64), pc_["bp"] * pm["g"], pc_["bq"]))
        cons = R.ViewReplay(*(np.concatenate([x[i] for x in cols]) for i in range(4)))
        ds = []
        for hh in range(seg0 // H * H, h + H, H):  # warm-up hours (from the same replay start) and the hour itself
            d = l2.load(f"{raw}/{sym}/{window_name(hh)}-orderbook.pq")
            if hh == seg0 // H * H:
                m = d["t"] >= seg0
                d = {k: v[m] for k, v in d.items()}
            ds.append(d)
        rbk = RefBook(ds)
        times = sorted(set(ds[-1]["t"].tolist())) + [h + H]  # the file's first events lie a few ms before h
        if os.environ.get("TK955_EDGE"):  # debug: only the first and last N times of the hour
            k_ = int(os.environ["TK955_EDGE"])
            times = times[:k_] + times[-k_:]
        n, bad = collections.Counter(), []
        for T in times:
            bk = rbk.run(T)
            vb, va = R.trim(*cons.apply(T))
            ref = view_int({int(round(p * R.PX)): int(round(q * R.QX)) for p, q in bk.b.items()},
                           {int(round(p * R.PX)): int(round(q * R.QX)) for p, q in bk.a.items()}, kb, ka)
            n["times"] += 1
            if ref is None:
                n["empty"] += 1
                continue
            bb, ba, rb, ra = ref
            n["best_bid_diff"] += int(not vb or max(vb) != bb)
            n["best_ask_diff"] += int(not va or min(va) != ba)
            n["bid_sum_diff"] += int(sum(vb.values()) != sum(rb.values()) or sum(p * q for p, q in vb.items()) != sum(p * q for p, q in rb.items()))
            n["ask_sum_diff"] += int(sum(va.values()) != sum(ra.values()) or sum(p * q for p, q in va.items()) != sum(p * q for p, q in ra.items()))
            n["level_set_diff"] += int(vb != rb or va != ra)
            if (vb != rb or va != ra) and len(bad) < 10:
                bad.append((T - h, max(vb) if vb else None, bb, min(va) if va else None, ba, len(vb), len(rb), len(va), len(ra)))
        print(sym, hn, dict(n), "rows", len(c["bt"]), "first mismatches (T − hour ms, new bb, ref bb, new ba, ref ba, n levels):", bad)
        tot += n
    print("TOTAL", dict(tot))


def window_name(h):
    import datetime as dt

    x = dt.datetime.fromtimestamp(h / 1000, dt.timezone.utc)
    return f"{x.date().isoformat()}-{x.hour:02d}"


class OldReplay:
    """the TK-930 window format (floats, u_snap checkpoints) — the frames3 / tk930 replay rule."""

    def __init__(self, z):
        self.b = dict(zip(z["init_b_px"].tolist(), z["init_b_q"].tolist()))
        self.a = dict(zip(z["init_a_px"].tolist(), z["init_a_q"].tolist()))
        self.rows = list(zip(z["u_t"].tolist(), z["u_snap"].tolist(), z["u_u"].tolist(), z["u_bid"].tolist(), z["u_px"].tolist(), z["u_qty"].tolist()))
        self.i, self.snap_u = 0, None

    def apply(self, until):
        while self.i < len(self.rows):
            t, snap, u, bid, px, q = self.rows[self.i]
            if t >= until:
                break
            if snap:
                if self.snap_u != u:
                    self.b, self.a, self.snap_u = {}, {}, u
            else:
                self.snap_u = None
            side = self.b if bid else self.a
            if q == 0.0:
                side.pop(px, None)
            else:
                side[px] = q
            self.i += 1
        return self.b, self.a


def old(out, outp, *olds):
    olds = olds or ("/data/tk930/run:tk930", "/data/tk943/win:tk943")
    kb, ka = 1000 - R.VIEW_PM, 1000 + R.VIEW_PM
    M = {}
    for ln in open(f"{out}/meta.jsonl"):
        m = json.loads(ln)
        if m.get("files"):
            M[(m["sym"], int(m["anchor"]))] = m
    rows = []
    for spec in olds:
        root, kind = spec.split(":")
        for ln in open(f"{root}/meta.jsonl"):
            o = json.loads(ln)
            if o.get("status") not in ("ok", "gap") or "t" not in o:
                continue
            key = (o["sym"], int(o["t_sig"] if kind == "tk943" else o["t_in"]))
            if SHARD and zlib.crc32(o["sym"].encode()) % SHARD[1] != SHARD[0]:
                continue
            m = M.get(key)
            if m is None:
                continue
            t, L = int(o["t"]), float(o["L"])
            r = dict(kind=kind, sym=o["sym"], ev=o["ev"], anchor=key[1], t=t, old_status=o["status"], new_status=m["status"])
            if not (m["w0"] <= t - 60_000 and t + 60_000 <= m["w1"]):
                r["result"] = "outside new window"
                rows.append(r)
                continue
            w = window.Window(out, m)
            zo = dict(np.load(f"{root}/w/{o['sym']}-{o['t']}.npz"))
            rep = OldReplay(zo)
            times = list(range(t - 60_000, t + 60_001, 1_000))
            c = collections.Counter()
            for (T, nb, na) in w.book_at(times, raw=True):
                ob, oa = rep.apply(T)
                ref = view_int({int(round(p * R.PX)): int(round(q * R.QX)) for p, q in ob.items()},
                               {int(round(p * R.PX)): int(round(q * R.QX)) for p, q in oa.items()}, kb, ka)
                new = view_int(nb, na, kb, ka)
                if ref is None or new is None:
                    c["no_book"] += 1
                    continue
                bb, ba, rb, ra = ref
                lo, hi = int(round(L * 0.97 * R.PX)), int(round(L * 1.03 * R.PX))
                if min(list(rb) + [bb]) < lo or max(list(ra) + [ba]) > hi or (bb + ba) * kb / 2000 < lo or (bb + ba) * ka / 2000 > hi:
                    c["view_outside_old_band"] += 1
                    continue
                c["compared"] += 1
                _, _, xb, xa = new
                c["best_diff"] += int(new[0] != bb or new[1] != ba)
                c["missing_in_new"] += sum(1 for p in rb if p not in xb) + sum(1 for p in ra if p not in xa)
                c["qty_diff"] += sum(1 for p in rb if p in xb and xb[p] != rb[p]) + sum(1 for p in ra if p in xa and xa[p] != ra[p])
                c["extra_in_new"] += sum(1 for p in xb if p not in rb) + sum(1 for p in xa if p not in ra)
            mo = (zo["tr_px"] > 0) & (zo["tr_qty"] > 0)
            O = collections.Counter(zip(zo["tr_t"][mo].tolist(), np.rint(zo["tr_px"][mo] * R.PX).astype(np.int64).tolist(),
                                        np.rint(zo["tr_qty"][mo] * R.QX).astype(np.int64).tolist()))
            nf = w.old_format(t)
            N = collections.Counter(zip(nf["tr_t"].tolist(), np.rint(nf["tr_px"] * R.PX).astype(np.int64).tolist(), np.rint(nf["tr_qty"] * R.QX).astype(np.int64).tolist()))
            c["tr_old_not_new"] = sum((O - N).values())
            c["tr_new_not_old"] = sum((N - O).values())
            r.update(c)
            r["result"] = "equal" if not (c["best_diff"] or c["missing_in_new"] or c["qty_diff"] or c["tr_new_not_old"]) else "mismatch"
            if r["result"] == "equal" and c["tr_old_not_new"]:
                r["result"] = "equal (old has repeated trade rows)"
            rows.append(r)
    cols = sorted({k for r in rows for k in r}, key=lambda k: (k not in ("kind", "sym", "ev", "anchor", "t", "result"), k))
    with open(outp, "w", newline="") as f:
        wr = csv.DictWriter(f, cols)
        wr.writeheader()
        wr.writerows(rows)
    cnt = collections.Counter((r["kind"], r["result"]) for r in rows)
    print("; ".join(f"{k[0]} {k[1]} {v}" for k, v in sorted(cnt.items())))
    agg = collections.Counter()
    for r in rows:
        for k in ("compared", "view_outside_old_band", "best_diff", "missing_in_new", "qty_diff", "extra_in_new", "tr_old_not_new", "tr_new_not_old"):
            agg[f"{r['kind']}:{k}"] += r.get(k, 0)
    print(dict(agg))


if __name__ == "__main__":
    {"full": full, "old": old}[sys.argv[1]](*sys.argv[2:])
