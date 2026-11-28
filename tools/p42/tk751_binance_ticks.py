#!/usr/bin/env python3
"""TK-751: шаг цены Binance USD-M по монетам и его смены → `tick-sizes.csv` для движка пробоев (ключ `bt=1`; площадка П-42 — Binance USD-M, слово владельца 29.11).

    /data/tk592/venv/bin/python tk751_binance_ticks.py <выход.csv> <метка=каталог_окна:T0> [<метка=каталог_окна:T0> …] [--info <exchangeInfo.json>]

Шаг сейчас — `PRICE_FILTER.tickSize` из `GET https://fapi.binance.com/fapi/v1/exchangeInfo` (без ключей; `--info` — готовый файл). Истории шагов у Binance нет, смену ищем в данных: цены минуток
(`<каталог_окна>/cache/<МОНЕТА>.b42`, сетка от `T0` окна) лежат на сетке шага того времени, поэтому НОД цен суток кратен шагу суток.
  • суточный НОД `g(d)` — по o, h, l, c минут суток с данными (сутки с одной ценой — без данных: НОД замершей цены — сама цена; монеты только с такими сутками — как без окон, строка `(0, B)`); шаг суток делит `g(d)`, поэтому `g % x ≠ 0` доказывает: в те сутки шаг не кратен `x` (мельче `x`);
  • вперёд, «грубый → мелкий»: НОД `P` текущего отрезка; первые сутки `d`, где `g(d) % P ≠ 0`, — смена на мельчий шаг с суток `d`, до `d` — грубый `P`. Подтверждена, только если в отрезке до `d`
    не меньше `MIN_RUN` = 7 суток с данными (на редких ценах суточный НОД бывает грубее шага — решение, не измерение), иначе `P := НОД(P, g(d))`, отрезок продолжается;
  • хвост против шага биржи сейчас `B` (последний отрезок, НОД `P`): `P = B` — ничего; данные мельче `B` или несоизмеримы с ним — последние сутки `L` с `g % B ≠ 0`, `B` с суток `L + 1`; подтверждено,
    если после `L` не меньше `MIN_RUN` суток с данными, иначе шаг `A` = НОД суток отрезка ≤ `L` держится до конца данных (шаг биржи сейчас `B`, на данных он ещё `A` — будущий шаг к прошлому не применяется);
    `P` кратно `B` и грубее (ни в одних сутках мельчей сетки нет) — смену датировать нечем, шаг `P` на отрезке (как у движка без `bt`), пометка в сводке;
  • граница смены — сутки (00:00 UTC), не минута.
Окна объединяются по календарным суткам (НОД двух окон на общих сутках). Формат: `symbol,from_ms,tick_e8` (шаг ×1e8 целым), `from_ms` — мс UTC, первая строка монеты — 0."""
import csv
import datetime
import glob
import json
import math
import os
import sys
import urllib.request
from decimal import Decimal

import numpy as np

DAY_MIN = 1440
MIN_RUN = 7                                      # суток с данными после последнего «мелкого» дня, чтобы считать смену шага подтверждённой (решение, не измерение)


def exchange_ticks(info):
    if info:
        d = json.load(open(info, encoding="utf-8"))
    else:
        d = json.load(urllib.request.urlopen(urllib.request.Request("https://fapi.binance.com/fapi/v1/exchangeInfo", headers={"User-Agent": "tk751"}), timeout=60))
    out = {}
    for s in d["symbols"]:
        for f in s["filters"]:
            if f["filterType"] == "PRICE_FILTER":
                out[s["symbol"]] = int(Decimal(f["tickSize"]) * 10**8)
    return out


def daily_gcd(path):
    """НОД цен o, h, l, c по суткам (0 — нет данных или цена суток не менялась: у замершей цены НОД — сама цена, сетки шага в ней нет)."""
    b = open(path, "rb").read()
    n = int.from_bytes(b[4:8], "little")
    cols = [np.frombuffer(b, dtype="<i8", count=n, offset=8 + i * n * 8) for i in range(4)]
    out = []
    for d in range(n // DAY_MIN):
        sl = slice(d * DAY_MIN, (d + 1) * DAY_MIN)
        m = cols[0][sl] != 0
        if not m.any():
            out.append(0)
            continue
        v = np.concatenate([c[sl][m] for c in cols])
        v = v[v > 0]
        out.append(int(np.gcd.reduce(v)) if v.size and v.min() != v.max() else 0)
    return out


def ms_of(d):
    return int(datetime.datetime(d.year, d.month, d.day, tzinfo=datetime.timezone.utc).timestamp() * 1000)


def step_table(days, B):
    """days — {сутки (date): НОД цен суток}, B — шаг биржи сейчас → ([(первые сутки отрезка, шаг)], пометка или None); первый отрезок — с начала данных."""
    ks = sorted(days)
    g = [days[k] for k in ks]
    segs = []                                        # [первые сутки, индекс первых суток данных, шаг P]
    i0, P = 0, g[0]
    start = ks[0]
    for i in range(1, len(ks)):
        if g[i] % P == 0:
            continue
        if i - i0 >= MIN_RUN:                        # до суток i ≥ 7 суток с данными на шаге P: смена на мельчий шаг подтверждена, граница — сами сутки i
            segs.append((start, i0, i, P))
            start, i0, P = ks[i], i, g[i]
        else:
            P = math.gcd(P, g[i])
    segs.append((start, i0, len(ks), P))
    why = None
    start, i0, i1, P = segs[-1]
    if P != B:
        if P % B == 0:                               # данные грубее шага биржи, мельчей сетки нет — смену датировать нечем
            why = f"сетка данных {P} грубее шага биржи, смену по данным датировать нечем; шаг {P} на отрезке"
        else:
            L = max(i for i in range(i0, i1) if g[i] % B)
            A = 0
            for i in range(i0, L + 1):
                A = math.gcd(A, g[i])
            after = i1 - 1 - L
            if after >= MIN_RUN:                     # граница — сутки после последних «мелких»
                segs[-1] = (start, i0, L + 1, A)
                segs.append((ks[L] + datetime.timedelta(days=1), L + 1, i1, B))
            else:
                segs[-1] = (start, i0, i1, A)
                why = f"мельчая сетка {A} видна по {ks[L]}, после неё суток с данными {after} < {MIN_RUN}: смена не подтверждена"
    return [(x[0], x[3]) for x in segs], why


def main():
    args = [a for a in sys.argv[1:]]
    info = None
    if "--info" in args:
        i = args.index("--info")
        info = args[i + 1]
        del args[i:i + 2]
    out, wins = args[0], args[1:]
    bn = exchange_ticks(info)
    per = {}                                         # монета → {сутки (date): НОД}
    for w in wins:
        label, rest = w.split("=", 1)
        root, t0 = rest.rsplit(":", 1)
        t0 = datetime.date.fromisoformat(t0)
        for p in sorted(glob.glob(os.path.join(root, "cache", "*.b42"))):
            sym = os.path.basename(p)[:-4]
            days = per.setdefault(sym, {})
            for d, g in enumerate(daily_gcd(p)):
                if g:
                    k = t0 + datetime.timedelta(days=d)
                    days[k] = math.gcd(days[k], g) if k in days else g
    rows, notes = [], []
    for sym in sorted(bn):
        B = bn[sym]
        days = per.get(sym)
        if not days:
            rows.append((sym, 0, B))
            continue
        segs, why = step_table(days, B)
        for i, (d0, step) in enumerate(segs):
            rows.append((sym, 0 if i == 0 else ms_of(d0), step))
        if why or [x[1] for x in segs] != [B]:
            notes.append(f"{sym}: биржа сейчас {B}; " + ", ".join(f"{step}" + (f" с {d0}" if i else "") for i, (d0, step) in enumerate(segs)) + (f" ({why})" if why else ""))
    with open(out, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(["symbol", "from_ms", "tick_e8"])
        w.writerows(rows)
    print(f"монет биржи {len(bn)}, с данными окон {sum(1 for s in per if s in bn)}, строк {len(rows)}; монет с таблицей не из одной строки шага биржи {len(notes)}")
    print("\n".join(notes))


if __name__ == "__main__":
    main()
