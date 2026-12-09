"""TK-975 V2b critic — key owner metrics of the headline lines (lib2.py as in an3.py).   FEE=V3 python3 an4.py <ev dir>"""
from lib2 import *  # noqa
j = cj(200, 150, 1800)


def key(tag, a, jj):
    nt = net(a, jj)
    kd = R["kind"][a, jj]
    ex = R["te"][a] + R["off"][a, jj]
    o = np.argsort(ex)
    best = cur = bs = cs = 0
    for v, k in zip(nt[o], kd[o]):
        cur = cur + 1 if v <= 0 else 0
        cs = cs + 1 if k == 2 else 0
        best, bs = max(best, cur), max(bs, cs)
    day = (ex // DAY).astype(np.int64)
    daily = np.bincount(day - day.min(), weights=nt)
    w, l = nt[nt > 0], nt[nt <= 0]
    lg, dd = curve(a, jj)
    print(f"{tag}: n {len(a)} net {nt.mean():+.1f} win {(nt > 0).mean() * 100:.0f}% R:R {w.mean() / -l.mean():.2f} minuses n {len(l)} stops n {int((kd == 2).sum())} max minuses in a row {best} stops in a row {bs} Sharpe {daily.mean() / daily.std() * np.sqrt(365):.1f} days to high {lg} avg win {w.mean():+.0f} avg loss {l.mean():+.0f}")


key("X720|T100 slow", sel("X720", "T100", j=j, drop_std=False), j)
a = sel("X720", "T100", slow=False, j=j, drop_std=False)
key("X720|T100 ≤ 80", a[R["m60"][a] <= 80], j)
key("X336|U100 slow (executor's best)", sel("X336", "U100", j=j, drop_std=False), j)
key("X336|U50 slow", sel("X336", "U50", j=j, drop_std=False), j)
key("X336|T100 slow", sel("X336", "T100", j=j, drop_std=False), j)
jj = cj(300, 150, 7200)
key("X720|T100 slow o300 S150 t7200", sel("X720", "T100", j=jj, busy="exit", drop_std=False), jj)
