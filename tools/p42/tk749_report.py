#!/usr/bin/env python3
"""TK-749 v2: данные вкладки «Воронка» (:8090) — `funnel.json`, `funnel-setups.json` и минутки каждого сетапа `funnel/<№>.json`. Только srv; движок не запускает.

  python3 tk749_report.py <корень прогонов> <манифест> <выходной каталог> [<каталог с res/trades.json опубликованного набора «30 дней»>]

База — `v-base` (v1-own, TK-747). Одна причина на сетап: минута среза — первая минута периода в зоне входа (`tk749_funnel.classify`), сумма причин = число сетапов.
Метка всех чисел — «найдено на этих данных» (набор «30 дней» 26.10–24.11, окна wc + n1); выбора по P&L нет.
"""
from __future__ import annotations

import json
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk749_funnel as F  # noqa: E402

FILTERS = ["natr", "vxhr", "t1h", "t24", "wait", "touch", "share", "close"]   # биты маски правил минуты среза
BASE = "v-base"
PRE_MIN, POST_MIN = 720, 720                                                 # минутки сетапа: ±12 ч от минуты среза (1 мин; «шире» собирается на странице)

# правила «снять / добавить» (id прогона → вид, название по-русски, подсказка); названия без ключей движка
OFFS = [
    ("lz", "off", "Закол пивотов не отменяет сетап", "Закол: если новый пивот ушёл за прежний дальше допуска, пара пивотов отменялась. Здесь отмена снята — такие пары остаются сетапом."),
    ("pp", "off", "Минутный прокол не убивает уровень", "Минутный прокол: любая минута с high выше цены уровня больше чем на шаг цены (до 0,05 % цены) убивает сетап. Здесь убийцы нет; часовой прокол основного пивота остаётся."),
    ("li", "off", "Старение сетапа по-старому", "Прежнее старение: пивот стареет на l суток от своего бара, а не от подтверждения последнего присоединившегося пивота."),
    ("lm", "off", "Цена уровня — среднее пивотов", "Прежняя цена уровня: среднее членов, а не ближний непроколотый пивот; другой набор сетапов (старение «li» и каскад «lr» выключены вместе)."),
    ("lr", "off", "Без каскада после прокола основного", "Каскад: при проколе основного пивота непроколотые и не вышедшие члены возвращаются в свободные и могут собрать новый уровень. Здесь не возвращаются."),
    ("natr", "off", "Без фильтра монеты по NATR", "Фильтр монеты: NATR (средний размах минутной свечи за 30 минут, % цены) на минуте сигнала ниже порога — монета отсекается. Здесь порога нет."),
    ("t1h", "off", "Без порога оборота за час", "Оборот монеты за последний час ниже порога — монета отсекается. Здесь порога нет."),
    ("t24", "off", "Без порога оборота за сутки", "Оборот монеты за последние сутки ниже порога — монета отсекается. Здесь порога нет."),
    ("color", "off", "Без условия «тик выше открытия минуты»", "Сигнал по ленте: цена тика должна быть выше цены открытия минуты (в сторону уровня). Здесь условия нет."),
    ("zone", "off", "Зона входа шире — до 2 % от уровня", "Зона входа не снята, а расширена: цена, подошедшая к уровню ближе 2 %, считается «в зоне»."),
    ("wait", "off", "Ожидание после постановки — 1 минута вместо 30", "После постановки уровня (подтверждения последнего присоединившегося пивота) сетап ждёт 30 минут. Здесь — одну."),
    ("touch", "add", "Добавить: цена касалась уровня за последние 30 мин", "Касание: после постановки была минута с high не ниже цены уровня за вычетом шага цены, в последних 30 минутах."),
    ("share", "add", "Добавить: у уровня проторговалось не меньше 25 % минут за 30 мин", "Проторговка: не меньше 25 % закрытий последних 30 минут строго под уровнем и не дальше 1 % от него."),
    ("close", "add", "Добавить: за 30 мин нет закрытий на уровне или за ним", "Ни одного закрытия минуты на уровне или за ним в последних 30 минутах."),
]


def fmt_pct(x, d=2):
    return ("%." + str(d) + "f") % x


def ru_money(x):
    return "{:,.0f}".format(x).replace(",", " ")


def rule_defs(thr, keys):
    """Правила левого списка: (ключ, группа, название, подсказка, активно ли в базе)."""
    natr = thr.get("natr", 0) / 1e6
    t1h = thr.get("t1h", 0) / 1e5
    t24 = thr.get("t24", 0) / 1e5
    wait, fk, share, fb = thr.get("wait", 0), thr.get("fk", 0), thr.get("share", 0), thr.get("fb_pm", 0) / 1000
    return [
        ("natr", "f", "NATR монеты ниже %s %%" % fmt_pct(natr), "NATR — средний размах минутной свечи за последние 30 минут, % цены (по закрытой минуте перед срезом). Ниже порога монета слишком «тихая» — сетап не берётся.", natr > 0),
        ("vxhr", "f", "Потолок волатильности или окно часа", "Правило не задано в этой базе.", False),
        ("t1h", "f", "Оборот за час меньше %s $" % ru_money(t1h), "Оборот монеты за последний час на минуте среза меньше порога.", t1h > 0),
        ("t24", "f", "Оборот за сутки меньше %s $" % ru_money(t24) if t24 else "Оборот за сутки (порога нет)", "Оборот монеты за последние сутки на минуте среза меньше порога.", t24 > 0),
        ("wait", "f", "С постановки уровня прошло меньше %d мин" % wait, "Постановка — подтверждение последнего присоединившегося пивота; до конца ожидания сетап не торгуется.", wait > 0),
        ("touch", "f", "Цена не касалась уровня за последние %d мин" % fk, "Касание — минута с high не ниже цены уровня за вычетом шага цены, после постановки уровня. В этой базе правило не включено.", "ft=0" not in keys.split()),
        ("share", "f", "У уровня проторговалось меньше %d %% минут за %d мин (допуск %s %% цены)" % (share, fk, fmt_pct(fb, 1)) if share else "Проторговка у уровня (доля минут не задана)", "Доля закрытий окна строго под уровнем и не дальше допуска от него. В этой базе правило не включено.", share > 0),
        ("close", "f", "Закрытие на уровне или за ним в окне проторговки", "Хотя бы одно закрытие минуты на уровне или за ним в окне проторговки. В этой базе правило не включено.", "fc=0" not in keys.split()),
        ("d_pp", "d", "Убит минутным проколом, когда цена уже была в зоне входа", "Уровень убит проколом в зоне; на минутах после убийства все фильтры были бы сданы. Причиной считается убийство, а не фильтр.", True),
        ("d_forbid", "d", "Убит запретом уровня в зоне входа", "То же для запретов уровня (ложный пробой, закрытие за уровнем).", False),
        ("l_pp", "d", "Убит минутным проколом до подхода к зоне", "Прокол случился раньше, чем цена вошла в зону входа.", True),
        ("l_li", "d", "Уровень состарился или пивотов меньше нужного", "Конец жизни по возрасту пивотов или по числу членов (меньше n).", True),
        ("l_pierce", "d", "Часовой прокол основного пивота", "Основной пивот проколот часовой свечой — сетап отменён.", True),
        ("l_hclose", "d", "Закрытие часа за уровнем", "Закрытие часовой свечи за основным пивотом — сетап отменён.", True),
        ("l_inner", "d", "Внутренний пивот вышел за уровень", "Внутренний пивот каскада вышел — версия цены сменилась или сетап закончился.", True),
        ("l_none", "d", "Цена не подошла к зоне входа до конца периода", "Уровень жил, но цена в зону входа не входила.", True),
    ]


OUT = [
    ("trade", "Сделка"),
    ("nosig", "Кандидат есть, сигнала по ленте не было"),
    ("sig", "Сигнал по ленте, портфель не решил"),
    ("rej0", "Отказ портфеля: уровень уже торговался"),
    ("rej1", "Отказ портфеля: монета занята"),
    ("rej2", "Отказ портфеля: пауза монеты"),
    ("rej3", "Отказ портфеля: общая пауза"),
    ("rej4", "Отказ портфеля: потолок числа позиций"),
    ("ent_beyond", "Отказ входа: цена за уровнем"),
    ("ent_stale", "Отказ входа: сигнал устарел"),
    ("ent_unfilled", "Отказ входа: заявка не исполнена"),
    ("ent_touched", "Отказ входа: уровень уже достигнут"),
    ("ent_notick", "Отказ входа: нет ленты"),
    ("ent_noroom", "Отказ входа: нет места"),
]


def pack_bars(b, m0, m1):
    """Минутки [m0, m1] → целые столбцы (как `tk741_pagedata.pack_bars`: открытие к закрытию прошлой минуты, максимум / минимум к телу, оборот в центах, `g` — минуты без сделок)."""
    import numpy as np
    sl = slice(m0, m1 + 1)
    pres = b[6][sl].astype(bool)
    o, h, l, c = (np.where(pres, b[k][sl], 0).astype(np.int64) for k in range(4))
    qv = np.where(pres, b[4][sl], 0).astype(np.int64)
    vals = np.concatenate([o[pres], h[pres], l[pres], c[pres]])
    tick = max(int(np.gcd.reduce(vals)) if len(vals) else 1, 1)
    o, h, l, c = o // tick, h // tick, l // tick, c // tick
    prev = np.empty_like(c)
    cc = np.where(pres, c, 0)
    idx = np.where(pres, np.arange(len(c)), 0)
    np.maximum.accumulate(idx, out=idx)
    ff = np.where(np.cumsum(pres) > 0, cc[idx], 0)
    prev[0], prev[1:] = 0, ff[:-1]
    do, dh = np.where(pres, o - prev, 0), np.where(pres, h - np.maximum(o, c), 0)
    dl, dc = np.where(pres, np.minimum(o, c) - l, 0), np.where(pres, c - o, 0)
    q = np.where(pres, np.rint(qv / 1e6), 0).astype(np.int64)
    assert (dh >= 0).all() and (dl >= 0).all(), "минутка с max/min внутри тела"
    return dict(v=1, n=int(len(c)), tick=tick, o=do.tolist(), h=dh.tolist(), l=dl.tolist(), c=dc.tolist(), q=q.tolist(), g=np.nonzero(~pres)[0].tolist())


def level_price(segs, minute):
    """Цена версии уровня (реальная, ×1) на минуте."""
    p = segs[0][1]
    for m, x in segs:
        if m <= minute:
            p = x
        else:
            break
    return abs(p) / 1e8


def main(root, man, datadir, pubdir=None):
    manifest = F.manifest(man)
    ids = [i for i, _, _ in manifest]
    runs = F.load(root, ids)
    if BASE not in runs:
        raise SystemExit("нет прогона " + BASE)
    c = runs[BASE]
    thr = c["thr"]
    pub = {}
    if pubdir and os.path.exists(pubdir + "/res/trades.json"):
        pub = {(x["sym"], x["entry_ms"]): x["i"] for x in json.load(open(pubdir + "/res/trades.json", encoding="utf-8"))}
    t0 = {w: v["t0_ms"] for w, v in c["periods"].items()}
    plo = {w: v["period_lo_min"] for w, v in c["periods"].items()}
    trades_by_key = {(t["win"], t["sym"], t["level"]): t for t in c["trades"]}
    ss = sorted(c["setups"], key=lambda s: (t0[s["win"]] + (s["zone_min"] if s["zone_min"] >= 0 else s["pp_min"] if s["pp_min"] >= 0 else s["end"] if s["end"] >= 0 else s["first"]) * 60000, s["sym"], s["level"]))
    rows, cnt = [], {}
    for i, s in enumerate(ss):
        w = s["win"]
        anchor = s["zone_min"] if s["zone_min"] >= 0 else s["pp_min"] if s["pp_min"] >= 0 else s["end"] if s["end"] >= 0 else s["first"]
        ms = lambda m: None if m is None or m < 0 else t0[w] + m * 60000      # noqa: E731
        r = dict(i=i, s=s["sym"], w=0 if w == "wc" else 1, a=anchor, t=ms(anchor), p=round(level_price(s["segs"], anchor), 10), c=s["cat"], m=s["mask"], v=s["vals"],
                 b=ms(s["born"]), z=ms(s["zone_min"]), k=ms(s["pp_min"]), e=ms(s["end"]), y=s["why"], lv=s["level"], pre=1 if s["born"] < plo[w] else 0)
        tr = trades_by_key.get((w, s["sym"], s["level"]))
        if tr:
            r["tr"] = dict(entry=tr["entry_ms"], exit=tr["exit_ms"], pnl=round(tr["pnl"], 4), kind=tr["kind"], i=pub.get((tr["sym"], tr["entry_ms"])))
        rows.append(r)
        cnt[s["cat"]] = cnt.get(s["cat"], 0) + 1
    n = len(rows)
    # итог: сумма причин = число сетапов
    cand_cats = {k for k, _ in OUT}
    parts = dict(only=sum(v for k, v in cnt.items() if k.startswith("s_")), multi=cnt.get("multi", 0), dead_zone=sum(v for k, v in cnt.items() if k.startswith("d_")),
                 dead_before=sum(v for k, v in cnt.items() if k.startswith("l_")), cand=sum(v for k, v in cnt.items() if k in cand_cats))
    if sum(parts.values()) != n:
        raise SystemExit("сумма причин %d ≠ сетапов %d: %s %s" % (sum(parts.values()), n, parts, sorted(set(cnt) - cand_cats)))
    # левый список
    rules = []
    keys = next(k for i, _, k in manifest if i == BASE)
    for key, grp, name, tip, active in rule_defs(thr, keys):
        if grp == "f":
            bit = FILTERS.index(key)
            only = cnt.get("s_" + key, 0)
            fail = only + sum(1 for r in rows if r["c"] == "multi" and r["m"] >> bit & 1)
        else:
            only = fail = cnt.get(key, 0)
        rules.append(dict(key=key, grp=grp, name=name, tip=tip, active=active, n=fail, only=only))
    for key, name in OUT:
        rules.append(dict(key=key, grp="c", name=name, tip="", active=True, n=cnt.get(key, 0), only=cnt.get(key, 0)))
    rules.append(dict(key="multi", grp="m", name="Не прошли сразу несколько правил", tip="На минуте среза не сдано два правила и больше; в списке каждого из них такой сетап тоже есть («только это правило» — нет).", active=True, n=cnt.get("multi", 0), only=cnt.get("multi", 0)))
    cp = c["counts"]
    # таблица «снять / добавить правило»
    tab = []
    base = runs[BASE]
    for key, kind, name, tip in OFFS:
        r = runs.get("v-off-" + key if kind == "off" else "v-add-" + key)
        if r is None or (key == "t24" and not thr.get("t24")):
            continue
        tab.append(dict(key=key, kind=kind, name=name, tip=tip, n=r["n"], sum=round(r["sum"], 2), dn=r["n"] - base["n"], dsum=round(r["sum"] - base["sum"], 2)))
    obj = dict(
        v=int(os.environ.get("TK749_V", "0")) or 2, label="найдено на этих данных · набор «30 дней» 26.10–24.11 (окна wc + n1), шорт, без выбора по P&L", lo=c["lo"], hi=c["hi"], thr=thr,
        head=dict(setups=n, cands=c["n_cand"], trades=c["n"], sum=round(c["sum"], 2),
                  natr_fail=next(x["n"] for x in rules if x["key"] == "natr"), natr_only=next(x["only"] for x in rules if x["key"] == "natr"),
                  natr_off=next(({"n": t["n"], "sum": t["sum"]} for t in tab if t["key"] == "natr"), None),
                  v0=dict(n=runs["L0"]["n"], sum=round(runs["L0"]["sum"], 2)) if "L0" in runs else None, v1=dict(n=runs["L1"]["n"], sum=round(runs["L1"]["sum"], 2)) if "L1" in runs else None,
                  base_keys=next(k for i, _, k in manifest if i == BASE)),
        rules=rules, parts=parts, off=tab,
        formation=dict(pivots=cp.get("pivots", 0), joined=cp.get("joined", 0), tried=cp.get("tried", 0), small=cp.get("small", 0), zakol=cp.get("zakol", 0), born=cp.get("born", 0),
                       alive=cp.get("alive", 0), pre=sum(r["pre"] for r in rows)),
        periods=c["periods"])
    os.makedirs(datadir, exist_ok=True)
    json.dump(obj, open(datadir + "/funnel.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"), allow_nan=False)
    json.dump(rows, open(datadir + "/funnel-setups.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"), allow_nan=False)
    print("funnel.json %d КБ, funnel-setups.json %d КБ; сетапов %d, части %s" % (os.path.getsize(datadir + "/funnel.json") // 1024, os.path.getsize(datadir + "/funnel-setups.json") // 1024, n, parts))
    # минутки сетапов
    import numpy as np
    import tk741_cluster as C
    import tk727_lib as L727
    out = datadir + "/funnel"
    shutil.rmtree(out + ".new", ignore_errors=True)
    os.makedirs(out + ".new")
    cache, miss, total = {}, 0, 0
    for r, s in zip(rows, ss):
        w = s["win"]
        b = C.bars(w, s["sym"])
        if b is None:
            miss += 1
            continue
        k = (w, s["sym"])
        if k not in cache:
            cache.clear()
            nv = L727.natr(dict(h=b[1], l=b[2], c=b[3], pres=b[6].astype(bool)), 30)
            cache[k] = np.concatenate([[np.nan], nv[:-1]])      # NATR30 закрытой минуты k − 1 — значение, известное на минуте k (как у движка)
        known = cache[k]
        nb = len(b[0])
        a = r["a"]
        m0, m1 = max(0, a - PRE_MIN), min(nb - 1, a + POST_MIN)
        pk = pack_bars(b, m0, m1)
        pk["t0"] = t0[w] + m0 * 60000
        pk["nat"] = np.where(np.isfinite(known[m0:m1 + 1]), np.rint(known[m0:m1 + 1] * 1e5), -1).astype(np.int64).tolist()
        pk["sg"] = int(a - m0)
        pk["ord"], pk["lv"] = [], []
        # версии цены уровня — ступени от рождения: (минута от начала файла, цена); границы жизни — минуты от начала файла
        pk["lvs"] = [[int(m - m0), abs(p) / 1e8] for m, p in s["segs"]]
        pk["born"], pk["zone"], pk["kill"], pk["end"] = (None if x < 0 else int(x - m0) for x in (s["born"], s["zone_min"], s["pp_min"], s["end"]))
        pk["zlo"] = (s["vals"][8] / 1e8) if s["vals"] and s["vals"][8] else None
        json.dump(pk, open("%s.new/%d.json" % (out, r["i"]), "w"), separators=(",", ":"))
        total += 1
    old = out + ".old"
    shutil.rmtree(old, ignore_errors=True)
    if os.path.isdir(out):
        os.rename(out, old)
    os.rename(out + ".new", out)
    shutil.rmtree(old, ignore_errors=True)
    print("минутки сетапов: %d файлов, нет файла монеты у %d" % (total, miss))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
