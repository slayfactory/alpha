#!/usr/bin/env python3
"""TK-947 step 4: old universe → new universe, per year AND month, cells K0 (c0) and K5N (c5n).
Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L. Classes (TK-945): stop = engine stop exit; small loss = non-stop ≤ 0 $; win > 0 $.
hi = new P&L highs on the year curve (closed trades by exit time); gap = longest days without a new high (year start … year end, TK-663 method).
  python3 cmp.py <new root> <out md> [<honest dir>]     (srv, stdlib)
Old roots: 2025 /data/tk904/run/hist/yNN, 2026 /data/tk903/gate/{hist/<w>,fwd}. New root: <new>/hist/<w>/<cell> when present, else the old cell (window not re-run).
"""
import csv, collections, datetime as dt, os, sys

NEW = OUT = HON = None
DAY = 86_400_000
T25 = {"y01": "2024-12-12", "y02": "2025-01-12", "y03": "2025-02-09", "y04": "2025-03-12", "y05": "2025-04-11", "y06": "2025-05-12", "y07": "2025-06-11",
       "y08": "2025-07-12", "y09": "2025-08-12", "y10": "2025-09-11", "y11": "2025-10-12", "y12": "2025-11-11"}
W25 = [(f"y{m:02d}", T25[f"y{m:02d}"], f"2025-{m:02d}-01", (dt.date(2025 + m // 12, m % 12 + 1, 1) - dt.timedelta(days=1)).isoformat()) for m in range(1, 13)]
W26 = [("m01", "2025-12-12", "2026-01-01", "2026-01-31"), ("m02", "2026-01-12", "2026-02-01", "2026-02-28"), ("m03", "2026-02-09", "2026-03-01", "2026-03-31"),
       ("m04", "2026-03-12", "2026-04-01", "2026-04-30"), ("m05", "2026-04-11", "2026-05-01", "2026-05-31"), ("m06", "2026-05-12", "2026-06-01", "2026-06-30"),
       ("wa", "2026-06-17", "2026-07-01", "2026-08-25"), ("wb", "2026-07-25", "2026-08-26", "2026-09-24"), ("wc", "2026-09-01", "2026-09-25", "2026-11-13"),
       ("n1", "2026-10-25", "2026-11-14", "2026-11-24"), ("fwd", "2026-11-05", "2026-11-25", "2026-12-04")]
FWD_FORCED_AFTER = "2026-12-03"
OLD = {w: f"/data/tk904/run/hist/{w}" for w, *_ in W25}
OLD.update({w: f"/data/tk903/gate/hist/{w}" for w, *_ in W26})
OLD["fwd"] = "/data/tk903/gate/fwd"
CELLS = [("K0", "c0"), ("K5N", "c5n")]


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)


def day_of(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).date().isoformat()


def ld(path, w, t0, lo, hi):
    b, out = ms(t0), []
    for r in csv.DictReader(open(f"{path}/short-trades.csv")):
        ent = b + int(r["entry_ms"])
        d = day_of(ent)
        if not (lo <= d <= hi):
            continue
        if w == "fwd" and d > FWD_FORCED_AFTER and r["kind"] == "forced":
            continue
        pnl = float(r["net"]) * 5.0
        cl = "stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small"
        out.append(dict(w=w, sym=r["sym"], ent=ent, ext=b + int(r["exit_ms"]), day=d, pnl=pnl, cl=cl, kind=r["kind"]))
    return out


def load(cell, new, root=None):
    root = root or NEW
    rows, src = [], {}
    for w, t0, lo, hi in W25 + W26:
        p = f"{root}/hist/{w}/{cell}" if new else f"{OLD[w]}/{cell}"
        if new and not os.path.exists(f"{p}/short-trades.csv"):
            p = f"{OLD[w]}/{cell}"
        src[w] = p
        rows += ld(p, w, t0, lo, hi)
    return rows, src


def curve(rows, y0, y1):
    rows = sorted(rows, key=lambda r: r["ext"])
    cum = peak = 0.0
    last, hi, gaps = ms(y0), 0, []
    for r in rows:
        cum += r["pnl"]
        if cum > peak + 1e-9:
            gaps.append(r["ext"] - last)
            peak, last, hi = cum, r["ext"], hi + 1
    gaps.append(ms(y1) + DAY - last)
    return hi, max(gaps) / DAY


def summ(rows):
    s = dict(n=len(rows), tot=sum(r["pnl"] for r in rows))
    for c in ("stop", "small", "win"):
        x = [r["pnl"] for r in rows if r["cl"] == c]
        s[c] = (len(x), sum(x))
    return s


def f(s):
    return (f"{s['n']} | {s['stop'][0]} · {s['stop'][1]:+.1f} | {s['small'][0]} · {s['small'][1]:+.1f} | {s['win'][0]} · {s['win'][1]:+.1f} | {s['tot']:+.1f}")


def uni_n(month):
    """honest coins of the month (tape on >= 1 day), from <honest dir>/months.tsv; old = the run's symbol file sizes are given by audit.md"""
    return MON.get(month, "")


def main():
    global NEW, OUT, HON, MON
    NEW, OUT = sys.argv[1], sys.argv[2]
    HON = sys.argv[3] if len(sys.argv) > 3 else None
    MON = {}
    if HON and os.path.exists(f"{HON}/months.tsv"):
        for r in csv.DictReader(open(f"{HON}/months.tsv"), delimiter="\t"):
            MON[r["month"]] = r["coins_tape"]

    o = ["# TK-947 old universe → new universe (K0 = c0, K5N = c5n; 500 $ margin, lev 5, p = 3, simple P&L)\n"]
    for name, cell in CELLS:
        A, sa = load(cell, False)
        B, sb = load(cell, True)
        o.append(f"\n## {name}\n\nwindows re-run: {', '.join(w for w in sb if sb[w] != sa[w]) or 'none'}\n")
        for y, y0, y1 in (("2025", "2025-01-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-04")):
            a = [r for r in A if r["day"][:4] == y]
            b = [r for r in B if r["day"][:4] == y]
            ha, ga = curve(a, y0, y1)
            hb, gb = curve(b, y0, y1)
            o.append(f"\n### {name} {y}\n\n| month | honest coins | trades old → new | stops n · $ old | stops new | small losses old | small new | wins old | wins new | Σ $ old → new |\n|---|---|---|---|---|---|---|---|---|---|\n")
            for m in sorted({r["day"][:7] for r in a + b}):
                x, z = summ([r for r in a if r["day"][:7] == m]), summ([r for r in b if r["day"][:7] == m])
                o.append(f"| {m} | {uni_n(m)} | {x['n']} → {z['n']} | {x['stop'][0]} · {x['stop'][1]:+.1f} | {z['stop'][0]} · {z['stop'][1]:+.1f} | "
                         f"{x['small'][0]} · {x['small'][1]:+.1f} | {z['small'][0]} · {z['small'][1]:+.1f} | {x['win'][0]} · {x['win'][1]:+.1f} | "
                         f"{z['win'][0]} · {z['win'][1]:+.1f} | {x['tot']:+.1f} → {z['tot']:+.1f} |\n")
            x, z = summ(a), summ(b)
            o.append(f"| **{y}** | | {x['n']} → {z['n']} | {x['stop'][0]} · {x['stop'][1]:+.1f} | {z['stop'][0]} · {z['stop'][1]:+.1f} | {x['small'][0]} · {x['small'][1]:+.1f} | "
                     f"{z['small'][0]} · {z['small'][1]:+.1f} | {x['win'][0]} · {x['win'][1]:+.1f} | {z['win'][0]} · {z['win'][1]:+.1f} | {x['tot']:+.1f} → {z['tot']:+.1f} |\n")
            o.append(f"\nnew highs {ha} → {hb}; longest gap {ga:.0f} → {gb:.0f} d\n")
            # trade diff by key (window, coin, entry)
            ka = {(r["sym"], r["ent"]): r for r in a}
            kb = {(r["sym"], r["ent"]): r for r in b}
            gone = [ka[k] for k in ka if k not in kb]
            new = [kb[k] for k in kb if k not in ka]
            chg = [(ka[k], kb[k]) for k in ka if k in kb and abs(ka[k]["pnl"] - kb[k]["pnl"]) > 1e-9]
            o.append(f"\ntrade diff: new {len(new)} ({f(summ(new))}); gone {len(gone)} ({f(summ(gone))}); same entry, other P&L {len(chg)} "
                     f"(Δ {sum(q['pnl'] - p['pnl'] for p, q in chg):+.1f} $)\n")
            bycoin = collections.defaultdict(list)
            for r in new:
                bycoin[r["sym"]].append(r)
            top = sorted(bycoin.items(), key=lambda kv: -abs(sum(r["pnl"] for r in kv[1])))[:12]
            if top:
                o.append("\n| coin (new trades) | n | stops n · $ | small n · $ | wins n · $ | Σ $ |\n|---|---|---|---|---|---|\n")
                for s, rs in top:
                    q = summ(rs)
                    o.append(f"| {s} | {q['n']} | {q['stop'][0]} · {q['stop'][1]:+.1f} | {q['small'][0]} · {q['small'][1]:+.1f} | {q['win'][0]} · {q['win'][1]:+.1f} | {q['tot']:+.1f} |\n")
            if new or gone:
                o.append("\n<details><summary>trade list (new + / gone −)</summary>\n\n| ± | day | coin | class | $ |\n|---|---|---|---|---|\n")
                for r in sorted([("+", r) for r in new] + [("−", r) for r in gone], key=lambda t: t[1]["ent"]):
                    o.append(f"| {r[0]} | {r[1]['day']} | {r[1]['sym']} | {r[1]['cl']} | {r[1]['pnl']:+.2f} |\n")
                o.append("\n</details>\n")
    open(OUT, "w").write("".join(o))
    print("".join(o)[:6000])


if __name__ == "__main__":
    main()
