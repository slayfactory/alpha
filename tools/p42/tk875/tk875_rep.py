#!/usr/bin/env python3
"""TK-875 part B (H11): after a winning base trade on a coin — how often does the same coin give another signal, taken / not taken, within 1 h / 1 d / 3 d, vs other coins at the same time.
  python3 -I tk875_rep.py → /data/tk875/out/rep.md, rep_events.csv   (inputs: cand.csv from tk875_cand.py, in/trades.csv)
Definitions (fixed before reading P&L of the not-taken):
  signal = a row of the TK-867 signals-only dump (one per signal minute of a coin-level); episode = signals of one (coin, level price) with gaps <= 60 min.
  taken episode = contains one of the 436 base entries.  Not-taken signal reasons (in order): coin in position · 3 positions open (never occurs) · entry rejected zone / beyond / stale (engine entryrej) · same level traded earlier (coin free) · other.
  event = a winning base trade (usd > 0, exit te).  For W in 1 h / 24 h / 72 h: N_same = episodes on the coin whose first signal is in (te, te+W] (taken or not);
  control = the mean of the same count over the OTHER coins of the candidate universe (coins with >= 1 candidate in the same half) in the same absolute window.
"""
import csv, collections, datetime as dt, os
import numpy as np, pandas as pd
R = "/data/tk875"; O = R + "/out"; os.makedirs(O, exist_ok=True)
c = pd.read_csv(R + "/cand.csv"); t = pd.read_csv(R + "/in/trades.csv")
t["usd"] = t.usd5; t["win"] = t.usd > 0; t["stop"] = t.kind == "stop"
A1_HI = pd.Timestamp("2026-07-01", tz="UTC").value // 10**6; F_LO = pd.Timestamp("2026-11-25", tz="UTC").value // 10**6
half = lambda x: np.where(x < A1_HI, "A1", np.where(x < F_LO, "A2", "F"))
c["half"] = half(c.sig_ms.values); t["half"] = half(t.ent_ms.values)
# reasons for not-taken
byc = {k: v for k, v in t.groupby("sym")}
why = []
for r in c.itertuples():
    if r.taken: why.append("taken"); continue
    tt = byc.get(r.sym)
    inpos = tt is not None and ((tt.ent_ms <= r.sig_ms) & (r.sig_ms < tt.ext_ms)).any()
    nopen = ((t.ent_ms <= r.sig_ms) & (r.sig_ms < t.ext_ms)).sum()
    same = tt is not None and ((tt.sig_ms < r.sig_ms) & ((tt.L - r.level_px).abs() < 1e-9 * max(1, r.level_px) * 1e3)).any()
    if inpos: why.append("coin in position")
    elif nopen >= 3: why.append("3 positions open")
    elif isinstance(r.rej, str) and r.rej: why.append("rejected: " + r.rej)
    elif same: why.append("same level traded earlier")
    else: why.append("other")
c["why"] = why
# episodes
c = c.sort_values(["sym", "level_px", "sig_ms"]).reset_index(drop=True)
ep = np.zeros(len(c), int); k = 0
for i in range(len(c)):
    if i == 0 or c.sym[i] != c.sym[i - 1] or c.level_px[i] != c.level_px[i - 1] or c.sig_ms[i] - c.sig_ms[i - 1] > 3600_000: k += 1
    ep[i] = k
c["ep"] = ep
E = c.groupby("ep").agg(sym=("sym", "first"), level_px=("level_px", "first"), t0=("sig_ms", "min"), n_sig=("sig_ms", "size"), taken=("taken", "max"), half=("half", "first"),
                        whys=("why", lambda s: "|".join(sorted(set(s))))).reset_index()
out = []; P = out.append
P("## Candidate stream (source: TK-867 signals-only dump `/data/tk867/cells/dump/<w>/c0/short-sigsx.csv`, owned days of TK-856, entry rejections from `/data/tk861/b25/hist/<w>/b25/short-entryrej.csv`)\n")
P("| half | signals | taken (= base entries) | not taken: coin in position | rejected zone / beyond / stale | same level traded earlier | other | 3 positions open |\n|---|---|---|---|---|---|---|---|")
for h in ("A1", "A2", "F", "ALL"):
    s = c[(c.half == h) | (h == "ALL")]; w = s.why.value_counts()
    P("| %s | %d | %d | %d | %d / %d / %d | %d | %d | %d |" % (h, len(s), w.get("taken", 0), w.get("coin in position", 0), w.get("rejected: zone", 0), w.get("rejected: beyond", 0), w.get("rejected: stale", 0), w.get("same level traded earlier", 0), w.get("other", 0), w.get("3 positions open", 0)))
P("\nEpisodes (signals of one coin-level with gaps ≤ 60 min): %d, taken %d, not taken %d (%s)." % (len(E), E.taken.sum(), (1 - E.taken).sum(), "; ".join("%s %d" % (k_, v) for k_, v in E[E.taken == 0].whys.value_counts().items())))
# events
wins = t[t.win].copy()
U = {h: sorted(set(c[c.half == h].sym)) for h in ("A1", "A2", "F")}
rows = []
Es = {k_: v for k_, v in E.groupby("sym")}
Sg = {k_: v for k_, v in c.groupby("sym")}
def n_ep(sym, a, b):
    e = Es.get(sym)
    if e is None: return 0, 0, 0
    m = e[(e.t0 > a) & (e.t0 <= b)]
    return len(m), int(m.taken.sum()), int((1 - m.taken).sum())
def n_same(sym, lvl, a, b):  # not-taken «same level traded earlier» signals, collapsed by 10 min
    s = Sg.get(sym)
    if s is None: return 0
    m = s[(s.sig_ms > a) & (s.sig_ms <= b) & (s.why == "same level traded earlier")].sig_ms.values
    if len(m) == 0: return 0
    return 1 + int((np.diff(m) > 600_000).sum())
for r in wins.itertuples():
    for nm, W in (("1h", 3600_000), ("24h", 86400_000), ("72h", 3 * 86400_000)):
        a, b = r.ext_ms, r.ext_ms + W
        if b > pd.Timestamp("2026-12-05", tz="UTC").value // 10**6: continue
        own = n_ep(r.sym, a, b)
        oth = [n_ep(s, a, b) for s in U[r.half if r.half != "F" else "A2"] if s != r.sym]
        ctl = np.mean([x[0] for x in oth]) if oth else np.nan
        ctl_nt = np.mean([x[2] for x in oth]) if oth else np.nan
        ctl_t = np.mean([x[1] for x in oth]) if oth else np.nan
        rows.append(dict(i=r.i, sym=r.sym, half=r.half, w=nm, usd=r.usd, ep_own=own[0], ep_taken=own[1], ep_nt=own[2], ctl_ep=ctl, ctl_taken=ctl_t, ctl_nt=ctl_nt, same_nt=n_same(r.sym, None, a, b)))
ev = pd.DataFrame(rows); ev.to_csv(O + "/rep_events.csv", index=False)
P("\n## After a winning trade (246 wins; windows past 05.12 dropped): episodes on the same coin vs the mean of the other coins of the universe in the same absolute window\n")
P("| half | W | wins | same coin: episodes (taken + not) per win | other coins: per coin | ratio | same coin taken / win | other taken / coin | same coin NOT taken / win | other NOT taken / coin | same-level re-signals not taken / win |\n|---|---|---|---|---|---|---|---|---|---|---|")
for h in ("A1", "A2", "F", "ALL"):
    for w_ in ("1h", "24h", "72h"):
        s = ev[((ev.half == h) | (h == "ALL")) & (ev.w == w_)]
        if len(s) == 0: continue
        P("| %s | %s | %d | %.3f | %.3f | %.2f | %.3f | %.3f | %.3f | %.3f | %.3f |" % (h, w_, len(s), s.ep_own.mean(), s.ctl_ep.mean(), s.ep_own.mean() / s.ctl_ep.mean(), s.ep_taken.mean(), s.ctl_taken.mean(), s.ep_nt.mean(), s.ctl_nt.mean(), s.same_nt.mean()))
# the same after a stop / loss for contrast
P("\n## Same table after a STOP (35) and after a non-stop loss (155), A1 + A2 + F pooled\n")
P("| after | W | events | same coin episodes / event | other coins per coin | ratio | same coin not taken / event |\n|---|---|---|---|---|---|---|")
def events_for(mask, label):
    rr = []
    for r in t[mask].itertuples():
        for nm, W in (("1h", 3600_000), ("24h", 86400_000), ("72h", 3 * 86400_000)):
            a, b = r.ext_ms, r.ext_ms + W
            if b > pd.Timestamp("2026-12-05", tz="UTC").value // 10**6: continue
            own = n_ep(r.sym, a, b); oth = [n_ep(s, a, b) for s in U[r.half if r.half != "F" else "A2"] if s != r.sym]
            rr.append(dict(w=nm, ep_own=own[0], ep_nt=own[2], ctl=np.mean([x[0] for x in oth])))
    z = pd.DataFrame(rr)
    for w_ in ("1h", "24h", "72h"):
        s = z[z.w == w_]
        P("| %s | %s | %d | %.3f | %.3f | %.2f | %.3f |" % (label, w_, len(s), s.ep_own.mean(), s.ctl.mean(), s.ep_own.mean() / s.ctl.mean(), s.ep_nt.mean()))
events_for(t.stop, "stop"); events_for((~t.win) & (~t.stop), "loss (non-stop)"); events_for(t.win, "win")
# not-taken episodes after wins: list size per type
P("\n## Not-taken candidates after a win on the same coin within 72 h (the pool H11 would act on)\n")
pool = []
for r in wins.itertuples():
    s = Sg.get(r.sym)
    if s is None: continue
    m = s[(s.sig_ms > r.ext_ms) & (s.sig_ms <= r.ext_ms + 3 * 86400_000) & (s.taken == 0) & (s.why != "coin in position")]
    for x in m.itertuples(): pool.append(dict(win_i=r.i, sym=r.sym, half=x.half, sig_ms=x.sig_ms, since_win_h=(x.sig_ms - r.ext_ms) / 3600_000, why=x.why, level_px=x.level_px, dist=x.dist, natr=x.natr, ep=x.ep))
pool = pd.DataFrame(pool); pool.to_csv(O + "/rep_pool.csv", index=False)
if len(pool):
    P("| why not taken | signals | episodes | coins | A1 / A2 / F signals | within 1 h / 24 h / 72 h (signals) |\n|---|---|---|---|---|---|")
    for w_, g in pool.groupby("why"):
        P("| %s | %d | %d | %d | %d / %d / %d | %d / %d / %d |" % (w_, len(g), g.ep.nunique(), g.sym.nunique(), (g.half == "A1").sum(), (g.half == "A2").sum(), (g.half == "F").sum(), (g.since_win_h <= 1).sum(), (g.since_win_h <= 24).sum(), len(g)))
open(O + "/rep.md", "w", encoding="utf-8").write("\n".join(out) + "\n")
print("\n".join(out))
