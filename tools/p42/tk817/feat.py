"""TK-817: at-signal features (past only) for the 547 R2 trades; read-only on tk816 DB and tick store."""
import sys, sqlite3, csv, numpy as np
sys.path.insert(0, "/data/p42-tk816/code")
import recon as R, tape as T
H = 3_600_000
c = sqlite3.connect("file:/data/p42-tk816/tk816.sqlite?mode=ro", uri=True)
rows = c.execute("select win,sym,level,sig_ms,day,kind,net_engine,net_A4_F0,entry_ms,exit_ms from trades order by day,sig_ms").fetchall()
pd = {}
for w in ["m01","m02","m03","m04","m05","m06","wa","wb"]:
    for r in csv.DictReader(open(f"/data/p42-tk812/p0/{w}/r2/short-pdiag.csv")):
        pd[(w, r["sym"], int(r["sig_ms"]))] = r
tapes = {}
def tp(s):
    if s not in tapes:
        tapes[s] = T.Tape(s, keep=3)
    return tapes[s]
def win(s, a, b):
    t, p, q, bm = tp(s).span(a, b)
    return t, p, q
def px_at(t, p, x):
    i = np.searchsorted(t, x, side="right") - 1
    return p[i] if i >= 0 else np.nan
out = []
for (w, s, lv, sig, day, kind, net, a4, en, ex) in rows:
    base = R.base_ms(w); S = base + sig
    t, p, q = win(s, S - 24 * H, S - 1)
    f = dict(win=w, sym=s, level=lv, sig_ms=sig, day=day, kind=kind, net=net * 3, a4=a4 * 3, hour=(S // H) % 24, dur_min=(ex - en) / 60000)
    if len(t) > 10:
        usd = p.astype(np.float64) / 1e8 * q
        pc = p[-1]
        f["t24"] = usd.sum(); m1 = t >= S - H; f["t1h"] = usd[m1].sum(); f["t5m"] = usd[t >= S - 300000].sum()
        f["mv24"] = (pc / p[0] - 1) * 100
        ph = p[m1]; f["rng1h"] = (ph.max() - ph.min()) / pc * 100 if len(ph) else np.nan
        f["app15"] = (pc / px_at(t, p, S - 15 * 60000) - 1) * 100
        f["app60"] = (pc / px_at(t, p, S - H) - 1) * 100
        p4 = p[t >= S - 4 * H]; f["rng4h"] = (p4.max() - p4.min()) / pc * 100
    bt, bp, bq = win("BTCUSDT", S - 24 * H, S - 1)
    if len(bt):
        f["btc24"] = (bp[-1] / bp[0] - 1) * 100; f["btc1h"] = (bp[-1] / px_at(bt, bp, S - H) - 1) * 100
    d = pd.get((w, s, sig))
    if d:
        f["age_min"] = int(d["sig_min"]) - int(d["born"])
        for k in ["n500","h500_pm","n1000","n2000","h2000_pm","line_pm","casc_k","vol_m","leg_pm"]:
            f[k] = int(d[k])
    out.append(f)
    if len(tapes) > 40:
        tapes = {k: v for k, v in tapes.items() if k == "BTCUSDT"}
keys = sorted({k for f in out for k in f}, key=lambda k: list(out[0]).index(k) if k in out[0] else 99)
with open("/data/p42-tk817/feat.csv", "w", newline="") as fh:
    wr = csv.DictWriter(fh, keys); wr.writeheader(); wr.writerows(out)
print(len(out), sum(1 for f in out if "age_min" in f))
