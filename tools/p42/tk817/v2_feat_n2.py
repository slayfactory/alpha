"""TK-817 v2: at-signal features (past only) for the forward-window R2 trades (n2), same formulas as feat.py."""
import sys, json, csv, datetime as dt, numpy as np
sys.path.insert(0, "/data/p42-tk816/code")
import tape as T
H = 3_600_000
T0 = dt.date(2026, 11, 5); base = (T0 - dt.date(1970, 1, 1)).days * 86_400_000
tapes = {}
def tp(s):
    if s not in tapes: tapes[s] = T.Tape(s, keep=3)
    return tapes[s]
def win(s, a, b):
    t, p, q, bm = tp(s).span(a, b); return t, p, q
def px_at(t, p, x):
    i = np.searchsorted(t, x, side="right") - 1
    return p[i] if i >= 0 else np.nan
out = []
for line in open("/data/p42-tk815/conf/n2/R2/short-detail.jsonl"):
    j = json.loads(line); S = base + j["sig_ms"]; s = j["sym"]
    day = str(T0 + dt.timedelta(days=j["entry_ms"] // 86_400_000))
    f = dict(win="n2", sym=s, level=j["level"], sig_ms=j["sig_ms"], day=day, kind=j["kind"], net=j["net"] * 3, a4=np.nan, hour=(S // H) % 24, dur_min=(j["exit_ms"] - j["entry_ms"]) / 60000)
    t, p, q = win(s, S - 24 * H, S - 1)
    if len(t) > 10:
        usd = p.astype(np.float64) / 1e8 * q; pc = p[-1]
        f["t24"] = usd.sum(); m1 = t >= S - H; f["t1h"] = usd[m1].sum(); f["t5m"] = usd[t >= S - 300000].sum()
        f["mv24"] = (pc / p[0] - 1) * 100
        ph = p[m1]; f["rng1h"] = (ph.max() - ph.min()) / pc * 100 if len(ph) else np.nan
        f["app15"] = (pc / px_at(t, p, S - 15 * 60000) - 1) * 100; f["app60"] = (pc / px_at(t, p, S - H) - 1) * 100
        p4 = p[t >= S - 4 * H]; f["rng4h"] = (p4.max() - p4.min()) / pc * 100
    bt, bp, bq = win("BTCUSDT", S - 24 * H, S - 1)
    if len(bt):
        f["btc24"] = (bp[-1] / bp[0] - 1) * 100; f["btc1h"] = (bp[-1] / px_at(bt, bp, S - H) - 1) * 100
    out.append(f)
keys = sorted({k for f in out for k in f}, key=lambda k: list(out[0]).index(k) if k in out[0] else 99)
import os; os.makedirs("/data/p42-tk817/v2", exist_ok=True)
with open("/data/p42-tk817/v2/feat_n2.csv", "w", newline="") as fh:
    wr = csv.DictWriter(fh, keys); wr.writeheader(); wr.writerows(out)
print(len(out), "n2 trades featurized")
