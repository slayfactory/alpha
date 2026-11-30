"""TK-787: таблица метрик прогонов review_loop (res/trades.json) против базы + снятые / новые сделки.

  python tools/p42/archive/tk787_table.py <база.json> <имя=файл.json> ...   [--diff A B] [--ids "SYM@время ..."]

Метрики (В-169, п. 35): сделок, Σ $, на сделку, просадка $ (% от 500 $) по времени выхода, дольше всего без нового максимума
(сутки между новыми максимумами от 25.09 00:00 GMT+4; среднее; хвост — от последнего максимума до 25.11 00:00), Шарп по сделкам × √n.
Сделка ключом (монета, минута входа сигнала). Найдено на этих данных, не проверено вперёд.
"""
import json
import math
import sys
import datetime as dt

TZ = dt.timezone(dt.timedelta(hours=4))
T0 = dt.datetime(2026, 9, 25, tzinfo=TZ).timestamp() * 1000
T1 = dt.datetime(2026, 11, 25, tzinfo=TZ).timestamp() * 1000
DAY = 86400000.0
MARGIN = 500.0


def load(p):
    return sorted(json.load(open(p, encoding="utf-8")), key=lambda r: r["exit_ms"])


def metrics(rows):
    pn = [r["pnl"] for r in rows]
    n = len(pn)
    cum = peak = dd = 0.0
    hi_t = T0
    gaps = []
    for r in rows:
        cum += r["pnl"]
        if cum > peak:
            gaps.append((r["exit_ms"] - hi_t) / DAY)
            hi_t, peak = r["exit_ms"], cum
        dd = max(dd, peak - cum)
    tail = (T1 - hi_t) / DAY
    mean = sum(pn) / n
    sd = math.sqrt(sum((x - mean) ** 2 for x in pn) / (n - 1))
    return dict(n=n, s=sum(pn), m=mean, dd=dd, ddp=dd / MARGIN * 100, mx=max(gaps + [tail]), av=sum(gaps) / len(gaps), tail=tail, sh=mean / sd * math.sqrt(n))


def key(r):
    return (r["sym"], r["sig_min"])


def fmt_t(ms):
    return dt.datetime.fromtimestamp(ms / 1000, TZ).strftime("%d.%m %H:%M")


def show(name, m):
    c = lambda v, d=2: f"{v:.{d}f}".replace(".", ",")
    print(f"| {name} | {m['n']} | {c(m['s'])} | {c(m['m'], 3)} | {c(m['dd'])} ({c(m['ddp'], 1)} %) | {c(m['mx'], 1)} сут | {c(m['av'], 1)} сут | {c(m['tail'], 1)} сут | {c(m['sh'])} |")


def diff(a, b, la, lb):
    ka, kb = {key(r): r for r in a}, {key(r): r for r in b}
    print(f"\nснятые ({la} → нет в {lb}):")
    for k in sorted(set(ka) - set(kb), key=lambda k: ka[k]["entry_ms"]):
        r = ka[k]
        print(f"  {r['sym']} {fmt_t(r['entry_ms'])} {r['pnl']:+.2f} $ ({r['kind']})")
    print(f"новые (нет в {la} → есть в {lb}):")
    for k in sorted(set(kb) - set(ka), key=lambda k: kb[k]["entry_ms"]):
        r = kb[k]
        print(f"  {r['sym']} {fmt_t(r['entry_ms'])} {r['pnl']:+.2f} $ ({r['kind']})")
    ch = [(ka[k], kb[k]) for k in set(ka) & set(kb) if abs(ka[k]["pnl"] - kb[k]["pnl"]) > 1e-9]
    print(f"общие с другим P&L ({len(ch)}):")
    for x, y in sorted(ch, key=lambda p: p[0]["entry_ms"]):
        print(f"  {x['sym']} {fmt_t(x['entry_ms'])} {x['pnl']:+.2f} → {y['pnl']:+.2f} $ ({x['kind']} → {y['kind']})")


if __name__ == "__main__":
    args = sys.argv[1:]
    runs = []
    for a in args:
        if a.startswith("--"):
            break
        nm, _, p = a.rpartition("=")
        runs.append((nm, p or nm, load(p or nm)))
    print("| | сделок | Σ $ | на сделку $ | просадка $ (% от 500 $) | дольше без макс. | среднее | хвост | Шарп |\n|---|---|---|---|---|---|---|---|---|")
    for nm, _, rows in runs:
        show(nm, metrics(rows))
    if "--diff" in args:
        i = args.index("--diff")
        names = {nm: rows for nm, _, rows in runs}
        diff(names[args[i + 1]], names[args[i + 2]], args[i + 1], args[i + 2])
    if "--ids" in args:
        names = {nm: rows for nm, _, rows in runs}
        i = args.index("--ids")
        for t in args[i + 1].split():
            sym, _, ts = t.partition("@")
            for nm, rows in names.items():
                for r in rows:
                    if r["sym"] == sym and fmt_t(r["entry_ms"]).startswith(ts):
                        print(f"{nm}: {sym} {fmt_t(r['entry_ms'])} {r['pnl']:+.2f} $ {r['kind']}")
