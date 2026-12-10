#!/usr/bin/env python3
"""TK-979 Fable audit — descriptive cuts of the 250-ms batch records (/data/tk979/out), nothing new is traded.
Per signal unless said; fresh coin-days; X* = 12 500 $. «dec» = exit-side price vs the DECISION print (slip + fixed hold) — not tradable.
«fill» = gross after the 250-ms taker fill (tradable, before 7 bps fees)."""
import datetime as dt
import sys

import numpy as np

sys.path.insert(0, "/data/tk979/code/tools/p42/tk979")
import read as R  # noqa: E402

A, syms, _ = R.load("/data/tk979/out")
sym_a = np.array(syms)
excl = set()
for ln in open("/data/tk979/tk977-cd.txt").read().split():
    s, d_ = ln.split("/")
    excl.add((s, (dt.date.fromisoformat(d_) - dt.date(1970, 1, 1)).days))
fresh = np.array([x not in excl for x in zip(sym_a[A["coin"]], A["day"])])
mon = R.month_of(A["day"])
yr = np.array([x[:4] for x in mon])
src = A["src"]
fx = A["fix"].astype(np.float64)
fx[fx <= -8.99] = np.where(np.isfinite(fx[fx <= -8.99]), fx[fx <= -8.99], np.nan)
tot = A["slip"][:, None] + fx
P = print
rng = np.random.default_rng(7)


def f(x):
    return f"{x:+.1f}"


def desc(x):
    x = x[np.isfinite(x)]
    if not len(x):
        return "—"
    return f"n {len(x)} · Σ {x.sum():+,.0f} · mean {x.mean():+.1f} · med {np.median(x):+.1f}"


trig = (src == 1) & (A["zx"] == 2) & fresh
pool = (src == 2) & fresh & (A["dprev"][:, 2] > 10_000)
op = R.one_pos(A, trig, 0)

P("## 0. Identity with the read (V1t X*, one position, cell P selection)")
P(f"n {op.sum()}; dec mean 2 s / 5 min / 30 min: {f(np.nanmean(tot[op,0]))} / {f(np.nanmean(tot[op,2]))} / {f(np.nanmean(tot[op,3]))}; "
  f"median {f(np.nanmedian(tot[op,0]))} / {f(np.nanmedian(tot[op,2]))} / {f(np.nanmedian(tot[op,3]))}")
P(f"per signal (no one-position): n {trig.sum()}; kind-0 share cell P {np.mean(A['kind'][trig,0]==0):.3f}; dec mean {f(np.nanmean(tot[trig,0]))} / {f(np.nanmean(tot[trig,2]))} / {f(np.nanmean(tot[trig,3]))}; slip mean {f(A['slip'][trig].mean())} med {f(np.median(A['slip'][trig]))}")

P("\n## 1. Where the «mean plus» sits (V1t X*, one position; bps per event, Σ in bps·events)")
for nm, v in (("dec 2 s", tot[:, 0]), ("dec 5 min", tot[:, 2]), ("dec 30 min", tot[:, 3]), ("fill 2 s", fx[:, 0]), ("fill 5 min", fx[:, 2]), ("fill 30 min", fx[:, 3])):
    x = v[op]
    ok = np.isfinite(x)
    x = x[ok]
    s = np.sort(x)[::-1]
    k1 = max(1, len(x) // 100)
    coin = A["coin"][op][ok]
    cd = coin.astype(np.int64) * 100000 + A["day"][op][ok]
    cs = np.bincount(coin, x, len(syms))
    cn = np.bincount(coin, None, len(syms))
    u, inv = np.unique(cd, return_inverse=True)
    ds = np.sort(np.bincount(inv, x))[::-1]
    kd = max(1, len(ds) // 100)
    P(f"- {nm}: Σ {x.sum():+,.0f} (n {len(x)}); top 1 % events ({k1}) Σ {s[:k1].sum():+,.0f}; rest Σ {s[k1:].sum():+,.0f} = mean {s[k1:].mean():+.1f}; "
      f"share > 0: {np.mean(x>0)*100:.0f} of 100; > +7: {np.mean(x>7)*100:.0f}; coins Σ > 0: {(cs[cn>0]>0).sum()} of {(cn>0).sum()}; "
      f"coin-days {len(ds)}, top 1 % coin-days ({kd}) Σ {ds[:kd].sum():+,.0f}, rest Σ {ds[kd:].sum():+,.0f}")

P("\n## 2. Trade rows as money (2 500 $, VIP 3, one position per coin) — wins / stops / small minuses, top 1 %, МПП")
for c, cn_ in ((0, "P (take L + 1 NATR, stop 0,5 NATR, 5 min)"), (1, "take at L"), (3, "time only 5 min"), (4, "sharp 60 s")):
    for nm, base in (("V1t", trig),):
        m = R.one_pos(A, base, c)
        net, k = R.net_of(A, c)
        v = net[m] * 0.25
        kk = k[m]
        win = v > 0
        stop = (kk == 2)
        small = (~win) & (kk != 2)
        s = np.sort(v)[::-1]
        k1 = max(1, len(v) // 100)
        mfe = A["mfe"][m]
        mae = A["mae"][m]
        P(f"- {nm} · {cn_}: n {len(v)} · net {v.sum():+,.0f} $ | wins {win.sum()} · {v[win].sum():+,.0f} $ (avg {v[win].mean():+.2f}) | stops {(stop&~win).sum()} · {v[stop&~win].sum():+,.0f} $ (avg {v[stop&~win].mean():+.2f}) | "
          f"small minuses {small.sum()} · {v[small].sum():+,.0f} $ | top 1 % trades ({k1}) {s[:k1].sum():+,.0f} $ = {s[:k1].sum()/max(v[win].sum(),1e-9)*100:.0f} % of the win $ | "
          f"МПП 5 min after the fill: med {np.median(mfe):+.1f}, mean {mfe.mean():+.1f}, ≥ 20 bps {np.mean(mfe>=20)*100:.0f} of 100, ≥ 50 {np.mean(mfe>=50)*100:.0f}, ≥ 100 {np.mean(mfe>=100)*100:.0f}; МПП of the stopped: med {np.median(mfe[stop]) if stop.any() else float('nan'):+.1f}; worst move med {np.median(mae):+.1f}")
m = pool
P(f"- pool (no burst, per moment): МПП 5 min after the fill med {np.median(A['mfe'][m]):+.1f}, mean {A['mfe'][m].mean():+.1f}, ≥ 20 {np.mean(A['mfe'][m]>=20)*100:.0f} of 100, ≥ 50 {np.mean(A['mfe'][m]>=50)*100:.0f}, ≥ 100 {np.mean(A['mfe'][m]>=100)*100:.0f}; worst move med {np.median(A['mae'][m]):+.1f}")
m = trig
P(f"- V1t per signal: МПП from the DECISION print (slip + МПП) med {np.median(A['slip'][m]+A['mfe'][m]):+.1f}, mean {(A['slip'][m]+A['mfe'][m]).mean():+.1f}; from the fill med {np.median(A['mfe'][m]):+.1f}; slip med {np.median(A['slip'][m]):+.1f}")
for y in ("2025", "2026"):
    mm = trig & (yr == y)
    pp = pool & (yr == y)
    P(f"  {y}: V1t МПП fill med {np.median(A['mfe'][mm]):+.1f} mean {A['mfe'][mm].mean():+.1f} ≥ 50: {np.mean(A['mfe'][mm]>=50)*100:.0f} | pool med {np.median(A['mfe'][pp]):+.1f} mean {A['mfe'][pp].mean():+.1f} ≥ 50: {np.mean(A['mfe'][pp]>=50)*100:.0f}")

P("\n## 3. Inside the coin: does the last burst on this coin tell the next one? (V1t X*, per signal, same coin and side)")
ix = np.flatnonzero(trig)
ix = ix[np.lexsort((A["t0"][ix], A["d"][ix], A["coin"][ix]))]
co, dd, t0, te = A["coin"][ix], A["d"][ix], A["t0"][ix], A["t_e"][ix]
y2d, y5d, y2f, y5f, mfe_i = tot[ix, 0], tot[ix, 2], fx[ix, 0], fx[ix, 2], A["mfe"][ix]
yri = yr[ix]
n = len(ix)
prev = np.full(n, -1)
cnt15 = np.zeros(n, np.int64)
lo = 0
for i in range(n):
    if i and (co[i] != co[i - 1] or dd[i] != dd[i - 1]):
        lo = i
    while t0[lo] < t0[i] - 900_000:
        lo += 1
    cnt15[i] = i - lo
    j = i - 1
    while j >= lo and te[j] + 2_500 > t0[i]:
        j -= 1
    if j >= lo:
        prev[i] = j
hp = prev >= 0
pv = np.where(hp, y2d[np.maximum(prev, 0)], np.nan)


def row(nm, m):
    out = [f"| {nm} | {int(m.sum())}"]
    for v in (y2d, y5d, y2f, y5f, mfe_i):
        x = v[m]
        x = x[np.isfinite(x)]
        out.append(f"{x.mean():+.1f} ({np.median(x):+.1f})" if len(x) else "—")
    for y in ("2025", "2026"):
        x = y5f[m & (yri == y)]
        x = x[np.isfinite(x)]
        out.append(f"{x.mean():+.1f} ({np.median(x):+.1f}) n {len(x)}" if len(x) else "—")
    return " | ".join(out) + " |"


P("| condition known before the trade | n | dec 2 s mean (med) | dec 5 min | fill 2 s | fill 5 min | МПП fill 5 min | fill 5 min 2025 | fill 5 min 2026 |")
P("|---|---|---|---|---|---|---|---|---|")
P(row("all", np.ones(n, bool)))
P(row("no burst on this coin·side in the last 15 min", ~hp))
P(row("last burst (≤ 15 min ago) ended ≤ 0 at 2 s", hp & (pv <= 0)))
P(row("last burst ended 0 … +20 at 2 s", hp & (pv > 0) & (pv <= 20)))
P(row("last burst ended > +20 at 2 s", hp & (pv > 20)))
P(row("last burst ended > +50 at 2 s", hp & (pv > 50)))
for a, b, nm in ((0, 0, "0"), (1, 2, "1–2"), (3, 9, "3–9"), (10, 10 ** 9, "≥ 10")):
    P(row(f"bursts on this coin·side in the last 15 min: {nm}", (cnt15 >= a) & (cnt15 <= b)))
# last-3 regime
l3 = np.full(n, np.nan)
for i in range(n):
    js = []
    j = prev[i]
    while j >= 0 and len(js) < 3 and t0[j] >= t0[i] - 3_600_000 and co[j] == co[i] and dd[j] == dd[i]:
        js.append(j)
        j -= 1
    if len(js) == 3:
        l3[i] = np.nanmean(y2d[js])
P(row("last 3 bursts (≤ 60 min) mean > 0 at 2 s", l3 > 0))
P(row("last 3 bursts (≤ 60 min) mean ≤ 0 at 2 s", l3 <= 0))
P(row("last 3 bursts (≤ 60 min) mean > +20 at 2 s", l3 > 20))

P("\n## 4. Do outcomes cluster inside a coin beyond chance? (15-min clusters of bursts per coin·side; shuffle outcomes inside the coin, 300 draws)")
newc = np.r_[True, (co[1:] != co[:-1]) | (dd[1:] != dd[:-1]) | (t0[1:] - t0[:-1] > 900_000)]
cl = np.cumsum(newc) - 1
ncl = cl[-1] + 1
P(f"events {n}, clusters {ncl}, clusters with ≥ 5 events {(np.bincount(cl)>=5).sum()}")
for nm, v in (("dec 2 s", y2d), ("fill 5 min", y5f), ("dec 5 min", y5d)):
    ok = np.isfinite(v)
    vv = np.where(ok, v, 0.0)
    # rank inside the coin → robust to the tail
    def stat(x):
        s_ = np.bincount(cl, x, ncl)
        c_ = np.bincount(cl, None, ncl)
        big = c_ >= 5
        return float(np.var(s_[big] / c_[big])), float(np.sort(s_)[::-1][:max(1, ncl // 100)].sum())
    obs = stat(vv)
    order = np.argsort(co, kind="stable")
    starts = np.r_[0, np.flatnonzero(np.diff(co[order])) + 1, n]
    pv_, pt_ = [], []
    for _ in range(300):
        x = vv.copy()
        for a_, b_ in zip(starts[:-1], starts[1:]):
            seg = order[a_:b_]
            x[seg] = vv[seg][rng.permutation(b_ - a_)]
        s1, s2 = stat(x)
        pv_.append(s1)
        pt_.append(s2)
    pv_, pt_ = np.array(pv_), np.array(pt_)
    P(f"- {nm}: variance of cluster means (≥ 5 events) observed {obs[0]:.0f} vs shuffled {pv_.mean():.0f} [{np.percentile(pv_,2.5):.0f}; {np.percentile(pv_,97.5):.0f}]; "
      f"Σ of the top 1 % clusters observed {obs[1]:+,.0f} vs shuffled {pt_.mean():+,.0f} [{np.percentile(pt_,2.5):+,.0f}; {np.percentile(pt_,97.5):+,.0f}]")

P("\n## 5. Is it a property of the coin? (per coin mean, V1t X* per signal)")
for nm, v in (("dec 5 min", tot[:, 2]), ("fill 5 min", fx[:, 2]), ("dec 2 s", tot[:, 0])):
    res = {}
    for y in ("2025", "2026"):
        mm = trig & (yr == y) & np.isfinite(v)
        s_ = np.bincount(A["coin"][mm], v[mm], len(syms))
        c_ = np.bincount(A["coin"][mm], None, len(syms))
        res[y] = (s_, c_)
    both = (res["2025"][1] >= 30) & (res["2026"][1] >= 30)
    a_ = res["2025"][0][both] / res["2025"][1][both]
    b_ = res["2026"][0][both] / res["2026"][1][both]
    ra, rb = np.argsort(np.argsort(a_)), np.argsort(np.argsort(b_))
    rho = np.corrcoef(ra, rb)[0, 1]
    top = a_ >= np.percentile(a_, 80)
    P(f"- {nm}: coins with ≥ 30 bursts in each year {both.sum()}; rank correlation of the coin mean 2025 → 2026 {rho:+.2f}; "
      f"top-20 % coins of 2025 (mean {a_[top].mean():+.1f}) → in 2026 mean {b_[top].mean():+.1f} vs the other coins {b_[~top].mean():+.1f}; coins > 0 in both years {((a_>0)&(b_>0)).sum()}")
# month → next month inside the coin
v = fx[:, 2]
mm = trig & np.isfinite(v)
key = A["coin"][mm].astype(np.int64) * 1000 + (A["day"][mm].astype("datetime64[D]").astype("datetime64[M]").astype(np.int64) - 600)
u, inv = np.unique(key, return_inverse=True)
s_ = np.bincount(inv, v[mm])
c_ = np.bincount(inv)
d = {int(k): (s, c) for k, s, c in zip(u, s_, c_) if c >= 20}
pa, pb = [], []
for k, (s, c) in d.items():
    if k + 1 in d:
        pa.append(s / c)
        pb.append(d[k + 1][0] / d[k + 1][1])
pa, pb = np.array(pa), np.array(pb)
if len(pa) > 10:
    hot = pa > 0
    P(f"- coin-month → next coin-month (≥ 20 bursts each, fill 5 min gross): pairs {len(pa)}; after a month > 0 ({hot.sum()}) next mean {pb[hot].mean():+.1f}, {np.mean(pb[hot]>0)*100:.0f} of 100 > 0; after a month ≤ 0 ({(~hot).sum()}) next mean {pb[~hot].mean():+.1f}, {np.mean(pb[~hot]>0)*100:.0f} of 100 > 0; "
      f"after a month > +7 ({(pa>7).sum()}) next mean {pb[pa>7].mean():+.1f}, {np.mean(pb[pa>7]>7)*100:.0f} of 100 > +7")
P(f"- coin-months with ≥ 20 bursts: {len(d)}; with mean fill 5 min > +7 bps: {sum(1 for s,c in d.values() if s/c>7)}; > +30: {sum(1 for s,c in d.values() if s/c>30)}")
