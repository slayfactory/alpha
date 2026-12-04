import sys, numpy as np
sys.path.insert(0, "/data/p42-tk858/code"); sys.path.insert(0, "/data/p42-tk816/code")
import lib858 as L, s_model as S
MIN = 60000
T = L.load()
c = dict(n=0, m15=0, gap=0, ret_ok=0, last_ok=0, both=0)
oimax, oimax_px = [], []
ex = []
for tr in T:
    t, p, e1 = tr.t, tr.p, tr.e1
    i0 = int(np.searchsorted(t, tr.ent[0][0], "left")); tt, pp = t[i0:], p[i0:]
    if not len(pp): continue
    c["n"] += 1
    rm = np.maximum.accumulate(pp); newmax = np.r_[True, rm[1:] > rm[:-1]]; idx = np.nonzero(newmax)[0]
    if rm[-1] >= e1 * 1.015: c["m15"] += 1
    g = r = l = b = False
    for n, j in enumerate(idx):
        M = rm[j]
        if M < e1 * 1.015: continue
        tchk = tt[j] + 15 * MIN; nxt = idx[n + 1] if n + 1 < len(idx) else len(tt)
        if nxt < len(tt) and tt[nxt] <= tchk: continue
        k = int(np.searchsorted(tt, tchk, "left"))
        if k >= len(tt): break
        g = True
        ro = pp[j:k].min() > M - 0.4 * (M - e1); lo = pp[k - 1] >= e1 * 1.015
        r |= ro; l |= lo; b |= ro and lo
        if len(ex) < 6: ex.append((tr.i, tr.sym, round((M/e1-1)*100,2), round((pp[j:k].min()/e1-1)*100,2), round((pp[k-1]/e1-1)*100,2), (tt[j]-tr.ent[0][0])//MIN))
    c["gap"] += g; c["ret_ok"] += r; c["last_ok"] += l; c["both"] += b
    # S8 diag: OI change while lot 1 open (to last_ms)
    s = S.oi_series(tr.sym, tr.ent[0][0] - 86_400_000, tr.last_ms)
    ts = np.array([x[0] for x in s]); oi = np.array([x[1] for x in s])
    j0 = np.searchsorted(ts, tr.ent[0][0], "right") - 1
    if j0 < 0 or j0 + 1 >= len(ts): oimax.append(np.nan); oimax_px.append(np.nan); continue
    sel = (ts > ts[j0]) & (ts <= tr.last_ms)
    ch = oi[sel] / oi[j0] - 1
    kk = np.searchsorted(t, ts[sel], "right") - 1
    px = np.where(kk >= 0, p[np.clip(kk, 0, None)], 0) / e1 - 1
    oimax.append(ch.max() if len(ch) else np.nan)
    m = px >= 0.015
    oimax_px.append(ch[m].max() if m.any() else np.nan)
print(c); print("examples (i, sym, M%, min%, last%, tM min):", ex)
a = np.array(oimax); b = np.array(oimax_px)
print("OI max chg while open: n", np.isfinite(a).sum(), "q50/90/max", np.nanpercentile(a, [50, 90]), np.nanmax(a), ">=2%:", (a >= 0.02).sum())
print("OI max chg at px>=+1.5%: n", np.isfinite(b).sum(), ">=2%:", (b >= 0.02).sum(), "q50", np.nanpercentile(b, 50))
