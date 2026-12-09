#!/usr/bin/env python3
"""TK-955: for an old window with no chain break — at each compared second, the raw last update (t, qty) of every level the old view
lacks (new only) and the earliest last update among the levels the old view has -> is there one start time S that explains the old book
(every new-only level last set before S, every old level set at or after S)? args: kind sym t rawdir. stdout."""
import sys, glob, json, datetime, numpy as np
sys.path[:0] = ["/data/tk955/code/tk930", "/data/tk955/code/tk955"]
import validate955 as V, replay955 as R
kind, sym, t, rawd = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
root = {"tk930": "/data/tk930/run", "tk943": "/data/tk943/win"}[kind]
ts = lambda x: datetime.datetime.fromtimestamp(x / 1000, datetime.UTC).strftime("%m-%d %H:%M:%S.%f")[:-3]
kb, ka = 1000 - R.VIEW_PM, 1000 + R.VIEW_PM
ds = [R.load_book(p) for p in sorted(glob.glob(f"{rawd}/{sym}-*.pq"))]
T_, B_, P_, Q_ = (np.concatenate([d[k] for d in ds]) for k in ("t", "bid", "p", "q"))
print(sym, t, "raw rows", len(T_), ts(T_[0]), "..", ts(T_[-1]))
L = next(json.loads(l)['L'] for l in open(f'{root}/meta.jsonl') if f'"{sym}"' in l and json.loads(l).get('t') == t)
lo, hi = int(round(float(L) * 0.97 * R.PX)), int(round(float(L) * 1.03 * R.PX))
rep = V.OldReplay(dict(np.load(f"{root}/w/{sym}-{t}.npz")))
lo_new, hi_old = 0, 10 ** 18
b, a, last, n0, nbest = {}, {}, {}, 0, 0
Bl, Pl, Ql, Tl = B_.tolist(), P_.tolist(), Q_.tolist(), T_.tolist()
for T in range(t - 60000, t + 60001, 1000):
    n = int(np.searchsorted(T_, T))  # rows with t < T (file order = time order within the replay)
    for i in range(n0, n):
        side = b if Bl[i] else a
        if Ql[i]:
            side[Pl[i]] = Ql[i]
        else:
            side.pop(Pl[i], None)
        last[(Bl[i], Pl[i])] = Tl[i]
    n0 = n
    ob, oa = rep.apply(T)
    ref = V.view_int({int(round(p * R.PX)): int(round(q * R.QX)) for p, q in ob.items()}, {int(round(p * R.PX)): int(round(q * R.QX)) for p, q in oa.items()}, kb, ka)
    new = V.view_int(b, a, kb, ka)
    if ref is None or new is None: continue
    if min(list(ref[2]) + [ref[0]]) < lo or max(list(ref[3]) + [ref[1]]) > hi or (ref[0] + ref[1]) * kb / 2000 < lo or (ref[0] + ref[1]) * ka / 2000 > hi:
        continue  # the validate955 rule: the old view leaves the old L ±3 % band (old rows are cut to that band)
    extra = [last[(1, p)] for p in new[2] if p not in ref[2]] + [last[(0, p)] for p in new[3] if p not in ref[3]]
    have = [last[(1, p)] for p in ref[2] if p in new[2]] + [last[(0, p)] for p in ref[3] if p in new[3]]
    miss = [p for p in ref[2] if p not in new[2]] + [p for p in ref[3] if p not in new[3]]
    if new[:2] != ref[:2]: nbest += 1; print(f'  {ts(T)} best differs (old {ref[0]}/{ref[1]}, new {new[0]}/{new[1]}): view bounds differ, not used for S')
    elif extra: lo_new = max(lo_new, max(extra))
    if have: hi_old = min(hi_old, min(have))
    if extra or miss: print(f"  {ts(T)} new-only {len(extra)} last set {ts(min(extra)) if extra else '-'}..{ts(max(extra)) if extra else '-'} | old-only {len(miss)} | old levels earliest last set {ts(min(have))}")
print(f"RESULT {sym} {t}: latest last-set of a new-only level {ts(lo_new) if lo_new else '-'}; earliest last-set of an old level {ts(hi_old)}; one start S in between explains it: {lo_new < hi_old}")
