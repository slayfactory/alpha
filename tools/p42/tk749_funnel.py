#!/usr/bin/env python3
"""TK-749: воронка уровней (сетапов) и сделок «30 дней» — агрегатор прогонов `tk749_srv.sh`. Только srv; движок не запускает.

  python3 tk749_funnel.py summary <каталог прогона> <id> <от ISO> <до ISO> [keep]   # <каталог>/f749.json: сделки, счётчики движка, классификация сетапов (keep — и список сетапов)
  python3 tk749_funnel.py report <корень прогонов> <манифест> <выход funnel.json> <от> <до> # сводка для вкладки «Воронка» :8090 (data/funnel.json)

Единица счёта — сетап (уровень × монета × сторона, шорт) и сделка; кандидат-минуты и счётчики отказов движка сырыми не берутся (доп. критик, crit-loop.md §3).
Метка всех чисел — «найдено на этих данных»: набор «30 дней» 26.10–24.11 (окна wc + n1), выбора по P&L нет.
"""
from __future__ import annotations

import csv
import json
import os
import sys
from collections import Counter, defaultdict
from datetime import date

CID = 7450001
EPOCH0 = int(date(2026, 1, 1).toordinal())
WIN = {"wc": ("2026-10-03", "2026-11-13", "sel"), "n1": ("2026-11-14", "2026-11-24", "n1")}
GATES = ["natr", "vxhr", "t1h", "t24", "wait", "touch", "share", "close"]   # биты маски `funnel::G_*`
WHY = {1: "li", 2: "pierce", 3: "hclose", 4: "inner"}                      # `Level::why`
REJ = ["lvl_traded", "coin_busy", "coin_pause", "gpause", "cap_p"]        # причины отказа портфеля 0…4
LIFE = ["pp", "li", "pierce", "hclose", "inner", "none"]
STAGE_G = {1: "natr", 2: "vxhr", 3: "t1h", 4: "t24", 5: "wait", 6: "touch"}   # этап → правило, на котором лучшая минута не прошла


def day_of(iso):
    y, m, d = (int(x) for x in iso.split("-"))
    return date(y, m, d).toordinal() - EPOCH0


def ms_of_day(d):
    return (EPOCH0 + d - date(1970, 1, 1).toordinal()) * 86_400_000


def wdir(root, rid, w):
    return "%s/trades/%s-%s/%s" % (root, rid, WIN[w][2], w)


def read_csv(p):
    with open(p, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def read_trades(root, rid, w, lo_d, hi_d):
    t0 = int(json.load(open("%s/trades/%s-%s/t0.json" % (root, rid, WIN[w][2]), encoding="utf-8"))[w])
    out = []
    p = "%s/%d-trades.csv" % (wdir(root, rid, w), CID)
    if not os.path.exists(p):
        return out
    a, b = max(day_of(WIN[w][0]), lo_d), min(day_of(WIN[w][1]), hi_d)
    for r in read_csv(p):
        entry = int(r["entry_ms"]) + t0
        day = (entry - ms_of_day(0)) // 86_400_000
        if a <= day <= b:
            out.append(dict(win=w, sym=r["sym"], level=int(r["level"]), sig_min=int(r["sig_min"]), entry_min=int(r["entry_min"]), exit_min=int(r["exit_min"]), entry_ms=entry,
                            exit_ms=int(r["exit_ms"]) + t0, sig_ms=int(r["sig_ms"]) + t0, pnl=float(r["gross"]) - float(r["fees"]), kind=r["kind"]))
    return out


def masks_of(hexs):
    ws = [int(x, 16) for x in hexs.split(":")]
    v = sum(x << (64 * i) for i, x in enumerate(ws))
    return {m for m in range(256) if v >> m & 1}


def bits(m):
    return [GATES[b] for b in range(8) if m >> b & 1]


def classify(r, traded, sigs):
    """Один уровень периода → словарь исхода. `traded` — множество (монета, номер), `sigs` — события по (монета, номер): sig / rej0…4 / ent_<причина>."""
    seen, sh = masks_of(r["seen"]), masks_of(r["shadow_seen"])
    best, pp_min = int(r["best"]), int(r["pp_min"])
    key = (r["sym"], int(r["level"]))
    cand = 0 in seen
    ev = sigs.get(key, Counter())
    if cand:
        if key in traded:
            cat = "trade"
        else:
            ents = [k for k in ev if k.startswith("ent_")]
            rejs = [k for k in ev if k.startswith("rej")]
            cat = ents[0] if ents else rejs[0] if rejs else "sig" if ev.get("sig") else "nosig"
    elif best >= 1:
        if best <= 6:
            cat = "g_" + STAGE_G[best]
        else:     # этап 7: проторговка — доля и/или закрытие на уровне (на лучших минутах нет более ранних несданных правил)
            sub = [m for m in seen if m and not m & 0b00111111]
            cat = "g_share" if 0b01000000 in sub else "g_close" if 0b10000000 in sub else "g_sharec"
    else:
        cat = "l_pp" if pp_min >= 0 else "l_" + WHY.get(int(r["why"]), "none")
    # «первый» по времени: правила на первой минуте периода в зоне входа; уровень не дошёл до зоны — причина конца жизни
    zmin, zmask = int(r["zone_min"]), int(r["zone_mask"])
    if zmin >= 0:
        first = bits(zmask) or ["cand"]
    else:
        first = [cat[2:] if cat.startswith("l_") else "none"]
    # «единственный» убийца: правило, без которого одна минута сетапа проходит (остальные — сданы); для проколов — «тень»
    sole = []
    if not cand:
        sole += [GATES[b] for b in range(8) if (1 << b) in seen]
        if 0 in sh:
            sole.append("pp" if pp_min >= 0 else "forbid")
    fail_all = [GATES[b] for b in range(8) if seen and all(m >> b & 1 for m in seen)] if not cand else []
    return dict(win=r["_win"], sym=r["sym"], level=int(r["level"]), born=int(r["born"]), first=int(r["first"]), end=int(r["end"]), pp_min=pp_min, zone_min=zmin, price=int(r["price"]), best=best,
                cand=cand, cat=cat, first_killer=first, sole=sole, fail_all=fail_all, why=int(r["why"]))


def summary(root, rid, lo, hi, keep=False):
    lo_d, hi_d = day_of(lo), day_of(hi)
    trades, counts, periods, rows = [], Counter(), {}, []
    sigs = defaultdict(Counter)
    for w in WIN:
        trades += read_trades(root, rid, w, lo_d, hi_d)
        d = wdir(root, rid, w)
        p = "%s/%d-funnel.csv" % (d, CID)
        if not os.path.exists(p):
            continue
        t0 = int(json.load(open("%s/trades/%s-%s/t0.json" % (root, rid, WIN[w][2]), encoding="utf-8"))[w])
        for line in open(p, encoding="utf-8"):
            k, v = line.strip().split(",")
            if k.startswith("period_"):
                periods.setdefault(w, {})[k] = int(v)
            else:
                counts[k] += int(v)
        periods[w]["t0_ms"] = t0
        for r in read_csv("%s/%d-funnel-levels.csv" % (d, CID)):
            r["_win"] = w
            rows.append(r)
        for r in read_csv("%s/%d-funnel-sig.csv" % (d, CID)):
            k = (w, r["sym"], int(r["level"]))
            sigs[k][r["kind"] if r["kind"] == "sig" else "rej" + r["detail"] if r["kind"] == "rej" else "ent_" + r["detail"]] += 1
    traded = defaultdict(set)
    for t in trades:
        traded[t["win"]].add((t["sym"], t["level"]))
    sg = defaultdict(dict)
    for (w, sym, lv), v in sigs.items():
        sg[w][(sym, lv)] = v
    setups = [classify(r, traded[r["_win"]], sg[r["_win"]]) for r in rows]
    out = dict(id=rid, lo=lo, hi=hi, n=len(trades), sum=round(sum(t["pnl"] for t in trades), 6), counts=dict(counts), periods=periods, n_setups=len(setups),
               cats=dict(Counter(s["cat"] for s in setups)),
               first=dict(Counter(k for s in setups for k in s["first_killer"])), sole=dict(Counter(k for s in setups for k in s["sole"])),
               fail_all=dict(Counter(k for s in setups for k in s["fail_all"])),
               n_cand=sum(1 for s in setups if s["cand"]),
               tl=[[t["sym"], t["entry_ms"], round(t["pnl"], 6)] for t in trades])      # ключ сделки для сравнения прогонов — (монета, мс входа)
    # проверка: счётчики движка = классификация (число уровней, достигнувших этапов)
    out["check"] = dict(alive=(counts.get("alive", 0), len(setups)), zone=(counts.get("r_zone", 0), sum(1 for s in setups if s["best"] >= 1)),
                        cons=(counts.get("r_cons", 0), out["n_cand"]))
    if keep:
        out["trades"] = trades
        out["setups"] = setups
    os.makedirs(root + "/res", exist_ok=True)
    json.dump(out, open("%s/f749.json" % root, "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
    bad = {k: v for k, v in out["check"].items() if v[0] != v[1]}
    print("%s: сделок %d, Σ %.2f $; сетапов %d (до зоны дошли %d, кандидатов %d, торговались %d)%s" % (
        rid, out["n"], out["sum"], out["n_setups"], out["check"]["zone"][1], out["n_cand"], out["cats"].get("trade", 0), "" if not bad else "; РАСХОЖДЕНИЕ счётчиков: %s" % bad))
    return 0 if not bad else 5


# ключи «правило выкл.» (поверх варианта C) и подписи правил — ровно так, как записано в карточке TK-749
OFF = {"lz": "lz=0", "pp": "pp=0", "li": "li=0", "lm": "lm=0 li=0", "natr": "natr_min=0", "t1h": "t1h=0", "t24": "t24=0", "color": "color=0", "zone": "e=2"}
OFF_RU = {"lz": "закол (lz)", "pp": "минутный прокол (pp)", "li": "целостность сетапа (li)", "lm": "цена уровня без среднего (lm)", "natr": "фильтр монеты NATR (natr_min)",
          "t1h": "оборот за час (t1h)", "t24": "оборот за сутки (t24)", "color": "цвет часа (color)", "zone": "зона входа (e)"}


def load(root, ids):
    out = {}
    for i in ids:
        p = "%s/%s/f749.json" % (root, i)
        if os.path.exists(p):
            out[i] = json.load(open(p, encoding="utf-8"))
    return out


def manifest(p):
    rows = []
    for line in open(p, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line or line.startswith("#"):
            continue
        f = line.split("\t")
        rows.append((f[0], f[1], f[2] if len(f) > 2 else ""))
    return rows


def cut_counts(c):
    """Сетапов (уровней периода), не прошедших правило — по лучшей минуте (последовательно, в порядке проверок движка); формирование — события периода."""
    cats = c["cats"]
    return {"pp": cats.get("l_pp", 0), "li": cats.get("l_li", 0), "natr": cats.get("g_natr", 0), "t1h": cats.get("g_t1h", 0), "t24": cats.get("g_t24", 0),
            "zone": cats.get("l_none", 0), "lz": c["counts"].get("zakol", 0)}


def cmd_pairs(root, man, out_path):
    """Пары: четыре самых душащих правила по числу срезанных сетапов в варианте C (не по P&L) — все 6 пар «оба выкл.» в манифест."""
    c = load(root, ["L7"])["L7"]
    cuts = cut_counts(c)
    top = [k for k, _ in sorted(cuts.items(), key=lambda x: (-x[1], x[0]))[:4]]
    ckeys = next(k for i, _, k in manifest(man) if i == "L7")
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write("# TK-749: пары из четырёх самых душащих правил варианта C (по числу срезанных сетапов): %s\n" % ", ".join("%s %d" % (k, cuts[k]) for k in top))
        for i in range(4):
            for j in range(i + 1, 4):
                f.write("pair-%s-%s\t0\t%s %s %s\n" % (top[i], top[j], ckeys, OFF[top[i]], OFF[top[j]]))
    print("топ-4:", ", ".join("%s %d" % (k, cuts[k]) for k in top))
    return 0


def main(argv):
    if argv[0] == "summary":
        return summary(argv[1], argv[2], argv[3], argv[4], len(argv) > 5 and argv[5] == "keep")
    if argv[0] == "pairs":
        return cmd_pairs(argv[1], argv[2], argv[3])
    raise SystemExit("команда: summary | pairs | report")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
