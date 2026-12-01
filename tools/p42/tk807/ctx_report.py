"""TK-807 v1: markdown tables from /data/p42-tk807/tk807.sqlite (bucket, cell2d, spear, edges). srv, pandas.
  python3 ctx_report.py                 -> /data/p42-tk807/report/<axis>.md (all axes), card.md (condensed 1-D tables), halves.md (agreement of halves)
Cell format `H1 / H2`; n < 20 marked with `*`."""
import json, sqlite3, os
import numpy as np, pandas as pd

OUT = "/data/p42-tk807"
c = sqlite3.connect(f"{OUT}/tk807.sqlite")
bt = pd.read_sql("select * from bucket", c)
c2 = pd.read_sql("select * from cell2d", c)
sp = pd.read_sql("select * from spear", c)
edges = json.load(open(f"{OUT}/edges.json"))


def f1(x, d=1):
    return "–" if pd.isna(x) else f"{x:.{d}f}"


def pair(g, col, d=1, nflag=None):
    a = g[g.half == "H1"].iloc[0]
    b = g[g.half == "H2"].iloc[0]
    sa = f1(a[col], d) + ("*" if nflag and a[nflag] < 20 else "")
    sb = f1(b[col], d) + ("*" if nflag and b[nflag] < 20 else "")
    return f"{sa} / {sb}"


def rng(axis, bi, nb=7):
    e = edges.get(axis, {}).get("q7")
    if not e:
        return ""
    lo = "-∞" if bi == 0 else f"{e[bi - 1]:.2f}"
    hi = "+∞" if bi == nb - 1 else f"{e[bi]:.2f}"
    return f"{lo}…{hi}"


def table_react(axis):
    d = bt[bt.axis == axis]
    lines = ["| корзина | диапазон | n сигн. (H1 / H2) | тейк раньше % | стоп раньше % | мед. MFE60 NATR | мед. MAE60 NATR | мед. MFE240 NATR | мед. MAE240 NATR | MAE60 ≥ 4 % |", "|---|---|---|---|---|---|---|---|---|---|"]
    buckets = [b for b in d.bucket.unique()]
    for i, b in enumerate(buckets):
        g = d[d.bucket == b]
        r = rng(axis, i) if b != "POP" else ""
        lines.append(f"| {b} | {r} | {pair(g, 'n', 0)} | {pair(g, 'take_pct', 1, 'n')} | {pair(g, 'stop_pct', 1, 'n')} | {pair(g, 'med_mfe60_natr', 2, 'n')} | {pair(g, 'med_mae60_natr', 2, 'n')} | {pair(g, 'med_mfe240_natr', 2, 'n')} | {pair(g, 'med_mae240_natr', 2, 'n')} | {pair(g, 'hit4_60_pct', 1, 'n')} |")
    return "\n".join(lines)


def table_trades(axis):
    d = bt[bt.axis == axis]
    lines = ["| корзина | сделок R2 (H1 / H2) | Σ $ | ср. плюс $ (n) | ср. минус без стопа $ (n) | стопы n / Σ $ | R:R со стопами / без | плюсовых % |", "|---|---|---|---|---|---|---|---|"]
    for b in d.bucket.unique():
        g = d[d.bucket == b]
        h = {x: g[g.half == x].iloc[0] for x in ("H1", "H2")}

        def p(fn):
            return " / ".join(fn(h[x]) for x in ("H1", "H2"))
        lines.append(f"| {b} | {p(lambda r: str(int(r.tr_n)) + ('*' if r.tr_n < 20 else ''))} | {p(lambda r: f1(r.tr_sum, 0))} | {p(lambda r: f1(r.win_avg, 2) + ' (' + str(int(r.win_n)) + ')')} | {p(lambda r: f1(r.small_avg, 2) + ' (' + str(int(r.small_n)) + ')')} | {p(lambda r: str(int(r.stop_n)) + ' / ' + f1(r.stop_sum, 0))} | {p(lambda r: f1(r.rr_all, 2) + ' / ' + f1(r.rr_nostop, 2))} | {p(lambda r: f1(r.win_share, 0))} |")
    return "\n".join(lines)


def table_2d(axis):
    d = c2[c2.axis == axis]
    lines = [f"| ячейка | n (H1 / H2) | тейк % | стоп % | мед. MFE60 NATR | мед. MAE60 NATR | R2 n | R2 Σ $ |", "|---|---|---|---|---|---|---|---|"]
    for b in d.bucket.unique():
        g = d[d.bucket == b]
        lines.append(f"| {b} | {pair(g, 'n', 0)} | {pair(g, 'take_pct', 1, 'n')} | {pair(g, 'stop_pct', 1, 'n')} | {pair(g, 'med_mfe60_natr', 2, 'n')} | {pair(g, 'med_mae60_natr', 2, 'n')} | {pair(g, 'tr_n', 0)} | {pair(g, 'tr_sum', 0)} |")
    return "\n".join(lines)


os.makedirs(f"{OUT}/report", exist_ok=True)
for ax in bt.axis.unique():
    open(f"{OUT}/report/{ax}.md", "w").write(f"## {ax}\n\n" + table_react(ax) + "\n\n" + table_trades(ax) + "\n")
for ax in c2.axis.unique():
    open(f"{OUT}/report/{ax}.md", "w").write(f"## {ax}\n\n" + table_2d(ax) + "\n")
# agreement of halves: for each non-POP bucket, deviation of take% from the population of its half; same sign in both halves
rows = []
for ax, g in bt.groupby("axis"):
    pop = g[g.bucket == "POP"].set_index("half")
    for b, gb in g[g.bucket != "POP"].groupby("bucket"):
        h = gb.set_index("half")
        for col in ("take_pct", "stop_pct"):
            d1 = h.loc["H1", col] - pop.loc["H1", col]
            d2 = h.loc["H2", col] - pop.loc["H2", col]
            n1, n2 = h.loc["H1", "n_race"], h.loc["H2", "n_race"]
            p1, p2 = pop.loc["H1", col] / 100, pop.loc["H2", col] / 100
            se1 = np.sqrt(max(p1 * (1 - p1), 1e-9) / max(n1, 1)) * 100
            se2 = np.sqrt(max(p2 * (1 - p2), 1e-9) / max(n2, 1)) * 100
            rows.append(dict(axis=ax, bucket=b, metric=col, d_h1=d1, d_h2=d2, z1=d1 / se1, z2=d2 / se2, n1=int(h.loc["H1", "n"]), n2=int(h.loc["H2", "n"]), agree=int(np.sign(d1) == np.sign(d2) and n1 >= 20 and n2 >= 20)))
ag = pd.DataFrame(rows)
ag.to_sql("agree", c, if_exists="replace", index=False)
c.commit()
ag.to_csv(f"{OUT}/report/agree.csv", index=False)
print("axes", bt.axis.nunique(), "2d", c2.axis.nunique(), "agree rows", len(ag))
