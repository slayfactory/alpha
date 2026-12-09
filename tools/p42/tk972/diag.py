#!/usr/bin/env python3
"""TK-972 step 1 (owner 09.12 «вытягивать месяцы до 3% без плечей»): why are months weak? Stored TK-960 engine cells, no recompute (В-213).

  python diag.py <out.md> <out.json>          (srv; needs numpy + zstandard for the market regime)

Lines: K0N + e 0,25 (b2 x_e25_cn), K5N + e 0,25 (b3 k5n_e25) — the same lists as TK-971 owner_months.py (gate: month % equal to L-860).
% = month Σ $ ÷ 5 ÷ 1 500 $ × 100 (unleveraged, 3 × 500 $ notional). Classes: stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $.
Weak / good split at 3 % (owner bar), with 0,6 % and 1,5 % beside. Market regime per month: BTC % (first → last close), BTC daily
realized vol, alt breadth = share of `.m42` coins that fell over the month and their median % (coins with bars on both ends).
"""
import collections
import datetime as dt
import json
import os
import statistics as S
import sys

sys.path.insert(0, "/data/tk960/code")
sys.path.insert(0, "/data/tk971")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import owner_months as OM  # noqa: E402

BASIS = 1500.0
LINES = [("K0N + e 0,25", "/data/tk960/b2", "x_e25_cn"), ("K5N + e 0,25", "/data/tk960/b3", "k5n_e25")]
BARS = [0.6, 1.5, 3.0]
# L-860 month % (TK-971 owner table) — gate
L860 = {"K0N + e 0,25": [-1.13, 3.81, 1.96, 1.03, 1.71, 0.12, 1.45, -0.68, 0.39, 0.30, 3.43, 2.37, 1.74, 1.43, 0.45, 1.19, 2.83, -0.04, 0.62, 0.63, 2.35, 0.01, 1.27],
        "K5N + e 0,25": [-0.33, 0.77, 1.54, -0.44, 0.52, -0.13, 0.19, -0.62, 1.72, 0.08, 3.46, 1.82, 2.12, 1.12, 1.00, 1.36, 2.77, 0.38, 1.10, 1.27, 2.91, -0.42, 1.28]}
TZ = 4 * 3_600_000  # GMT+4


def f(x, d=2):
    return f"{x:+.{d}f}".replace(".", ",").replace("-", "−")


def u(x, d=1):
    return f"{x:.{d}f}".replace(".", ",")


def mstat(rs):
    st = [r["pnl"] for r in rs if r["cl"] == "stop"]
    sm = [r["pnl"] for r in rs if r["cl"] == "small"]
    w = [r["pnl"] for r in rs if r["cl"] == "win"]
    tot = sum(r["pnl"] for r in rs)
    loss = st + sm
    aw = sum(w) / len(w) if w else 0.0
    al = -sum(loss) / len(loss) if loss else 0.0
    # stop clusters
    sd = collections.Counter(r["day"] for r in rs if r["cl"] == "stop")
    sc = collections.Counter(r["sym"] for r in rs if r["cl"] == "stop")
    return dict(n=len(rs), usd=tot, pct=100 * tot / 5 / BASIS, st_n=len(st), st_usd=sum(st), sm_n=len(sm), sm_usd=sum(sm), w_n=len(w), w_usd=sum(w),
                aw=aw, al=al, ast=-sum(st) / len(st) if st else 0.0, asm=-sum(sm) / len(sm) if sm else 0.0, rr=aw / al if al else 0.0,
                wr=100 * len(w) / len(rs) if rs else 0.0, days=len({r["day"] for r in rs}),
                st_days2=sum(1 for v in sd.values() if v >= 2), st_in_days2=sum(v for v in sd.values() if v >= 2), st_day_max=max(sd.values(), default=0),
                st_coin2=sum(1 for v in sc.values() if v >= 2), st_in_coin2=sum(v for v in sc.values() if v >= 2))


def regime():
    try:
        import numpy as np  # noqa: F401
        import bars42 as B
    except ImportError as e:
        return {"err": str(e)}
    store = "/data/bars/m42"
    mons = OM.months()
    bounds = {}
    for m in mons:
        y, mo = int(m[:4]), int(m[5:])
        d0 = dt.date(y, mo, 1)
        d1 = dt.date(y + mo // 12, mo % 12 + 1, 1) - dt.timedelta(days=1)
        bounds[m] = ((d0 - dt.date(1970, 1, 1)).days, (d1 - dt.date(1970, 1, 1)).days)

    def closes(path, want):
        b, days, _ = B.read_store(path)
        idx = {d: (off, ln) for d, off, ln in days}
        out = {}
        for d in want:
            if d in idx:
                off, ln = idx[d]
                c = B.decode_day(b[off:off + ln])[3]
                nz = c[c > 0]
                if len(nz):
                    out[d] = (int(nz[0]), int(nz[-1]))
        return out

    allb = sorted({d for a, z in bounds.values() for d in (a, z)})
    reg = {m: dict(coins=0, fell=0, rets=[]) for m in mons}
    for fn in sorted(os.listdir(store)):
        if not fn.endswith(".m42"):
            continue
        cl = closes(f"{store}/{fn}", allb)
        for m, (a, z) in bounds.items():
            if a in cl and z in cl:
                r = 100 * (cl[z][1] / cl[a][0] - 1)
                reg[m]["coins"] += 1
                reg[m]["fell"] += r < 0
                reg[m]["rets"].append(r)
    btc_days = sorted({d for a, z in bounds.values() for d in range(a, z + 1)})
    bc = closes(f"{store}/BTCUSDT.m42", btc_days)
    for m, (a, z) in bounds.items():
        r = reg[m]
        r["alt_med"] = S.median(r["rets"]) if r["rets"] else None
        r["fell_pct"] = 100 * r["fell"] / r["coins"] if r["coins"] else None
        del r["rets"]
        ds = [bc[d][1] for d in range(a, z + 1) if d in bc]
        r["btc"] = 100 * (bc[z][1] / bc[a][0] - 1) if a in bc and z in bc else None
        dr = [100 * (ds[i] / ds[i - 1] - 1) for i in range(1, len(ds))]
        r["btc_vol"] = S.pstdev(dr) if len(dr) > 2 else None
        r["btc_range"] = 100 * (max(ds) / min(ds) - 1) if ds else None
    return reg


def group(ms_, keys):
    """per-month means over a set of months"""
    g = [ms_[k] for k in keys]
    if not g:
        return None
    n = len(g)
    out = {k: sum(x[k] for x in g) / n for k in ("pct", "usd", "n", "st_n", "st_usd", "sm_n", "sm_usd", "w_n", "w_usd", "st_days2", "st_in_days2", "st_coin2", "days")}
    W = sum(x["w_usd"] for x in g)
    Wn = sum(x["w_n"] for x in g)
    L = -sum(x["st_usd"] + x["sm_usd"] for x in g)
    Ln = sum(x["st_n"] + x["sm_n"] for x in g)
    Sn = sum(x["st_n"] for x in g)
    Mn = sum(x["sm_n"] for x in g)
    out.update(months=n, aw=W / Wn if Wn else 0, al=L / Ln if Ln else 0, rr=(W / Wn) / (L / Ln) if Wn and Ln else 0,
               ast=-sum(x["st_usd"] for x in g) / Sn if Sn else 0, asm=-sum(x["sm_usd"] for x in g) / Mn if Mn else 0,
               wr=100 * Wn / sum(x["n"] for x in g), st_share=100 * Sn / sum(x["n"] for x in g), sm_share=100 * Mn / sum(x["n"] for x in g))
    return out


def decomp(gw, gg):
    """Σ $ / month gap good − weak split into: fewer trades (all classes scaled by trade count), more stops, more small losses, smaller wins."""
    gap = gg["usd"] - gw["usd"]
    # count effect: weak month's class mix and per-class averages, at the good trade count
    k = gg["n"] / gw["n"] if gw["n"] else 0
    trades = gw["usd"] * (k - 1)
    # mix + size, at the good trade count
    nst_w, nsm_w, nw_w = gw["st_n"] * k, gw["sm_n"] * k, gw["w_n"] * k
    stop_n = -(gg["st_n"] - nst_w) * gw["ast"]
    stop_sz = -gg["st_n"] * (gg["ast"] - gw["ast"])
    sm_n = -(gg["sm_n"] - nsm_w) * gw["asm"]
    sm_sz = -gg["sm_n"] * (gg["asm"] - gw["asm"])
    w_n = (gg["w_n"] - nw_w) * gw["aw"]
    w_sz = gg["w_n"] * (gg["aw"] - gw["aw"])
    parts = dict(trades=trades, stop_n=stop_n, stop_size=stop_sz, small_n=sm_n, small_size=sm_sz, win_n=w_n, win_size=w_sz)
    parts["resid"] = gap - sum(parts.values())
    parts["gap"] = gap
    return parts


def main():
    out_md, out_js = sys.argv[1], sys.argv[2]
    mons = OM.months()
    reg = regime()
    data, gate = {}, []
    stops_all = {}
    for name, root, cell in LINES:
        rs = OM.load(root, cell)
        for r in rs:
            r["h4"] = dt.datetime.fromtimestamp((r["ent"] + TZ) / 1000, dt.timezone.utc).hour
        ms_ = {m: mstat([r for r in rs if r["mo"] == m]) for m in mons}
        got = [round(ms_[m]["pct"], 2) for m in mons]
        gate.append((name, got == L860[name], [m for m, a, b in zip(mons, got, L860[name]) if a != b]))
        splits = {}
        for bar in BARS:
            weak = [m for m in mons if ms_[m]["pct"] < bar]
            good = [m for m in mons if ms_[m]["pct"] >= bar]
            gw, gg = group(ms_, weak), group(ms_, good)
            splits[str(bar)] = dict(weak=weak, good=good, gw=gw, gg=gg, dec=decomp(gw, gg) if gw and gg else None)
        # stop clusters: hours, days, coins — weak (< 3 %) vs good (≥ 0,6 %… whole set)
        st = [r for r in rs if r["cl"] == "stop" and r["mo"] in mons]
        hours = {lab: collections.Counter(r["h4"] for r in st if (ms_[r["mo"]]["pct"] < 0.6) == (lab == "weak06")) for lab in ("weak06", "good06")}
        allh = collections.Counter(r["h4"] for r in rs if r["mo"] in mons)
        stops_all[name] = [dict(day=r["day"], sym=r["sym"], h=r["h4"], usd=r["pnl"], mo=r["mo"]) for r in st]
        data[name] = dict(months=ms_, splits=splits, hours=hours, hours_all=allh)
    W = []
    o = W.append
    o("## TK-972 step 1 — why months fall short (unleveraged % per month, owner bar 3 %)\n")
    o("Basis: % = month Σ $ ÷ 5 ÷ 1 500 $ × 100 (3 × 500 $ notional, no leverage); $ columns at 500 $ margin × 5 (the P-42 $). Stored TK-960 cells, no recompute. "
      "Gate: month % equal to L-860 (TK-971): " + "; ".join(f"{n} {'PASS' if ok else 'FAIL ' + str(bad)}" for n, ok, bad in gate) + ".\n")
    o("Market: BTC % = first → last close of the month; BTC vol = st. dev. of daily % ; alts fell = share of `.m42` coins down over the month (median alt %).\n")
    for name in data:
        ms_ = data[name]["months"]
        o(f"\n### {name} — per month\n")
        o("| month | % | trades | stops n · $ | small n · $ | wins n · $ | avg win / avg loss $ (stop · small) | R:R | WR % | stop days ≥ 2 (stops) · max/day | coins ≥ 2 stops | BTC % · vol | alts fell % · median |")
        o("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for m in mons:
            x = ms_[m]
            g = reg.get(m, {}) if isinstance(reg, dict) else {}
            rg = (f"{f(g['btc'], 1)} · {u(g['btc_vol'], 1)}" if g.get("btc") is not None else "–") + " | " + \
                 (f"{u(g['fell_pct'], 0)} · {f(g['alt_med'], 1)}" if g.get("fell_pct") is not None else "–")
            flag = "**" if x["pct"] < 3 else ""
            o(f"| {m} | {flag}{f(x['pct'])}{flag} | {x['n']} | {x['st_n']} · {f(x['st_usd'], 0)} | {x['sm_n']} · {f(x['sm_usd'], 0)} | {x['w_n']} · {f(x['w_usd'], 0)} | "
              f"{u(x['aw'])} / {u(x['al'])} ({u(x['ast'])} · {u(x['asm'])}) | {u(x['rr'], 2)} | {u(x['wr'], 0)} | {x['st_days2']} ({x['st_in_days2']}) · {x['st_day_max']} | {x['st_coin2']} | {rg} |")
        o(f"\n### {name} — weak vs good months (means per month)\n")
        o("| bar | group | months | % | trades | stops n · $ | small n · $ | wins n · $ | avg win | avg stop | avg small | R:R | WR % | stop share % | stop days ≥ 2 |")
        o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for bar in BARS:
            sp = data[name]["splits"][str(bar)]
            for lab, g in (("weak", sp["gw"]), ("good", sp["gg"])):
                if not g:
                    o(f"| {u(bar)} % | {lab} | 0 | | | | | | | | | | | | |")
                    continue
                o(f"| {u(bar)} % | {lab} | {g['months']} | {f(g['pct'])} | {u(g['n'])} | {u(g['st_n'])} · {f(g['st_usd'], 0)} | {u(g['sm_n'])} · {f(g['sm_usd'], 0)} | "
                  f"{u(g['w_n'])} · {f(g['w_usd'], 0)} | {u(g['aw'])} | {u(g['ast'])} | {u(g['asm'])} | {u(g['rr'], 2)} | {u(g['wr'], 0)} | {u(g['st_share'])} | {u(g['st_days2'])} |")
        o(f"\n### {name} — gap good − weak, $ per month, split by cause\n")
        o("| bar | gap $ | fewer trades | more stops (n) | bigger stops | more small losses (n) | bigger small losses | fewer wins (n) | smaller wins | resid |")
        o("|---|---|---|---|---|---|---|---|---|---|")
        for bar in BARS:
            d = data[name]["splits"][str(bar)]["dec"]
            if d:
                o(f"| {u(bar)} % | {f(d['gap'], 0)} | {f(d['trades'], 0)} | {f(d['stop_n'], 0)} | {f(d['stop_size'], 0)} | {f(d['small_n'], 0)} | {f(d['small_size'], 0)} | "
                  f"{f(d['win_n'], 0)} | {f(d['win_size'], 0)} | {f(d['resid'], 0)} |")
        hw, hg, ha = data[name]["hours"]["weak06"], data[name]["hours"]["good06"], data[name]["hours_all"]
        o(f"\nStops by entry hour GMT+4 (weak < 0,6 % / other months; all trades): " +
          ", ".join(f"{h}: {hw.get(h, 0)}/{hg.get(h, 0)} ({ha.get(h, 0)})" for h in range(24) if ha.get(h, 0)) + "\n")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")
    json.dump(dict(gate=gate, regime=reg, lines={k: dict(months=v["months"], splits=v["splits"]) for k, v in data.items()}, stops=stops_all),
              open(out_js, "w", encoding="utf-8"), ensure_ascii=False, indent=1, default=str)
    print("gate", gate)


if __name__ == "__main__":
    main()
