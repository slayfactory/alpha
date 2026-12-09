"""TK-965: 1m detail of top pump candidates: swings (zigzag 5 %) inside [t_low - 12h, t_high + 24h], range, dates (UTC)."""
import json, sys, time, urllib.request, datetime as dt
import numpy as np
API = "https://fapi.binance.com"
def get(p):
    with urllib.request.urlopen(API + p, timeout=20) as r:
        return json.loads(r.read())
def zig(x, th):
    piv, d, ext = 0, 0, x[0]; n = 0; legs = []
    last = x[0]
    for v in x[1:]:
        if d >= 0 and v > ext: ext = v; d = 1 if d == 0 and v >= last*(1+th) else d
        if d <= 0 and v < ext: ext = v
        if d == 1 and v <= ext*(1-th): legs.append(ext/last-1); last, ext, d = ext, v, -1
        elif d == -1 and v >= ext*(1+th): legs.append(ext/last-1); last, ext, d = ext, v, 1
        elif d == 0:
            if v >= last*(1+th): d, ext = 1, v
            elif v <= last*(1-th): d, ext = -1, v
    return legs
for line in open(sys.argv[1]).readlines()[1:int(sys.argv[2])+1]:
    s, tl, th = line.split(",")[:3]; tl, th = int(tl), int(th)
    a, b = tl - 12*3600_000, th + 24*3600_000
    c = []; t = a
    while t < b:
        kl = get(f"/fapi/v1/klines?symbol={s}&interval=1m&startTime={t}&limit=1500"); time.sleep(0.2)
        if not kl: break
        c += [float(k[4]) for k in kl]; t = kl[-1][0] + 60000
    c = np.array(c)
    f = lambda ms: dt.datetime.utcfromtimestamp(ms/1000).strftime("%m-%d %H:%M")
    l5 = zig(c, 0.05); l10 = zig(c, 0.10)
    print(f"{s} low {f(tl)} high {f(th)} n1m={len(c)} max/min={c.max()/c.min():.2f} legs5%={len(l5)} legs10%={len(l10)} down10%={sum(1 for x in l10 if x<0)} 1m-vol/h={np.diff(np.log(c)).std()*np.sqrt(60):.3f}")
