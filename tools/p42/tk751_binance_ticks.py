#!/usr/bin/env python3
"""TK-751: шаг цены Binance USD-M по монетам и его смены → `tick-sizes.csv` для движка пробоев (ключ `bt=1`; площадка П-42 — Binance USD-M, слово владельца 29.11).

    /data/tk592/venv/bin/python tk751_binance_ticks.py <выход.csv> <метка=каталог_окна:T0> [<метка=каталог_окна:T0> …] [--info <exchangeInfo.json>]

Шаг сейчас — `PRICE_FILTER.tickSize` из `GET https://fapi.binance.com/fapi/v1/exchangeInfo` (без ключей; `--info` — готовый файл). Истории шагов у Binance нет, смену ищем в данных: цены минуток
(`<каталог_окна>/cache/<МОНЕТА>.b42`, сетка от `T0` окна) лежат на сетке шага того времени, поэтому НОД цен суток кратен шагу суток.
  • суточный НОД `g(d)` — по o, h, l, c минут суток с данными; НОД всех суток `G` — шаг движка без `bt` (`Sym::tick`);
  • `G = B` (текущий шаг биржи) — одна строка `(0, B)`;
  • `G` мельче `B` (`B % G = 0`): день с `g % B ≠ 0` доказывает мельчий шаг в тот день; последний такой день `L` — шаг `A` = НОД суток ≤ `L` до `L` включительно, шаг `B` — с суток `L + 1`
    (день смены неизвестен точнее «после `L`»: `B` включается с первых суток, где мелкая сетка больше не видна — граница по суткам, не по минуте). Смена подтверждена, только если после `L` есть
    не меньше `MIN_RUN` = 7 суток с данными (на редких ценах суточный НОД бывает грубее шага — решение, не измерение); иначе (или `L` — последние сутки данных) одна строка `(0, A)`:
    шаг биржи сейчас `B`, но на данных он ещё `A` — будущий шаг к прошлому не применяется;
  • `G` грубее `B` или несоизмерим — строка `(0, B)` и пометка в сводке.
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
    """НОД цен o, h, l, c по суткам (0 — нет данных)."""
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
        out.append(int(np.gcd.reduce(v)) if v.size else 0)
    return out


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
        ks = sorted(days)
        G = 0
        for k in ks:
            G = math.gcd(G, days[k])
        if G == B:
            rows.append((sym, 0, B))
        elif G < B and B % G == 0:
            fine = [k for k in ks if days[k] % B]
            last = max(fine)
            A = 0
            for k in ks:
                if k <= last:
                    A = math.gcd(A, days[k])
            after = sum(1 for k in ks if k > last)
            if after < MIN_RUN:
                rows.append((sym, 0, A))
                notes.append(f"{sym}: биржа сейчас {B}, мельчая сетка {A} видна по {last}, после неё суток с данными {after} < {MIN_RUN}: смена не подтверждена, шаг {A} на всём окне")
            else:
                ch = last + datetime.timedelta(days=1)
                ms = int(datetime.datetime(ch.year, ch.month, ch.day, tzinfo=datetime.timezone.utc).timestamp() * 1000)
                rows.extend([(sym, 0, A), (sym, ms, B)])
                notes.append(f"{sym}: шаг {A} до {last} включительно, {B} с {ch} (мельчая сетка видна по {last}; границу уточнить по сутками нельзя; последние сутки данных {ks[-1]})")
        else:
            rows.append((sym, 0, B))
            notes.append(f"{sym}: НОД данных {G} против шага биржи {B} — {'грубее' if G > B and G % B == 0 else 'несоизмеримо'}; взят шаг биржи")
    with open(out, "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(["symbol", "from_ms", "tick_e8"])
        w.writerows(rows)
    print(f"монет биржи {len(bn)}, с данными окон {sum(1 for s in per if s in bn)}, строк {len(rows)}; расхождений с НОД движка {len(notes)}")
    print("\n".join(notes))


if __name__ == "__main__":
    main()
