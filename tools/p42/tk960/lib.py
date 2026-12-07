"""TK-960 shared: trade lists of a cell (2025 y01…y12, 2026 m01…fwd), per-trade features (age A1, regime from hourly closes, listings),
owner key metrics (08.12) per year and month. srv only; cmp.py = tools/p42/tk947/cmp.py copied next to this file.
Money: engine net × 5, p = 3, simple P&L. stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $."""
import bisect, collections, csv, datetime as dt, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cmp as C

DAYMS = 86_400_000
HMS = 3_600_000
YEARS = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
LST = "/data/tk947/list"


def D(s):
    return dt.date.fromisoformat(s)


def load_cell(root, cell):
    """root = engine batch root (<root>/run/<w>/<cell>) or None = the base reference lists (TK-904 / TK-947 / TK-903)."""
    rows = []
    for w, t0, lo, hi in C.W25 + C.W26:
        if root:
            p = f"{root}/run/{w}/{cell}"
        else:
            p = f"/data/tk947/run/hist/{w}/{cell}"
            if not os.path.exists(f"{p}/short-trades.csv"):
                p = f"{C.OLD[w]}/{cell}"
        rr = C.ld(p, w, t0, lo, hi)
        b = C.ms(t0)
        extra = {}
        for r in csv.DictReader(open(f"{p}/short-trades.csv")):
            extra[(r["sym"], b + int(r["entry_ms"]))] = r
        for r in rr:
            x = extra[(r["sym"], r["ent"])]
            r["sig"] = b + int(x["sig_ms"])
            r["takes"] = int(x["takes"])
            r["level"] = int(x["level"])
            r["y"] = r["day"][:4]
        rows += rr
    rows.sort(key=lambda r: r["ent"])
    return rows


# ---------- coin age (A1 = TK-947 tape run, gaps ≤ 31 d bridged) and listings flow ----------
_days = collections.defaultdict(set)
for fn in ("agg-old.tsv", "agg.tsv"):
    for ln in open(f"{LST}/{fn}", encoding="utf-8"):
        s, d, _ = ln.rstrip("\n").split("\t")
        _days[s].add(d)
RUNS = {}
for s, ds in _days.items():
    ds = sorted(D(d) for d in ds)
    runs, a, b = [], ds[0], ds[0]
    for d in ds[1:]:
        if (d - b).days > 31:
            runs.append((a, b))
            a = d
        b = d
    runs.append((a, b))
    RUNS[s] = runs
TF = set()
for ln in open("/data/p42-tk621/universe/symbols-tradfi.txt"):
    TF.update(x for x in ln.strip().replace(",", " ").split() if x)
STARTS = sorted(a for s, rs in RUNS.items() if s not in TF for a, b in rs)


def a1(sym, d):
    st = [a for a, b in RUNS.get(sym, []) if a <= d]
    return (d - st[-1]).days if st else 10**4


def listings30(d):
    return bisect.bisect_right(STARTS, d) - bisect.bisect_right(STARTS, d - dt.timedelta(days=30))


# ---------- regime from hourly closes (TK-946 extract; hour before entry) ----------
_z = np.load("/data/tk946/out/hourly.npz")
SYMS = [str(s) for s in _z["syms"]]
CL = _z["close"].astype(np.float64)
T0H = int(_z["t0"])
for i in range(CL.shape[0]):
    row = CL[i]
    ok = np.isfinite(row) & (row > 0)
    idx = np.where(ok, np.arange(len(row)), 0)
    np.maximum.accumulate(idx, out=idx)
    f = row[idx]
    f[(np.arange(len(row)) - idx > 24) | (np.cumsum(ok) == 0)] = np.nan
    CL[i] = f


def _ret(k):
    out = np.full_like(CL, np.nan)
    out[:, k:] = CL[:, k:] / CL[:, :-k] - 1
    return out


_r7, _r30 = _ret(168), _ret(720)
with np.errstate(all="ignore"):
    BR7 = np.nanmean(np.where(np.isfinite(_r7), (_r7 > 0).astype(float), np.nan), axis=0)
    MED7 = np.nanmedian(_r7, axis=0)
    MED30 = np.nanmedian(_r30, axis=0)
_b = SYMS.index("BTCUSDT")
BC = CL[_b]
BMA30 = np.full(CL.shape[1], np.nan)
_cs = np.concatenate([[0], np.cumsum(np.nan_to_num(BC))])
BMA30[719:] = (_cs[720:] - _cs[:-720]) / 720
_si = {s: i for i, s in enumerate(SYMS)}


def regime(t):
    H = t // HMS - T0H // HMS - 1
    return dict(btc7=BC[H] / BC[H - 168] - 1, btc30=BC[H] / BC[H - 720] - 1, btcma=BC[H] / BMA30[H] - 1, br7=BR7[H], med7=MED7[H], med30=MED30[H])


def coin_ret(sym, t, k):
    H = t // HMS - T0H // HMS - 1
    i = _si.get(sym)
    if i is None:
        return float("nan")
    return CL[i, H] / CL[i, H - k] - 1


def enrich(rows):
    for r in rows:
        d = D(r["day"])
        r["A1"] = a1(r["sym"], d)
        r["G3"] = listings30(d)
        r.update(regime(r["ent"]))
        r["R1"], r["R2"], r["R3"] = r["btc7"] > 0, r["btc30"] > 0, r["btcma"] > 0
        r["R4"], r["R5"], r["R6"] = r["br7"] > 0.5, r["med7"] > 0, r["med30"] > 0
        r["hour"] = int(dt.datetime.fromtimestamp(r["ent"] / 1000, dt.timezone.utc).hour)
        r["c7"] = coin_ret(r["sym"], r["ent"], 168)
    return rows


# ---------- owner key metrics ----------
def curve_iv(tr, y):
    """tr: [(ext, pnl, cl)] sorted by ext → stretches without a new high [(a, b)] over the year."""
    lo, hi_ = YEARS[y]
    cum = peak = dd = 0.0
    last, iv = C.ms(lo), []
    for t, p, _ in tr:
        cum += p
        if cum > peak + 1e-9:
            iv.append((last, t))
            peak, last = cum, t
        dd = max(dd, peak - cum)
    iv.append((last, C.ms(hi_) + DAYMS))
    return iv, cum, dd


def om(tr, lo, hi, iv):
    gap = max([(min(b, hi) - max(a, lo)) / DAYMS for a, b in iv if min(b, hi) > max(a, lo)] or [0.0])
    n = len(tr)
    wins = [p for _, p, c in tr if c == "win"]
    mins = [p for _, p, c in tr if c != "win"]
    nd = max(1, round((hi - lo) / DAYMS))
    dp = np.zeros(nd)
    for t, p, _ in tr:
        dp[min(nd - 1, max(0, (t - lo) // DAYMS))] += p
    sd = dp.std(ddof=1) if nd > 1 else 0
    sh = float(dp.mean() / sd * np.sqrt(365)) if sd > 0 else 0.0
    ss = ms_ = cs = cm = 0
    for _, _, c in tr:
        cs = cs + 1 if c == "stop" else 0
        cm = cm + 1 if c != "win" else 0
        ss, ms_ = max(ss, cs), max(ms_, cm)
    rr = (np.mean(wins) / abs(np.mean(mins))) if wins and mins and np.mean(mins) != 0 else float("nan")
    st = [p for _, p, c in tr if c == "stop"]
    sm = [p for _, p, c in tr if c == "small"]
    return dict(n=n, gap=gap, wr=100 * len(wins) / n if n else 0.0, sh=sh, ss=ss, ms=ms_, mn=len(mins), sn=len(st), rr=rr,
                st=sum(st), smn=len(sm), sm=sum(sm), wn=len(wins), w=sum(wins), tot=sum(p for _, p, _ in tr))


def metrics(rows, y, keep=None):
    """year + months owner metrics of the rows of year y (keep: per-row bool, default all)."""
    tr = sorted((r["ext"], r["pnl"], r["cl"]) for i, r in enumerate(rows) if r["y"] == y and (keep is None or keep[i]))
    iv, cum, dd = curve_iv(tr, y)
    lo, hi_ = YEARS[y]
    y0, y1 = C.ms(lo), C.ms(hi_) + DAYMS
    o = om(tr, y0, y1, iv)
    o["dd"] = dd
    o["iv"] = iv
    mon = {}
    for m in range(1, 13):
        m0 = C.ms(f"{y}-{m:02d}-01")
        if m0 >= y1:
            break
        m1 = min(C.ms(f"{int(y) + m // 12}-{m % 12 + 1:02d}-01"), y1)
        mon[m] = om([t for t in tr if m0 <= t[0] < m1], m0, m1, iv)
    o["mon"] = mon
    return o


def line(m):
    return (f"{m['gap']:.0f} d · WR {m['wr']:.0f} % · Sh {m['sh']:.2f} · st× {m['ss']} · −× {m['ms']} · − {m['mn']} · st {m['sn']} · RR {m['rr']:.2f}")


def costs(m):
    return f"st {m['sn']} · {m['st']:+.0f} · sm {m['smn']} · {m['sm']:+.0f} · w {m['wn']} · {m['w']:+.0f} · Σ {m['tot']:+.0f}"
