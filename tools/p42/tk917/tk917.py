#!/usr/bin/env python3
"""TK-917 (PS-1191 + PS-1192): per-coin dynamic size after real losses — stage 1 of В-261 (the rule alone on K0 and K5N; K0N context).

  python3 tk917.py <rows-2025.csv> <rows-2026.csv> <m42 store dir> <out dir> [cell=none]

Events from each trade's own outcome (size 1), applied at its exit ms: RL = stop or pnl ≤ −10 $; W = pnl > 0; cosmetic = non-stop −10 < pnl ≤ 0.
Releases: T7; NL = first 1-min low after the RL exit below the 24-h low before it; NA = first 30-min close after the RL exit with NATR30 ≤ the coin's
median NATR30 of the 30 days before; SW = a (shadow) trade of the coin closes with W. Rules D1–D12 (+ budget-neutral twins) as in PS-1191.
Money = rows pnl (engine net × 5, 500 $ margin, lev 5, p = 3). Coin state carried 2025 → 2026.
"""
import collections
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bars42 as B  # noqa: E402

DAY = 86400000
H = 3600000
SPAN = {"2025": ("2025-01-01", "2025-12-31"), "2026": ("2026-01-01", "2026-12-04")}
YEARS = ["2025", "2026"]
X_RL = -10.0
SEED = 917
RULES = ["D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9", "D10", "D11", "D12"]
NEUTRAL = ["D1", "D6", "D7", "D8", "D9", "D11", "D12"]
DESC = {"D1": "RL → ×0,5 for 7 d", "D2": "RL → skip 7 d", "D3": "RL → skip until a (shadow) win", "D4": "RL → skip until a new 24-h low",
        "D5": "RL → skip until NATR normal", "D6": "ladder ↓ on RL, ↑ every 7 d", "D7": "ladder ↓ on RL, ↑ on a win", "D8": "ladder ↓ on RL, → 1 on a new low",
        "D9": "ladder ↓ on RL, → 1 on NATR normal", "D10": "2 RL in 7 d → skip 7 d", "D11": "ladder ↓ RL / ↑ win, cap 1,5, 30 d idle → 1",
        "D12": "win → ×1,5 for 30 d, RL → 1"}
LADDER = [0.0, 0.25, 0.5, 1.0, 1.5]


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def ddmm(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%d.%m.%y %H:%M")


def f1(x):
    return f"{x:+.1f}".replace(".", ",").replace("-", "−")


def f0(x):
    return f"{x:.1f}".replace(".", ",")


def fsh(x):
    return "–" if x != x else f"{x:.2f}".replace(".", ",").replace("-", "−")


# ------------------------------------------------------------------ load

def load(paths):
    rows = collections.defaultdict(list)
    for p in paths:
        for r in csv.DictReader(open(p)):
            x = dict(year=r["year"], base=r["base"], cell=r["cell"], w=r["w"], sym=r["sym"], sig=int(r["sig"]), ent=int(r["ent"]), ext=int(r["ext"]),
                     day=r["day"], kind=r["kind"], pnl=float(r["pnl"]))
            x["rl"] = x["kind"] == "stop" or x["pnl"] <= X_RL
            x["win"] = x["pnl"] > 0
            x["cos"] = not x["rl"] and not x["win"]
            rows[(x["base"], x["cell"])].append(x)
    for k in rows:
        rows[k].sort(key=lambda r: (r["ent"], r["sym"]))
    return rows


# ------------------------------------------------------------------ bars: NL / NA release times per RL event

class Bars:
    def __init__(self, store):
        self.store = store
        self.cache = {}

    def coin(self, sym):
        if sym in self.cache:
            return self.cache[sym]
        p = f"{self.store}/{sym}.m42"
        if not os.path.exists(p):
            self.cache[sym] = None
            return None
        b, days, _ = B.read_store(p)
        d0 = days[0][0]
        n = (days[-1][0] - d0 + 1) * B.D
        hi = np.full(n, np.nan)
        lo = np.full(n, np.nan)
        cl = np.full(n, np.nan)
        for d, off, ln in days:
            x = B.decode_day(b[off:off + ln]).astype(float) / 1e8
            o = (d - d0) * B.D
            ok = x[4] > 0           # a minute with volume
            hi[o:o + B.D] = np.where(ok, x[1], np.nan)
            lo[o:o + B.D] = np.where(ok, x[2], np.nan)
            cl[o:o + B.D] = np.where(ok, x[3], np.nan)
        t0 = d0 * DAY
        # 30-min candles (UTC :00 / :30), NATR30 = mean TR of 14 closed candles / close, rolling 30-d median (1 440 candles) of the values before
        m = n // 30
        h30 = np.nanmax(hi[:m * 30].reshape(m, 30), axis=1)
        l30 = np.nanmin(lo[:m * 30].reshape(m, 30), axis=1)
        c30 = cl[:m * 30].reshape(m, 30)
        import pandas as pd
        c30 = pd.DataFrame(c30.T).ffill().iloc[-1].to_numpy()
        c30 = pd.Series(c30).ffill().to_numpy()
        h30 = np.where(np.isnan(h30), c30, h30)
        l30 = np.where(np.isnan(l30), c30, l30)
        pc = np.concatenate([[np.nan], c30[:-1]])
        tr = np.nanmax(np.stack([h30 - l30, np.abs(h30 - pc), np.abs(l30 - pc)]), axis=0)
        natr = pd.Series(tr).rolling(14, min_periods=14).mean().to_numpy() / c30
        med = pd.Series(natr).shift(1).rolling(1440, min_periods=480).median().to_numpy()
        self.cache = {sym: dict(t0=t0, lo=lo, natr=natr, med=med)}  # keep one coin in memory
        return self.cache[sym]

    def release(self, sym, t, end):
        """(t_nl, t_na) for an RL that exits at ms t; inf when it never fires before the store ends."""
        c = self.coin(sym)
        if c is None:
            return math.inf, math.inf
        lo, t0 = c["lo"], c["t0"]
        i = (t - t0) // 60000          # minute index of the exit (bar containing t)
        a = max(0, i - 1440)
        if i <= 0 or i >= len(lo):
            return math.inf, math.inf
        prev = lo[a:i]
        if np.all(np.isnan(prev)):
            tnl = math.inf
        else:
            lev = np.nanmin(prev)
            after = lo[i + 1:]
            k = np.flatnonzero(after < lev)
            tnl = t0 + (i + 1 + k[0] + 1) * 60000 if len(k) else math.inf   # known at the bar close
        j = i // 30 + 1                # first 30-min candle closing after the exit
        natr, med = c["natr"], c["med"]
        ok = np.flatnonzero((natr[j:] <= med[j:]))
        tna = t0 + (j + ok[0] + 1) * 30 * 60000 if len(ok) else math.inf
        return tnl, tna


# ------------------------------------------------------------------ rules

def by_coin(rows):
    g = collections.defaultdict(list)
    for i, r in enumerate(rows):
        g[r["sym"]].append(i)
    return g


def mults(rows, rule, rel):
    """size multiplier per trade (index-aligned with rows). rel[i] = (t_nl, t_na) for RL trades."""
    m = np.ones(len(rows))
    for sym, idx in by_coin(rows).items():
        idx = sorted(idx, key=lambda i: rows[i]["ent"])
        ev = []                     # (time, order, kind, payload)
        for i in idx:
            r = rows[i]
            ev.append((r["ext"], 0, "out", i))
        ev.sort()
        st = dict(rung=3, skip=False, last_rl=None, rl_id=-1, rl_times=[], until=-1, up_until=-1, last_ext=None, wexp=-1)
        pend = []                   # time-based events created by outcomes: (time, kind, rl_id)
        e = 0
        allev = list(ev)

        def apply_out(i):
            r = rows[i]
            if rule == "D1" or rule == "D2":
                if r["rl"]:
                    st["until"] = r["ext"] + 7 * DAY
            elif rule in ("D3", "D4", "D5"):
                if r["rl"]:
                    st["skip"] = True
                    st["rl_id"] = i
                    if rule != "D3":
                        t = rel[i][0 if rule == "D4" else 1]
                        pend.append((t, "rel", i))
                elif r["win"] and rule == "D3":
                    st["skip"] = False
            elif rule in ("D6", "D7", "D8", "D9"):
                if r["rl"]:
                    st["rung"] = max(0, st["rung"] - 1)
                    st["rl_id"] = i
                    if rule == "D6":
                        for k in (1, 2, 3):
                            pend.append((r["ext"] + 7 * k * DAY, "up", i))
                    elif rule in ("D8", "D9"):
                        pend.append((rel[i][0 if rule == "D8" else 1], "rel", i))
                elif r["win"] and rule == "D7":
                    st["rung"] = min(3, st["rung"] + 1)
            elif rule == "D10":
                if r["rl"]:
                    st["rl_times"] = [t for t in st["rl_times"] if r["ext"] - t <= 7 * DAY] + [r["ext"]]
                    if len(st["rl_times"]) >= 2:
                        st["until"] = r["ext"] + 7 * DAY
            elif rule == "D11":
                if r["rl"]:
                    st["rung"] = max(0, st["rung"] - 1)
                elif r["win"]:
                    st["rung"] = min(4, st["rung"] + 1)
            elif rule == "D12":
                if r["rl"]:
                    st["up_until"] = -1
                elif r["win"]:
                    st["up_until"] = r["ext"] + 30 * DAY
            st["last_ext"] = r["ext"]

        def apply_pend(t_now):
            pend.sort()
            while pend and pend[0][0] < t_now:
                t, k, rid = pend.pop(0)
                if rid != st["rl_id"]:
                    continue        # superseded by a later RL
                if k == "rel":
                    st["skip"] = False
                    st["rung"] = 3
                elif k == "up":
                    st["rung"] = min(3, st["rung"] + 1)

        for i in idx:
            r = rows[i]
            # outcomes and time events strictly before this entry, in time order
            while True:
                tn_out = allev[e][0] if e < len(allev) and allev[e][0] < r["ent"] else None
                pend.sort()
                tn_p = pend[0][0] if pend and pend[0][0] < r["ent"] else None
                if tn_out is None and tn_p is None:
                    break
                if tn_p is not None and (tn_out is None or tn_p < tn_out):
                    apply_pend(tn_p + 1)
                else:
                    apply_out(allev[e][3])
                    e += 1
            if rule == "D11" and st["last_ext"] is not None and r["ent"] - st["last_ext"] > 30 * DAY:
                st["rung"] = 3
            if rule in ("D1", "D2", "D10"):
                v = (0.5 if rule == "D1" else 0.0) if r["ent"] < st["until"] else 1.0
            elif rule in ("D3", "D4", "D5"):
                v = 0.0 if st["skip"] else 1.0
            elif rule in ("D6", "D7", "D8", "D9", "D11"):
                v = LADDER[st["rung"]]
            elif rule == "D12":
                v = 1.5 if r["ent"] < st["up_until"] else 1.0
            m[i] = v
    return m


# ------------------------------------------------------------------ stats

def daily(rows, pnl, a, b):
    n = (ms(b) - ms(a)) // DAY + 1
    v = np.zeros(n)
    for r, p in zip(rows, pnl):
        k = (ms(r["day"]) - ms(a)) // DAY
        if 0 <= k < n:
            v[k] += p
    return v


def stat(rows, pnl, year):
    a, b = SPAN[year]
    keep = [(r, p) for r, p, in zip(rows, pnl) if p != 0 or True]
    taken = [(r, p) for r, p in keep if not r.get("_skip")]
    v = daily([r for r, _ in taken], [p for _, p in taken], a, b)
    sd = v.std(ddof=1)
    sh = v.mean() / sd * math.sqrt(365) if sd > 0 else float("nan")
    cum = peak = dd = 0.0
    last = ms(a)
    gap = 0
    for r, p in sorted(taken, key=lambda x: x[0]["ext"]):
        cum += p
        if cum > peak:
            gap = max(gap, r["ext"] - last)
            peak, last = cum, r["ext"]
        dd = max(dd, peak - cum)
    gap = max(gap, ms(b) + DAY - last) / DAY
    return dict(n=len(taken), tot=sum(p for _, p in taken), sh=sh, dd=dd, gap=gap, nw=sum(1 for _, p in taken if p > 0),
                ns=sum(1 for r, _ in taken if r["kind"] == "stop"), ss=sum(p for r, p in taken if r["kind"] == "stop"))


def cell_stat(rows, m, year):
    sel = [(r, mm) for r, mm in zip(rows, m) if r["year"] == year]
    taken = [(r, r["pnl"] * mm) for r, mm in sel if mm > 0]
    return stat([r for r, _ in taken], [p for _, p in taken], year)


def boot(dv, rng, n=2000):
    L = len(dv)
    bl = max(1, math.ceil(L ** (1 / 3)))
    nb = math.ceil(L / bl)
    st = rng.integers(0, L - bl + 1, size=(n, nb))
    idx = (st[:, :, None] + np.arange(bl)[None, None, :]).reshape(n, -1)[:, :L]
    s = dv[idx].sum(axis=1)
    return np.percentile(s, 5), np.percentile(s, 95)


# ------------------------------------------------------------------ serial dependence (descriptive)

def serial(rows, years, rng, nperm=10000):
    """next trade on the same coin after RL / cosmetic / W; within-coin permutation of the outcome tuples."""
    sel = [r for r in rows if r["year"] in years]
    g = collections.defaultdict(list)
    for r in sel:
        g[r["sym"]].append(r)
    coins = [sorted(v, key=lambda r: r["ent"]) for v in g.values() if len(v) >= 2]
    out = {}
    pairs = []
    for c in coins:
        for a, b in zip(c, c[1:]):
            pairs.append((a, b))
    nxt = [b for _, b in pairs]
    base_rl = sum(b["rl"] for b in nxt) / len(nxt) if nxt else float("nan")
    base_st = sum(b["kind"] == "stop" for b in nxt) / len(nxt) if nxt else float("nan")
    for ev in ("rl", "cos", "win"):
        nx = [b for a, b in pairs if a[ev]]
        out[ev] = dict(n=len(nx), nrl=sum(b["rl"] for b in nx), nst=sum(b["kind"] == "stop" for b in nx), s=sum(b["pnl"] for b in nx),
                       nw=sum(b["win"] for b in nx))
    # gap buckets after RL
    bk = [(0, 1), (1, 3), (3, 7), (7, 30), (30, 10 ** 6)]
    gb = []
    for lo_, hi_ in bk:
        nx = [b for a, b in pairs if a["rl"] and lo_ * DAY <= b["ent"] - a["ext"] < hi_ * DAY]
        gb.append(dict(lo=lo_, hi=hi_, n=len(nx), nrl=sum(b["rl"] for b in nx), nst=sum(b["kind"] == "stop" for b in nx), s=sum(b["pnl"] for b in nx),
                       nw=sum(b["win"] for b in nx)))
    # permutation within coin
    obs_rr = out["rl"]["nrl"]
    obs_s = out["rl"]["s"]
    obs_7 = sum(b["pnl"] for a, b in pairs if a["rl"] and b["ent"] - a["ext"] < 7 * DAY)
    arrs = [(np.array([r["rl"] for r in c]), np.array([r["pnl"] for r in c]),
             np.array([r["ent"] for r in c]), np.array([r["ext"] for r in c])) for c in coins]
    rr = np.zeros(nperm)
    s = np.zeros(nperm)
    s7 = np.zeros(nperm)
    for rl, pn, en, ex in arrs:
        p = rng.random((nperm, len(rl))).argsort(axis=1)
        a_rl, a_pn = rl[p], pn[p]
        m = a_rl[:, :-1]
        gap7 = ((en[1:] - ex[:-1]) < 7 * DAY)[None, :]     # times stay, outcomes move
        rr += (m & a_rl[:, 1:]).sum(axis=1)
        s += (a_pn[:, 1:] * m).sum(axis=1)
        s7 += (a_pn[:, 1:] * (m & gap7)).sum(axis=1)
    e = 1e-9
    perm = dict(rr=obs_rr, p_rr_hi=(rr >= obs_rr - e).mean(), p_rr_lo=(rr <= obs_rr + e).mean(), s=obs_s, p_s_lo=(s <= obs_s + e).mean(),
                p_s_hi=(s >= obs_s - e).mean(), s7=obs_7, p7_lo=(s7 <= obs_7 + e).mean(), p7_hi=(s7 >= obs_7 - e).mean(), exp_rr=rr.mean(), exp_s=s.mean())
    after = []
    for c in coins:
        for k, a in enumerate(c):
            if a["rl"]:
                for b in c[k + 1:]:
                    if b["ent"] - a["ext"] < 7 * DAY:
                        after.append((a, b))
    return dict(npairs=len(pairs), base_rl=base_rl, base_st=base_st, base_s=sum(b["pnl"] for b in nxt), out=out, gb=gb, perm=perm, after=after,
                nrl=sum(r["rl"] for r in sel), nst=sum(r["kind"] == "stop" for r in sel), ncos=sum(r["cos"] for r in sel), n=len(sel))


# ------------------------------------------------------------------ main

def main():
    p25, p26, store, outd = sys.argv[1:5]
    os.makedirs(outd, exist_ok=True)
    rows = load([p25, p26])
    bars = Bars(store)
    rng = np.random.default_rng(SEED)
    bases = [b for b in ("K0", "K5N", "K0N") if (b, "none") in rows]
    rep = []
    W = rep.append
    W("# TK-917 stage 1 (В-261) — the rule alone: per-coin dynamic size after real losses (PS-1191, PS-1192)\n")
    W("Money = engine net × 5 (500 $ margin, lev 5, p = 3); RL = stop or ≤ −10 $; W = pnl > 0. Verdict bases K0 and K5N; K0N context.\n")
    # release times for every RL trade of every list we use
    rel_all = {}
    for key in rows:
        for r in rows[key]:
            if r["rl"]:
                k = (r["sym"], r["ext"])
                if k not in rel_all:
                    rel_all[k] = None
    for k in sorted(rel_all):
        rel_all[k] = bars.release(k[0], k[1], None)
    with open(f"{outd}/releases.csv", "w") as f:
        f.write("sym,ext,t_nl,t_na\n")
        for (s, t), (a, b) in sorted(rel_all.items()):
            f.write(f"{s},{t},{a},{b}\n")

    def relv(rs):
        return {i: rel_all[(r["sym"], r["ext"])] for i, r in enumerate(rs) if r["rl"]}

    # ---------------- serial dependence
    W("\n## 1. Serial dependence — the next trade on the same coin\n")
    W("| base | years | trades · RL · stops · cosmetic | pairs | base rate next RL · stop | after RL: n · next RL · next stop · wins · Σ $ | after cosmetic: n · RL · stop · Σ $ | after W: n · RL · stop · Σ $ | RL→RL pairs vs perm mean, P(perm ≥) | Σ $ next after RL vs perm mean, P(perm ≤) | Σ $ next within 7 d, P(perm ≤) |")
    W("|---|---|---|---|---|---|---|---|---|---|---|")
    ser = {}
    gaps = []
    for b in bases:
        for ys in (["2025"], ["2026"], ["2025", "2026"]):
            s = serial(rows[(b, "none")], ys, rng)
            ser[(b, "+".join(ys))] = s
            o = s["out"]
            pr = s["perm"]
            W(f"| {b} | {'+'.join(ys)} | {s['n']} · {s['nrl']} · {s['nst']} · {s['ncos']} | {s['npairs']} | {s['base_rl'] * 100:.1f} % · {s['base_st'] * 100:.1f} % "
              f"| {o['rl']['n']} · {o['rl']['nrl']} ({o['rl']['nrl'] / max(1, o['rl']['n']) * 100:.0f} %) · {o['rl']['nst']} · {o['rl']['nw']} · {f1(o['rl']['s'])} "
              f"| {o['cos']['n']} · {o['cos']['nrl']} · {o['cos']['nst']} · {f1(o['cos']['s'])} | {o['win']['n']} · {o['win']['nrl']} · {o['win']['nst']} · {f1(o['win']['s'])} "
              f"| {pr['rr']:.0f} vs {pr['exp_rr']:.1f}, {pr['p_rr_hi']:.3f} | {f1(pr['s'])} vs {f1(pr['exp_s'])}, {pr['p_s_lo']:.3f} | {f1(pr['s7'])}, {pr['p7_lo']:.3f} |")
            for gbk in s["gb"]:
                gaps.append((b, "+".join(ys), gbk))
    W("\nBy gap since the RL (next trade on the coin): base · years · gap → n · next RL · next stop · wins · Σ $\n")
    W("| base | years | < 1 d | 1–3 d | 3–7 d | 7–30 d | > 30 d |")
    W("|---|---|---|---|---|---|---|")
    for b in bases:
        for ys in ("2025", "2026", "2025+2026"):
            cells = [g for bb, yy, g in gaps if bb == b and yy == ys]
            W(f"| {b} | {ys} | " + " | ".join(f"{g['n']} · {g['nrl']} · {g['nst']} · {g['nw']} · {f1(g['s'])}" for g in cells) + " |")
    W("\n### Every trade within 7 d after an RL on the same coin (both years, list)\n")
    for b in bases:
        s = ser[(b, "2025+2026")]
        W(f"\n**{b}** — {len(s['after'])} trades, Σ {f1(sum(x['pnl'] for _, x in s['after']))} $, stops {sum(x['kind'] == 'stop' for _, x in s['after'])}, RL {sum(x['rl'] for _, x in s['after'])}\n")
        W("| coin | RL (exit, $, kind) | next entry | gap h | next $ | next exit |")
        W("|---|---|---|---|---|---|")
        for a, x in s["after"]:
            W(f"| {a['sym'][:-4]} | {ddmm(a['ext'])} {f1(a['pnl'])} {a['kind']} | {ddmm(x['ent'])} | {(x['ent'] - a['ext']) / H:.1f} | {f1(x['pnl'])} | {x['kind']} |")

    # ---------------- cells
    res = {}
    allm = {}
    for b in bases:
        rs = rows[(b, "none")]
        rv = relv(rs)
        for rule in RULES:
            allm[(b, rule)] = mults(rs, rule, rv)
    # budget factors (cross-year)
    fac = {}
    for b in bases:
        rs = rows[(b, "none")]
        for rule in NEUTRAL:
            m = allm[(b, rule)]
            for y in YEARS:
                sel = np.array([r["year"] == y for r in rs])
                fac[(b, rule, y)] = sel.sum() / m[sel].sum()
    cells = [(rule, False) for rule in RULES] + [(rule, True) for rule in NEUTRAL]
    W("\n## 2. Cells — the rule alone (stage 1)\n")
    W("Rule (PS-1191 / PS-1192): ΔΣ > 0 in 2025 AND 2026, dd ≤ 1,2 × base dd each year; verdict on K0 and K5N.\n")
    stats = {}
    for b in bases:
        rs = rows[(b, "none")]
        prs = rows.get((b, "p"))
        bs = {y: cell_stat(rs, np.ones(len(rs)), y) for y in YEARS}
        stats[(b, "base")] = bs
        W(f"\n### {b}\n")
        W(f"Base 2025: {bs['2025']['n']} trades, Σ {f1(bs['2025']['tot'])} $, Sharpe {fsh(bs['2025']['sh'])}, dd {f0(bs['2025']['dd'])} $, gap {bs['2025']['gap']:.0f} d, stops {bs['2025']['ns']} · {f1(bs['2025']['ss'])} · "
          f"2026: {bs['2026']['n']}, Σ {f1(bs['2026']['tot'])}, Sharpe {fsh(bs['2026']['sh'])}, dd {f0(bs['2026']['dd'])}, gap {bs['2026']['gap']:.0f} d, stops {bs['2026']['ns']} · {f1(bs['2026']['ss'])}\n")
        W("| cell | what | resized / skipped 2025 · 2026 | ΔΣ 2025 [90 %] | ΔΣ 2026 [90 %] | Sharpe 25 / 26 | dd 25 / 26 (limit) | gap d 25 / 26 | placebo P 25 / 26 | stops cut 25 / 26 | p = 1 Δ 25 / 26 | Δ w/o top 3 25 / 26 | holds |")
        W("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for rule, neu in cells:
            m0 = allm[(b, rule)]
            m = m0.copy()
            if neu:
                for y in YEARS:
                    other = "2026" if y == "2025" else "2025"
                    sel = np.array([r["year"] == y for r in rs])
                    m[sel] = m0[sel] * fac[(b, rule, other)]
            name = rule + (" n" if neu else "")
            cs, dl, ci, pl, cut, p1, wo, ch = {}, {}, {}, {}, {}, {}, {}, {}
            for y in YEARS:
                sel = np.array([r["year"] == y for r in rs])
                cs[y] = cell_stat(rs, m, y)
                d = (m[sel] - 1) * np.array([r["pnl"] for r in rs])[sel]
                dl[y] = d.sum()
                yrs = [r for r, s_ in zip(rs, sel) if s_]
                dv = daily(yrs, d, *SPAN[y])
                ci[y] = boot(dv, rng)
                pn = np.array([r["pnl"] for r in yrs])
                mm = m[sel]
                draws = np.array([((rng.permutation(mm) - 1) * pn).sum() for _ in range(2000)])
                pl[y] = (draws >= dl[y]).mean()
                stp = np.array([r["kind"] == "stop" for r in yrs])
                ch[y] = int((mm != 1).sum())
                ns = stp.sum()
                cut[y] = (int((mm[stp] == 0).sum()), int(ns), int((mm == 0).sum()), len(mm), float(pn[(mm == 0) & ~stp].sum()))
                order = np.argsort(-d)
                wo[y] = d.sum() - d[order[:3]].sum()
                # p = 1 twin: the same rule on the p = 1 list
                if prs:
                    pm = mults(prs, rule, relv(prs))
                    if neu:
                        pm = pm * fac[(b, rule, "2026" if y == "2025" else "2025")]
                    psel = np.array([r["year"] == y for r in prs])
                    p1[y] = ((pm[psel] - 1) * np.array([r["pnl"] for r in prs])[psel]).sum()
                else:
                    p1[y] = float("nan")
            lim = {y: 1.2 * bs[y]["dd"] for y in YEARS}
            hold = all(dl[y] > 0 for y in YEARS) and all(cs[y]["dd"] <= lim[y] + 1e-9 for y in YEARS)
            res[(b, name)] = dict(rule=rule, neu=neu, m=m, cs=cs, dl=dl, ci=ci, hold=hold)
            cutt = " / ".join(f"{cut[y][0]} of {cut[y][1]} ({cut[y][2]} of {cut[y][3]} tr, non-stop {f1(cut[y][4])})" if cut[y][2] else "–" for y in YEARS)
            W(f"| {name} | {DESC[rule]}{' · neutral ×' + ' / '.join(f'{fac[(b, rule, o)]:.3f}'.replace('.', ',') for o in ('2026', '2025')) if neu else ''} "
              f"| {ch['2025']} · {ch['2026']} | {f1(dl['2025'])} [{f1(ci['2025'][0])}; {f1(ci['2025'][1])}] | {f1(dl['2026'])} [{f1(ci['2026'][0])}; {f1(ci['2026'][1])}] "
              f"| {fsh(cs['2025']['sh'])} / {fsh(cs['2026']['sh'])} | {f0(cs['2025']['dd'])} / {f0(cs['2026']['dd'])} ({f0(lim['2025'])} / {f0(lim['2026'])}) "
              f"| {cs['2025']['gap']:.0f} / {cs['2026']['gap']:.0f} | {pl['2025']:.2f} / {pl['2026']:.2f} | {cutt} | {f1(p1['2025'])} / {f1(p1['2026'])} "
              f"| {f1(wo['2025'])} / {f1(wo['2026'])} | {'**yes**' if hold else 'no'} |")
    # ---------------- top cells: by min of the year Δ on each verdict base
    W("\n## 3. Top cells — months and trade lists\n")
    for b in bases:
        rs = rows[(b, "none")]
        ranked = sorted([k for k in res if k[0] == b], key=lambda k: -min(res[k]["dl"].values()))[:3]
        W(f"\n### {b}: top 3 by the worse year's ΔΣ — " + ", ".join(f"{k[1]} ({f1(res[k]['dl']['2025'])} / {f1(res[k]['dl']['2026'])})" for k in ranked) + "\n")
        for y in YEARS:
            W(f"\n**{b} {y} by month** (trades · wins · Σ $ · % of 500 $ · stops)\n")
            hdr = "| month | base | " + " | ".join(k[1] for k in ranked) + " |"
            W(hdr)
            W("|---" * (2 + len(ranked)) + "|")
            months = sorted({r["day"][:7] for r in rs if r["year"] == y})
            for mo in months:
                line = [mo]
                for mm in [np.ones(len(rs))] + [res[k]["m"] for k in ranked]:
                    t = [(r, r["pnl"] * x) for r, x in zip(rs, mm) if r["day"][:7] == mo and x > 0]
                    s = sum(p for _, p in t)
                    line.append(f"{len(t)} · {sum(p > 0 for _, p in t)} · {f1(s)} · {f1(s / 5)} % · {sum(r['kind'] == 'stop' for r, _ in t)}")
                W("| " + " | ".join(line) + " |")
        for k in ranked:
            m = res[k]["m"]
            W(f"\n**{b} {k[1]} — every resized / skipped trade** (coin · entry · m · $ base → cell · Δ · exit)\n")
            W("| year | coin | entry | m | base $ | cell $ | Δ $ | exit |")
            W("|---|---|---|---|---|---|---|---|")
            ch = [(r, x) for r, x in zip(rs, m) if abs(x - 1) > 1e-12]
            for r, x in ch:
                W(f"| {r['year']} | {r['sym'][:-4]} | {ddmm(r['ent'])} | {x:.2f} | {f1(r['pnl'])} | {f1(r['pnl'] * x)} | {f1(r['pnl'] * (x - 1))} | {r['kind']} |")
            for y in YEARS:
                d = sorted([(r["pnl"] * (x - 1), r) for r, x in ch if r["year"] == y], key=lambda z: -z[0])
                top = d[:3]
                W(f"\n{y}: Δ {f1(sum(z[0] for z in d))} rests on " + "; ".join(f"{r['sym'][:-4]} {ddmm(r['ent'])} {f1(z)}" for z, r in top)
                  + f" → without them {f1(sum(z[0] for z in d[3:]))}; worst 3: " + "; ".join(f"{r['sym'][:-4]} {ddmm(r['ent'])} {f1(z)}" for z, r in d[-3:]) + "\n")
    # concurrency
    W("\n## 4. Base max concurrent positions (freed-slot refill not modelled)\n")
    for b in bases:
        for y in YEARS:
            ev = sorted([(r["ent"], 1) for r in rows[(b, "none")] if r["year"] == y] + [(r["ext"], -1) for r in rows[(b, "none")] if r["year"] == y], key=lambda z: (z[0], z[1]))
            c = mx = 0
            t3 = 0
            last = None
            for t, d in ev:
                if c >= 3 and last is not None:
                    t3 += t - last
                c += d
                mx = max(mx, c)
                last = t
            W(f"- {b} {y}: max {mx} open, time with 3 open {t3 / H:.1f} h")
    open(f"{outd}/stage1.md", "w").write("\n".join(rep) + "\n")
    with open(f"{outd}/cells.csv", "w") as f:
        f.write("base,cell,d2025,d2026,dd2025,dd2026,hold\n")
        for (b, n), v in res.items():
            f.write(f"{b},{n},{v['dl']['2025']:.4f},{v['dl']['2026']:.4f},{v['cs']['2025']['dd']:.4f},{v['cs']['2026']['dd']:.4f},{int(v['hold'])}\n")
    print("ok", file=sys.stderr)


if __name__ == "__main__":
    main()
