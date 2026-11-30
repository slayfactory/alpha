#!/usr/bin/env python3
"""TK-793: проверка гипотез R1 / R2 на невиденных сутках 01.01–24.09.2026 по протоколу PS-1098 (П-42 §13.84.4). Только srv, stdlib.

  python3 tk793_oos.py run <бинарь> <каталог> [окно]  # 3 кандидата × окна m01…m06, wa, wb: штатный `breakout tick --graph`, один процесс на окно
  python3 tk793_oos.py report <каталог> [<sqlite>]   # метрики по месяцам и за набор, правило вердикта PS-1098 (механически)

Кандидаты (ключи — ровно как в /data/p42-tk790/check-ps1096/variants.txt, проверенные обычным движком против клеток grid.sqlite):
  base — граф fx300rk-jw33-0221 без ключей; r1 — L105; r2 — L050.
Окна и сутки входа (по дате входа = T0 + entry_ms // сутки): m01…m06 — свой календарный месяц, wa — 01.07–25.08, wb — 26.08–24.09.
Монеты — как у окон проекта: m0N — c539 ∩ список месяца (/data/p42-tk700/universe), wa / wb — symbols-crypto.txt окна (c539 ∩ данные окна).
Метрики — как в PS-1096: Σ $ = Σ net (после комиссий и фандинга), Шарп по сделкам = среднее / станд. откл. net (ddof 1, не годовой), просадка $ / перехай — `tk684_metrics`
(суточный ряд по дню ВХОДА, нули в сутки без сделок, маржа 250 $); в справке — годовой Шарп суточного ряда и просадка по порядку сделок."""
from __future__ import annotations

import calendar
import csv
import datetime
import json
import math
import os
import sqlite3
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.dirname(HERE))   # tk684_metrics лежит в tools/p42 (на srv — рядом со скриптом)
import tk684_metrics as M  # noqa: E402

D = datetime.date
DAY_MS = 86_400_000
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
# (окно, T0, первые сутки входа, последние сутки входа, файл монет)
WINDOWS = [
    ("m01", "2025-12-12", "2026-01-01", "2026-01-31", "/data/p42-tk700/universe/m01.txt"),
    ("m02", "2026-01-12", "2026-02-01", "2026-02-28", "/data/p42-tk700/universe/m02.txt"),
    ("m03", "2026-02-09", "2026-03-01", "2026-03-31", "/data/p42-tk700/universe/m03.txt"),
    ("m04", "2026-03-12", "2026-04-01", "2026-04-30", "/data/p42-tk700/universe/m04.txt"),
    ("m05", "2026-04-11", "2026-05-01", "2026-05-31", "/data/p42-tk700/universe/m05.txt"),
    ("m06", "2026-05-12", "2026-06-01", "2026-06-30", "/data/p42-tk700/universe/m06.txt"),
    ("wa", "2026-06-17", "2026-07-01", "2026-08-25", "/data/p42-tk621/wa/symbols-crypto.txt"),
    ("wb", "2026-07-25", "2026-08-26", "2026-09-24", "/data/p42-tk621/wb/symbols-crypto.txt"),
]
VARIANTS = [
    ("base", ""),
    ("r1", "tf=60 k=1 d=0.5 n_bounce=2 tau=0.15 e=0.3 e2=0.05 natr_min=0.3 t1h=0.6 t24=20 fw=60 fx=240"),
    ("r2", "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"),
]
MONTHS = list(range(1, 10))
MNAME = ["янв", "фев", "мар", "апр", "май", "июн", "июл", "авг", "сен"]
DAY0, DAYN = D(2026, 1, 1), D(2026, 9, 24)
NDAYS = (DAYN - DAY0).days + 1          # 267


def cmd_run(binp, out, only=None):
    os.makedirs(out, exist_ok=True)
    vf = f"{out}/variants.txt"
    open(vf, "w").write("".join(f"{lab} {keys}".rstrip() + "\n" for lab, keys in VARIANTS))
    for w, t0, lo, hi, symf in WINDOWS:
        if only and w != only:
            continue
        syms = open(symf).read().strip()
        env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
        cmd = [binp, "breakout", "tick", "--cache", f"/data/p42-tk621/{w}/cache", "--trades", f"/data/p42-tk621/{w}/aggtrades", "--variants", vf, "--out", f"{out}/{w}",
               "--symbols", syms, "--threads", "7", "--cap-gb", "20", "--tick-store", "/data/p42-tk599/tick-store", "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5",
               "--graph", GRAPH]
        t = datetime.datetime.now()
        rc = subprocess.run(cmd, env=env, stdout=open(f"{out}/{w}.log", "w"), stderr=subprocess.STDOUT).returncode
        with open(f"{out}/run.time", "a") as f:
            f.write(f"{w} T0={t0} symbols={len(syms.split(','))} rc={rc} {(datetime.datetime.now() - t).total_seconds():.0f}s\n")
        if rc != 0:
            raise SystemExit(f"engine rc={rc} on {w}")


def read_trades(out):
    """{метка: [(дата входа, entry_ms абс., net, takes)]} — только сутки входа окна из WINDOWS."""
    res = {lab: [] for lab, _ in VARIANTS}
    for w, t0, lo, hi, _ in WINDOWS:
        d0, dlo, dhi = D.fromisoformat(t0), D.fromisoformat(lo), D.fromisoformat(hi)
        for lab, _ in VARIANTS:
            p = f"{out}/{w}/{lab}/short-trades.csv"
            if not os.path.exists(p):
                raise SystemExit(f"нет {p}")
            for r in csv.DictReader(open(p)):
                ems = int(r["entry_ms"])
                day = d0 + datetime.timedelta(days=ems // DAY_MS)
                if dlo <= day <= dhi:
                    res[lab].append((day, ems + int((d0 - D(1970, 1, 1)).total_seconds()) * 1000, float(r["net"]), int(r["takes"])))
    return res


def pertrade_sharpe(nets):
    n = len(nets)
    if n < 2:
        return None
    mu = sum(nets) / n
    sd = math.sqrt(sum((v - mu) ** 2 for v in nets) / (n - 1))
    return mu / sd if sd > 1e-12 else None


def gap_stats(s):
    """Зазоры между новыми максимумами накопленного суточного ряда (как `tk684_metrics.gap_longest`, начало — до суток 0): самый длинный, хвост, средний (с хвостом)."""
    c = pk = 0.0
    last, gaps = -1, []
    for i, x in enumerate(s):
        c += x
        if c > pk + M.EPS:
            gaps.append(i - last)
            last, pk = i, c
    tail = len(s) - 1 - last
    gaps.append(tail)
    return max(gaps), tail, sum(gaps) / len(gaps)


def trade_dd(trs):
    c = pk = dd = 0.0
    for _, _, net, _ in sorted(trs, key=lambda x: x[1]):
        c += net
        pk = max(pk, c)
        dd = max(dd, pk - c)
    return dd


def metrics(trs, d_lo, d_hi):
    nd = (d_hi - d_lo).days + 1
    days = [(t[0] - d_lo).days for t in trs]
    nets = [t[2] for t in trs]
    s = M.daily(days, nets, nd)
    gl, gt, gm = gap_stats(s)
    return {"n": len(trs), "sum": sum(nets), "sh_trade": pertrade_sharpe(nets), "sh_ann": M.sharpe(s), "dd": M.maxdd(s), "ddp": M.maxdd(s) / M.MARGIN * 100.0,
            "dd_trade": trade_dd(trs), "gap": gl, "gap_tail": gt, "gap_mean": gm, "wins": sum(1 for v in nets if v > 0), "nt": sum(1 for t in trs if t[3] >= 1)}


def period(m):
    return D(2026, m, 1), (DAYN if m == 9 else D(2026, m, calendar.monthrange(2026, m)[1]))


def f(x, p=2):
    return "—" if x is None else f"{x:.{p}f}"


def cmd_report(out, db=None):
    tr = read_trades(out)
    res = {}
    for lab, _ in VARIANTS:
        for m in MONTHS:
            lo, hi = period(m)
            res[(lab, m)] = metrics([t for t in tr[lab] if lo <= t[0] <= hi], lo, hi)
        res[(lab, 0)] = metrics(tr[lab], DAY0, DAYN)
    lines = []
    for lab, _ in VARIANTS:
        lines.append(f"\n### {lab}\n\n| период | N | Σ $ | Шарп по сделкам | Шарп годовой (сутки) | просадка $ | % маржи | просадка по сделкам $ | перехай, сут. | хвост | средний |\n|---|---|---|---|---|---|---|---|---|---|---|")
        for m in MONTHS + [0]:
            r = res[(lab, m)]
            nm = "весь набор" if m == 0 else MNAME[m - 1] + (" (1–24)" if m == 9 else "")
            lines.append(f"| {nm} | {r['n']} | {f(r['sum'])} | {f(r['sh_trade'], 3)} | {f(r['sh_ann'], 1)} | {f(r['dd'])} | {f(r['ddp'], 0)} | {f(r['dd_trade'])} | {r['gap']} | {r['gap_tail']} | {f(r['gap_mean'], 1)} |")
    b = res[("base", 0)]
    lines.append("\n### Правило вердикта PS-1098 (механически)\n")
    verdicts = {}
    for lab in ("r1", "r2"):
        r = res[(lab, 0)]
        pos = sum(1 for m in MONTHS if res[(lab, m)]["sum"] > 0)
        c1 = r["sum"] > 0 and r["sum"] > b["sum"]
        c2 = pos >= 6
        c3 = r["sh_trade"] is not None and b["sh_trade"] is not None and r["sh_trade"] >= b["sh_trade"]
        c4 = r["dd"] <= 2 * b["dd"] and r["dd"] <= 100.0
        verdicts[lab] = (c1, c2, c3, c4)
        lines.append(f"- {lab}: (1) Σ {f(r['sum'])} > 0 и > Σ Б {f(b['sum'])}: {'да' if c1 else 'НЕТ'}; (2) месяцев с Σ > 0: {pos} из 9 (≥ 6): {'да' if c2 else 'НЕТ'}; "
                     f"(3) Шарп {f(r['sh_trade'], 3)} ≥ Шарп Б {f(b['sh_trade'], 3)}: {'да' if c3 else 'НЕТ'}; (4) просадка {f(r['dd'])} $ ≤ 2 × {f(b['dd'])} = {f(2 * b['dd'])} и ≤ 100 $: {'да' if c4 else 'НЕТ'} "
                     f"→ **{'держится' if all(verdicts[lab]) else 'не держится'}**")
        # справка: условие (4) при просадке по порядку сделок
        c4t = r["dd_trade"] <= 2 * b["dd_trade"] and r["dd_trade"] <= 100.0
        lines.append(f"  - справка, (4) по порядку сделок: {f(r['dd_trade'])} $ против Б {f(b['dd_trade'])} $ → {'да' if c4t else 'НЕТ'}")
    text = "\n".join(lines)
    print(text)
    open(f"{out}/report.md", "w").write(text + "\n")
    json.dump({f"{k[0]}:{k[1]}": v for k, v in res.items()}, open(f"{out}/report.json", "w"), ensure_ascii=False, indent=1)
    json.dump({k: list(v) for k, v in verdicts.items()}, open(f"{out}/verdict.json", "w"))
    if db:
        con = sqlite3.connect(db)
        con.execute("drop table if exists tk793")
        con.execute("create table tk793(cand text, month int, n int, sum real, sh_trade real, sh_ann real, dd real, ddp real, dd_trade real, gap int, gap_tail int, gap_mean real, wins int, nt int)")
        for (lab, m), r in res.items():
            con.execute("insert into tk793 values(?,?,?,?,?,?,?,?,?,?,?,?,?,?)", (lab, m, r["n"], r["sum"], r["sh_trade"], r["sh_ann"], r["dd"], r["ddp"], r["dd_trade"], r["gap"], r["gap_tail"], r["gap_mean"], r["wins"], r["nt"]))
        con.commit()


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) in (3, 4) and a[0] == "run":
        cmd_run(a[1], a[2], a[3] if len(a) == 4 else None)
    elif len(a) in (2, 3) and a[0] == "report":
        cmd_report(a[1], a[2] if len(a) == 3 else None)
    else:
        print(__doc__)
        sys.exit(2)
