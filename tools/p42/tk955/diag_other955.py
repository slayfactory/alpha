#!/usr/bin/env python3
"""TK-955: the 6 «other» old-window mismatches -> per case: replay starts (new vs old), the differing levels (side, bps from mid,
qty, seconds), the last update of each level in the old and the new stream. stdout."""
import sys, json, datetime, collections, numpy as np
sys.path[:0] = ["/data/tk955/code/tk930", "/data/tk955/code/tk955"]
import validate955 as V, window, replay955 as R
CASES = [l.split() for l in open("/data/tk955/win-old-mismatch.txt") if l.endswith("-> other\n")]
roots = {"tk930": "/data/tk930/run", "tk943": "/data/tk943/win"}
M = {}
for l in open("/data/tk955/win/meta.jsonl"):
    m = json.loads(l); M[(m["sym"], int(m["anchor"]))] = m
ts = lambda x: datetime.datetime.utcfromtimestamp(x / 1000).strftime("%m-%d %H:%M:%S.%f")[:-3]
def z_min_max(root, sym, t):
    z = np.load(f"{root}/w/{sym}-{t}.npz"); return f"{z['u_px'].min():g}..{z['u_px'].max():g}"
kb, ka = 1000 - R.VIEW_PM, 1000 + R.VIEW_PM
for c in CASES:
    kind, sym, anchor, t = c[0], c[1], int(c[2]), int(c[4])
    m = M[(sym, anchor)]
    o = next(json.loads(l) for l in open(f"{roots[kind]}/meta.jsonl") if f'"{sym}"' in l and json.loads(l).get("t") == t)
    ns = int(m["w0"]) + m["cov"]["replay_start_rel_w0"]
    os_ = int(datetime.datetime.strptime(o["hours"][0], "%Y-%m-%d-%H").replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)
    print(f"== {kind} {sym} t {ts(t)} | new start {ts(ns)} (t{(ns - t) / 6e4:+.0f} min) | old start {ts(os_)} (t{(os_ - t) / 6e4:+.0f} min)"
          f" | old hours {o['hours']} gaps {o.get('gaps_total')} snaps {o.get('snaps_in_window')} | new gaps {m['cov']['gaps_in_window']} status {m['status']}")
    L = float(o["L"]); print(f"  L {L} old u rows px {z_min_max(roots[kind], sym, t)}")
    w = window.Window("/data/tk955/win", m)
    z = dict(np.load(f"{roots[kind]}/w/{sym}-{t}.npz")); rep = V.OldReplay(z)
    upx = np.rint(z["u_px"] * R.PX).astype(np.int64); ibp = set(np.rint(z["init_b_px"] * R.PX).astype(np.int64).tolist()); iap = set(np.rint(z["init_a_px"] * R.PX).astype(np.int64).tolist())
    D = collections.defaultdict(list)
    for (T, nb, na) in w.book_at(list(range(t - 60000, t + 60001, 1000)), raw=True):
        ob, oa = rep.apply(T)
        ref = V.view_int({int(round(p * R.PX)): int(round(q * R.QX)) for p, q in ob.items()}, {int(round(p * R.PX)): int(round(q * R.QX)) for p, q in oa.items()}, kb, ka)
        new = V.view_int(nb, na, kb, ka)
        if ref is None or new is None: continue
        bb, ba, rb, ra = ref
        lo, hi = int(round(L * 0.97 * R.PX)), int(round(L * 1.03 * R.PX))
        if min(list(rb) + [bb]) < lo or max(list(ra) + [ba]) > hi or (bb + ba) * kb / 2000 < lo or (bb + ba) * ka / 2000 > hi:
            continue  # the validate955 rule: the old view leaves the old L ±3 % band
        mid = (ref[0] + ref[1]) / 2
        if new[:2] != ref[:2]: print(f"  best diff at {ts(T)}: old {ref[0]}/{ref[1]} new {new[0]}/{new[1]}")
        for side, rs, ns_ in (("bid", ref[2], new[2]), ("ask", ref[3], new[3])):
            for p in set(rs) ^ set(ns_):
                D[(side, p, "old only" if p in rs else "new only")].append((T, (p / mid - 1) * 1e4, rs.get(p, ns_.get(p))))
    for (side, p, who), L in sorted(D.items(), key=lambda kv: (kv[0][2], kv[0][0], kv[0][1])):
        bp = [b for _, b, _ in L]
        ol = z["u_t"][(upx == p) & (z["u_bid"] == (side == "bid")) & (z["u_t"] < L[-1][0])]
        sel = (w.bp == p) & (w.bk == (1 if side == "bid" else 0)) & (w.bt < L[-1][0])
        nl = w.bt[sel]
        print(f"  {who:8s} {side} {p / R.PX:.8g} {min(bp):+.0f}..{max(bp):+.0f} bps qty {L[0][2] / R.QX:g} secs {len(L)} [{ts(L[0][0])}..{ts(L[-1][0])}]"
              f" | old: in init {p in (ibp if side == 'bid' else iap)}, last upd {ts(ol[-1]) if len(ol) else '-'} | new: last row {ts(nl[-1]) if len(nl) else '-'} q {int(w.bq[sel][-1]) / R.QX if len(nl) else '-'}")
