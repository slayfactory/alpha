#!/usr/bin/env python3
"""TK-955: the 6 «other» old-window mismatches — replay the raw book with the new IntBook from the OLD start hour and from the NEW start
hour, chain-break rule on (clear) / off (keep, the tk930 l2 rule), and count the level-seconds that differ from the old ±60 s window
(validate955 rule: same view, same L ±3 % skip). Raw hours -> RAWD (deleted after). stdout."""
import sys, os, json, datetime, shutil, collections, numpy as np
sys.path[:0] = ["/data/tk955/code/tk930", "/data/tk955/code/tk955"]
import chft, validate955 as V, replay955 as R, window
RAWD = "/data/tk955/raw-diag"
H = 3_600_000
roots = {"tk930": "/data/tk930/run", "tk943": "/data/tk943/win"}
kb, ka = 1000 - R.VIEW_PM, 1000 + R.VIEW_PM
hn = lambda h: datetime.datetime.fromtimestamp(h / 1000, datetime.UTC).strftime("%Y-%m-%d-%H")
M = {}
for l in open("/data/tk955/win/meta.jsonl"):
    m = json.loads(l); M[(m["sym"], int(m["anchor"]))] = m


def raw(sym, h):
    p = f"{RAWD}/{sym}-{hn(h)}.pq"
    if not os.path.exists(p):
        st, _ = chft.fetch(sym, hn(h)[:10], int(hn(h)[11:]), "orderbook", p)
        assert st == "ok", (sym, hn(h), st)
    return p


def books(sym, h0, times, gap_clear):
    """IntBook over raw hours h0.. -> full (b, a) copies at each T (messages with t < T)."""
    bk = R.IntBook(restart_on_gap=gap_clear)
    out, ti = [], 0
    for h in range(h0, times[-1] + 1, H):
        d = R.load_book(raw(sym, h))
        ix = R.messages(d)
        t, sn, u, pu, bid, p, q = d["t"].tolist(), d["snap"].tolist(), d["u"].tolist(), d["pu"].tolist(), d["bid"].tolist(), d["p"].tolist(), d["q"].tolist()
        for i0, i1 in zip(ix[:-1].tolist(), ix[1:].tolist()):
            while ti < len(times) and t[i0] >= times[ti]:
                out.append((dict(bk.b), dict(bk.a))); ti += 1
            bk.message(t[i0], sn[i0], u[i0], pu[i0], bid[i0:i1], p[i0:i1], q[i0:i1])
    while ti < len(times):
        out.append((dict(bk.b), dict(bk.a))); ti += 1
    return out, bk.gaps, bk.snaps


def diff(ref, new):
    if ref is None or new is None:
        return None
    bb, ba, rb, ra = ref
    _, _, xb, xa = new
    return (int(new[:2] != ref[:2]), sum(p not in xb for p in rb) + sum(p not in xa for p in ra),
            sum(p not in rb for p in xb) + sum(p not in ra for p in xa), sum(xb[p] != rb[p] for p in rb if p in xb) + sum(xa[p] != ra[p] for p in ra if p in xa))


for c in [l.split() for l in open("/data/tk955/win-old-mismatch.txt") if l.endswith("-> other\n")]:
    kind, sym, anchor, t = c[0], c[1], int(c[2]), int(c[4])
    m = M[(sym, anchor)]
    o = next(json.loads(l) for l in open(f"{roots[kind]}/meta.jsonl") if f'"{sym}"' in l and json.loads(l).get("t") == t)
    L = float(o["L"])
    h_old = int(datetime.datetime.strptime(o["hours"][0], "%Y-%m-%d-%H").replace(tzinfo=datetime.UTC).timestamp() * 1000)
    h_new = (int(m["w0"]) + m["cov"]["replay_start_rel_w0"]) // H * H
    times = list(range(t - 60000, t + 60001, 1000))
    rep = V.OldReplay(dict(np.load(f"{roots[kind]}/w/{sym}-{t}.npz")))
    old = []
    for T in times:
        ob, oa = rep.apply(T)
        old.append(V.view_int({int(round(p * R.PX)): int(round(q * R.QX)) for p, q in ob.items()}, {int(round(p * R.PX)): int(round(q * R.QX)) for p, q in oa.items()}, kb, ka))
    lo, hi = int(round(L * 0.97 * R.PX)), int(round(L * 1.03 * R.PX))
    keep = [r is not None and not (min(list(r[2]) + [r[0]]) < lo or max(list(r[3]) + [r[1]]) > hi or (r[0] + r[1]) * kb / 2000 < lo or (r[0] + r[1]) * ka / 2000 > hi) for r in old]
    win = [V.view_int(nb, na, kb, ka) for (_, nb, na) in window.Window("/data/tk955/win", m).book_at(times, raw=True)]
    print(f"== {kind} {sym} t {hn(t)} {t} | old start {hn(h_old)} new start {hn(h_new)} | compared secs {sum(keep)}")
    for name, h0, gc in (("new engine, OLD start, break=clear", h_old, True), ("new engine, OLD start, break=keep (tk930 rule)", h_old, False),
                         ("new engine, NEW start, break=clear", h_new, True), ("new engine, NEW start, break=keep (tk930 rule)", h_new, False)):
        bs, gaps, snaps = books(sym, h0, times, gc)
        vs = [V.view_int(b, a, kb, ka) for b, a in bs]
        vo = collections.Counter(); vw = collections.Counter()
        for k, r, v, w in zip(keep, old, vs, win):
            if not k: continue
            for lab, x in zip(("best", "missing", "extra", "qty"), diff(r, v) or (0, 0, 0, 0)): vo[lab] += x
            for lab, x in zip(("best", "missing", "extra", "qty"), diff(w, v) or (0, 0, 0, 0)): vw[lab] += x
        print(f"  {name:48s} vs OLD {dict(vo)} | vs NEW window {dict(vw)} | breaks {[hn(g)[11:] + datetime.datetime.fromtimestamp(g / 1000, datetime.UTC).strftime(':%M:%S') for g in gaps][:6]} snaps {len(snaps)}")
    sys.stdout.flush()
shutil.rmtree(RAWD, ignore_errors=True)
