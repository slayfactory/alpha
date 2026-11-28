#!/usr/bin/env python3
"""TK-747 (К3, критик цикла Д5): шаг цены (тик) движка по монетам сделок и уровней прогона `review_loop.sh`, доля уровней с допуском прокола 0, сверка с Bybit instruments-info (только отчёт).

    python3 tk747_tick_report.py <каталог прогона /data/p42-review/<метка>> [--no-net]

Читает `<каталог>/trades/**/*-setup.csv` (строки `tick` — только у сделок прогона с `lm ≠ 0`; строки `level` / `other` — цены уровней), считает:
  • тик монеты — `tick_e8` из строк `tick` (НОД цен минуток, ×1e8) и сколько сделок / уровней у монеты;
  • допуск прокола уровня `tol = тик` при `тик ≤ 0,05 %` цены уровня, иначе 0 (`levels::pierce_tol`) — доля уровней (торгуемых и прочих живых на сигнале) с `tol = 0`;
  • сверка с Bybit `tickSize` (категория linear): равен / кратен (движок видит НОД цен минуток — он может быть кратен настоящему шагу) / расходится / нет на бирже.
Печатает отчёт и пишет его в `<каталог>/tick-report.txt`. Ничего не меняет в прогоне."""
import csv
import glob
import json
import os
import sys
import urllib.request
from collections import defaultdict
from decimal import Decimal

PP_TOL_MAX_PM = 50          # допуск прокола: 0,05 % цены в тысячных процента (levels::PP_TOL_MAX_PM)


def tol_e8(tick, px):
    """levels::pierce_tol: шаг цены, если он ≤ 0,05 % цены, иначе 0 (шаг неизвестен — 0)."""
    return tick if tick > 0 and tick * 100_000 <= PP_TOL_MAX_PM * abs(px) else 0


def read_setup(run):
    ticks, levels, trades = {}, {}, set()
    for fn in sorted(glob.glob(os.path.join(run, "trades", "**", "*setup.csv"), recursive=True)):
        for r in csv.DictReader(open(fn, encoding="utf-8")):
            sym, role = r["sym"], r["role"]
            key = (fn, sym, r["level"])
            if role == "tick":
                kv = dict(x.split("=", 1) for x in r["reason"].split(";") if "=" in x)
                ticks[sym] = int(kv["tick_e8"])
                trades.add((fn, sym, r["level"], r["sig_ms"]))
            elif role == "level":
                levels[key] = (sym, int(r["px_e8"]), "traded")
            elif role == "other":
                lv = dict(x.split("=", 1) for x in r["reason"].split(";") if "=" in x).get("level", "")
                levels.setdefault((fn, sym, lv), (sym, int(r["px_e8"]), "other"))
    return ticks, levels, trades


def bybit_ticks():
    out, cur = {}, ""
    while True:
        url = "https://api.bybit.com/v5/market/instruments-info?category=linear&limit=1000" + (f"&cursor={cur}" if cur else "")
        d = json.load(urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "tk747-tick-report"}), timeout=30))
        if d.get("retCode") != 0:
            raise RuntimeError(d.get("retMsg"))
        for it in d["result"]["list"]:
            out[it["symbol"]] = int(Decimal(it["priceFilter"]["tickSize"]) * 10**8)
        cur = d["result"].get("nextPageCursor") or ""
        if not cur:
            return out


def main():
    run = sys.argv[1]
    ticks, levels, trades = read_setup(run)
    by = defaultdict(lambda: dict(n_tr=0, n_lv=0, n_tol0=0, pxs=[]))
    for _, sym, _, _ in trades:
        by[sym]["n_tr"] += 1
    for sym, px, _kind in levels.values():
        t = ticks.get(sym, 0)
        c = by[sym]
        c["n_lv"] += 1
        c["pxs"].append(px)
        c["n_tol0"] += tol_e8(t, px) == 0
    try:
        bb = {} if "--no-net" in sys.argv else bybit_ticks()
    except Exception as e:                                   # сеть не обязательна: отчёт без сверки
        bb, err = {}, str(e)
        print("Bybit instruments-info недоступен:", err)
    lines = ["монета · сделок · уровней · уровней с tol = 0 · тик движка e8 · тик % цены · Bybit tickSize e8 · сверка"]
    nlv = sum(c["n_lv"] for c in by.values())
    n0 = sum(c["n_tol0"] for c in by.values())
    cmp_n = defaultdict(int)
    for sym in sorted(by):
        c, t = by[sym], ticks.get(sym, 0)
        med = sorted(c["pxs"])[len(c["pxs"]) // 2] if c["pxs"] else 0
        pct = f"{t * 100 / med:.5f}" if med else "-"
        b = bb.get(sym)
        if not bb:
            cmp = "не сверялось"
        elif b is None:
            cmp = "нет на Bybit (linear)"
        elif t == b:
            cmp = "равен"
        elif t and t % b == 0:
            cmp = f"кратен ×{t // b}"
        else:
            cmp = "расходится"
        cmp_n[cmp.split(" ×")[0]] += 1
        lines.append(f"{sym} · {c['n_tr']} · {c['n_lv']} · {c['n_tol0']} · {t} · {pct} · {b if b is not None else '-'} · {cmp}")
    head = [f"прогон {run}: монет {len(by)}, сделок {len(trades)}, уровней {nlv}, с tol = 0: {n0} ({n0 * 100 / nlv:.1f} %)" if nlv else f"прогон {run}: уровней нет",
            "сверка тика с Bybit: " + ", ".join(f"{k} {v}" for k, v in sorted(cmp_n.items()))]
    text = "\n".join(head + lines) + "\n"
    open(os.path.join(run, "tick-report.txt"), "w", encoding="utf-8").write(text)
    print("\n".join(head))
    print("\n".join(lines[:40]))


if __name__ == "__main__":
    main()
