#!/usr/bin/env python3
"""TK-754: результат «пересчитать движком» — сделки штатного портфеля на «30 днях» и причина отказа по каждому сетапу, у которого был сигнал, но сделки нет.

  python3 tk754_recalc_res.py <каталог прогона> <id> <первые сутки ISO> <последние сутки ISO> <ключи> <md5 движка>   →  <каталог>/result.json

Формат: {n, sum, keys, md5, trades: [{w, sym, level, entry_ms, net}], reasons: {"<w>|<монета>|<уровень>": «причина»}}; w — 0 wc, 1 n1 (как `S.w` в universe.json).
Σ — по колонке `net` движка (после комиссий и финансирования), как у гейта 2.4.
"""
from __future__ import annotations

import csv
import json
import os
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk749_funnel as F  # noqa: E402

REJ_RU = ["уровень уже торговался", "монета занята", "пауза монеты", "общая пауза", "потолок числа позиций"]
ENT_RU = {"beyond": "вход отвергнут: цена за уровнем", "stale": "вход отвергнут: сигнал устарел", "unfilled": "вход отвергнут: заявка не исполнена", "touched": "вход отвергнут: уровень уже достигнут",
          "notick": "вход отвергнут: нет ленты", "noroom": "вход отвергнут: нет места"}


def main(root, rid, lo, hi, keys, md5):
    lo_d, hi_d = F.day_of(lo), F.day_of(hi)
    trades, reasons = [], {}
    for wi, w in enumerate(("wc", "n1")):
        t0 = int(json.load(open("%s/trades/%s-%s/t0.json" % (root, rid, F.WIN[w][2]), encoding="utf-8"))[w])
        p = "%s/%d-trades.csv" % (F.wdir(root, rid, w), F.CID)
        a, b = max(F.day_of(F.WIN[w][0]), lo_d), min(F.day_of(F.WIN[w][1]), hi_d)
        traded = set()
        for r in F.read_csv(p):
            entry = int(r["entry_ms"]) + t0
            day = (entry - F.ms_of_day(0)) // 86_400_000
            if a <= day <= b:
                trades.append(dict(w=wi, sym=r["sym"], level=int(r["level"]), entry_ms=entry, net=round(float(r["net"]), 6)))
                traded.add((r["sym"], int(r["level"])))
        sig = defaultdict(Counter)
        ps = "%s/%d-funnel-sig.csv" % (F.wdir(root, rid, w), F.CID)
        if os.path.exists(ps):
            for r in F.read_csv(ps):
                k = r["kind"]
                sig[(r["sym"], int(r["level"]))][("rej" + r["detail"]) if k == "rej" else ("ent_" + r["detail"]) if k != "sig" else "sig"] += 1
        for (sym, lv), ev in sig.items():
            if (sym, lv) in traded:
                continue
            rj = [k for k in ev if k.startswith("rej")]
            en = [k for k in ev if k.startswith("ent_")]
            txt = REJ_RU[int(rj[0][3:])] if rj and rj[0][3:].isdigit() and int(rj[0][3:]) < len(REJ_RU) else ENT_RU.get(en[0][4:], "вход отвергнут: " + en[0][4:]) if en else None
            if txt:
                reasons["%d|%s|%d" % (wi, sym, lv)] = txt
    trades.sort(key=lambda t: t["entry_ms"])
    out = dict(n=len(trades), sum=round(sum(t["net"] for t in trades), 4), keys=keys, md5=md5, trades=trades, reasons=reasons)
    json.dump(out, open(root + "/result.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    print("сделок %d, Σ %.2f $, причин %d" % (out["n"], out["sum"], len(reasons)))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
