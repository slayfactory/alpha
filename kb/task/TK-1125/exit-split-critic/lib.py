# TK-1125 critic, analysis of stored lots only (no tape, no book). Pricing, deposit and fall repeat src/wickentry/book/recheck.rs + newdays.rs.
import collections, csv, math, random
P = "/data/tk1125/newdays"
NEW, SEEN = P + "/2026-02-01_2026-07-31", P + "/2026-10-01_2026-12-18"
DAY, G4 = 86400000, 4 * 3600000
GRIDS = (0, 500, 250, 750)
BANDS = (5e6, 20e6, 70e6, 850e6)
import datetime
def num(s):
    try: return float(s)
    except ValueError: return None
def table(path):
    with open(path) as f:
        h = f.readline().rstrip("\n").split("\t")
        for line in f: yield dict(zip(h, line.rstrip("\n").split("\t")))
def dt(t): return datetime.datetime.fromtimestamp((t + G4) / 1000, datetime.timezone.utc)
def month(t): return dt(t).strftime("%Y-%m")
def band(v): return 5 if v is None else sum(v >= b for b in BANDS)
def wq(v):
    v = sorted(v); n = -(-len(v) // 4)
    return sum(v[-n:]) / n if n else 0.0
def walked(r):
    if r["status"] == "walked": return num(r["real_net_bps"])
    return float(r["net_bps"]) if r["status"] in ("maker", "zero_leg") else None
def load(O, runs, walk, cells, base, pool=None, lyn=False, more=None):
    days, first, last = {}, None, None
    for r in table(O + "/list/days.tsv"): days.setdefault((r["sym"], int(r["day"])), (float(r["usd"]), int(r["step_e8"])))
    tick = {}
    import glob
    for p in glob.glob(O + "/ctx-db/*/ticks.tsv"):
        for line in open(p):
            c = line.split()
            if len(c) >= 3 and c[1].isdigit(): tick[(c[0], int(c[1]))] = float(c[2])
    order, exc, trig = {}, {}, {}
    for g in GRIDS:
        for r in table(f"{O}/{runs}/p{g}/blow-orders.tsv"):
            if r["gone"] == "filled" and int(r["cell"]) in cells | {base}:
                order[(int(r["cell"]), int(r["phase"]), r["job"], r["coin"], r["sd"], int(r["t_gone_ms"]))] = r
        for r in table(f"{O}/{runs}/p{g}/fills.tsv"):
            if int(r["cell"]) in cells | {base}: exc[(int(r["cell"]), int(r["phase"]), r["job"], r["coin"], r["sd"], int(r["t_in_ms"]))] = (float(r["mfe_bps"]), float(r["mae_bps"]))
    gaps, every, rows = collections.defaultdict(list), [], []
    def add(r, v):
        w = walked(r)
        if w is not None:
            g = float(r["net_bps"]) - w; gaps[band(v)].append(g); every.append(g)
    for r in table(f"{O}/{walk}"):
        c = int(r["cell"])
        if c not in cells | {base} or (r["coin"] == "LYNUSDT") != lyn: continue
        k = (c, int(r["phase"]), r["job"], r["coin"], r["sd"], int(r["t_in_ms"]))
        o = order[k]; tb = int(o["t_blow_ms"]); d = tb // DAY
        v = days.get((r["coin"], d - 1), (None,))[0]
        rows.append((k, r, o, tb, v))
        if c == base: add(r, v)
    if pool:
        for r in table(pool):
            if int(r["cell"]) == 504 and r["coin"] != "LYNUSDT":
                # the pooled lots' own volume band by the fill's day (the blow's day differs only over midnight)
                add(r, days.get((r["coin"], int(r["t_in_ms"]) // DAY - 1), (None,))[0])
    if more:
        for r in table(more):  # another walk's lots of cell 1504 in the charge of an exit without a book
            if r["cell"] == "1504" and r["coin"] != "LYNUSDT": add(r, days.get((r["coin"], int(r["t_in_ms"]) // DAY - 1), (None,))[0])
    any_ = wq(every); gq = {b: wq(v) for b, v in gaps.items()}
    out = {}
    for k, r, o, tb, v in rows:
        if k[0] not in cells: continue
        w, model, sd, p_in = walked(r), float(r["net_bps"]), int(r["sd"]), float(r["p_in"])
        last_ = w if w is not None else model - gq.get(band(v), any_)
        def sh(x):
            x, u = num(r[x]), num(r["real_px"])
            return sd * (x - u) / p_in * 1e4 if None not in (x, u, w) else 0.0
        own = last_ + sh("own_px"); aft = last_ + sh("after_px")
        s = float(r["notional_usd"]); kk = (k, r["pos"])
        L = dict(cell=k[0], g=k[1], coin=k[3], sd=sd, t_in=k[5], t_out=int(r["t_out_ms"]), p_in=p_in, size=s, own=own, worst=min(own, last_, aft), model=model,
                 unk=w is None, tb=tb, to=int(o["t_order_ms"]), tbn=int(o["t_bounce_ms"]), rej=int(o["rejected"]), tk=tick.get((k[3], tb // DAY), 0.0), ref=float(o["ref_price"]), ext=float(o["extreme"]), blow=float(o["blow_pct"]), vol=v,
                 fine=(k[3], tb // DAY) in tick and tick[(k[3], tb // DAY)] / p_in < 1e-4, step=tick.get((k[3], tb // DAY), float("nan")) / p_in, how=r["how"], raw={x: num(r[x]) for x in ("p_out", "real_px", "tape_px", "old_px", "own_px", "after_px")}, status=r["status"], age=num(r["age"]), beyond=r.get("beyond_after"), last=last_, charge=0.0 if w is not None else gq.get(band(v), any_), mfe=exc[k][0], mae=exc[k][1])
        if kk in out:
            a = out[kk]; n = a["size"] + s
            for x in ("own", "worst", "model"): a[x] = (a[x] * a["size"] + L[x] * s) / n
            a["size"] = n; a["t_out"] = max(a["t_out"], L["t_out"]); a["unk"] |= L["unk"]
        else: out[kk] = L
    out = list(out.values())
    for a in out: a["usd"] = a["own"] * a["size"] * 1e-4; a["wusd"] = a["worst"] * a["size"] * 1e-4; a["musd"] = a["model"] * a["size"] * 1e-4
    lo, hi = (20485, 20665) if O == NEW else (20727, 20805)
    return [a for a in out if lo <= a["t_in"] // DAY <= hi]
def grant(lots, cap=500.0):
    out, held, g = [], [], None
    for l in sorted(lots, key=lambda a: (a["g"], a["t_in"], a["coin"])):
        if l["g"] != g: held, g = [], l["g"]
        held = [h for h in held if h[0] > l["t_in"]]
        if sum(h[1] for h in held) + l["size"] <= cap + 1e-9: held.append((l["t_out"], l["size"])); out.append(l)
    return out
def fall(lots, key="usd"):
    r = []
    for g in GRIDS:
        c = top = dd = 0.0
        for l in sorted((l for l in lots if l["g"] == g), key=lambda a: a["t_out"]):
            c += l[key]; top = max(top, c); dd = max(dd, top - c)
        r.append(dd)
    return sum(r) / 4
def s(lots, key="usd"): return sum(l[key] for l in lots) / 4
def bands(lots, lo, hi, n=3, draws=4000, key="usd"):
    b = [0.0] * (-(-(hi - lo + 1) // n))
    for l in lots: b[(l["t_in"] // DAY - lo) // n] += l[key] / 4
    rnd = random.Random(1); v = sorted(sum(rnd.choices(b, k=len(b))) for _ in range(draws))
    return v[int(draws * .025)], v[int(draws * .975)]
