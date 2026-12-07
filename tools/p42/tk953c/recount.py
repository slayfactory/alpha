"""TK-953 critic: recount the year / month lines from out/trades-*.csv (to the cent), add-on lot lines, base Σ from base_pnl."""
import csv, datetime as dt, glob, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tk943"))
import metrics as M
D = sys.argv[1]
def ms(s): return int(dt.datetime.strptime(s, "%Y-%m-%d %H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
for f in sorted(glob.glob(f"{D}/trades-*.csv")):
    R = list(csv.DictReader(open(f)))
    tr = [dict(t=ms(r["entry_utc"]), pnl=float(r["pnl"]), out=r["out"]) for r in R]
    L = M.lines(tr); c = M.curve(tr)
    fx = lambda d: f"{d[0]}·{d[1]:+.2f}"
    s = f"{os.path.basename(f)}: n {L['n']} st {fx(L['stop'])} sm {fx(L['small'])} w {fx(L['win'])} Σ {L['sum']:+.2f} hi {c[0]} gap {c[1]:.1f} dd {c[2]:.2f} | base Σ {sum(float(r['base_pnl']) for r in R):+.2f}"
    for lot in ("lot2", "lot3"):
        x = [r for r in R if r[lot] == "1"]
        if x and lot == "lot3":
            d = {"stop": [0, 0.0], "small": [0, 0.0], "win": [0, 0.0]}
            for r in x:
                p = float(r["lot3_pnl"]); k = "stop" if r["lot3_kind"] == "stop" else ("win" if p > 0 else "small")
                d[k][0] += 1; d[k][1] += p
            top = sorted(float(r["lot3_pnl"]) for r in x)[::-1]
            s += f" | add-on n {len(x)} st {d['stop'][0]}·{d['stop'][1]:+.2f} sm {d['small'][0]}·{d['small'][1]:+.2f} w {d['win'][0]}·{d['win'][1]:+.2f} Σ {sum(top):+.2f} no-top3 {sum(top[3:]):+.2f}"
            mo = {}
            for r in x: mo.setdefault(r["entry_utc"][:7], 0.0); mo[r["entry_utc"][:7]] += float(r["lot3_pnl"])
            s += " | months " + " ".join(f"{k[2:]}:{v:+.0f}" for k, v in sorted(mo.items()))
    print(s)
