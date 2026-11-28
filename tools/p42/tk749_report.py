#!/usr/bin/env python3
"""TK-749: сводка воронки для вкладки «Воронка» :8090 — `data/funnel.json` из прогонов `tk749_srv.sh` (f749.json). Только srv; движок не запускает.

  python3 tk749_report.py <корень прогонов> <манифест>[,<манифест>…] <выход funnel.json> [<опубликованный набор «30 дней»: каталог с res/trades.json>]

Метка всех чисел — «найдено на этих данных» (набор «30 дней» 26.10–24.11, окна wc + n1); выбора по P&L нет. Единица — сетап (уровень × монета, шорт) и сделка.
Примеры сетапов — по 3 на строку воронки, равномерно по времени рождения (детерминированно, не по P&L).
"""
from __future__ import annotations

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk749_funnel as F  # noqa: E402

NAMES = {
    "L0": "V0nt (база TK-741)",
    "L1": "V1: fh=0 (TK-744)",
    "L2": "+ старые убийцы выкл.: pk=0 pb=0 ban=0",
    "L3": "+ lm: цена уровня без среднего",
    "L4": "+ lz: закол двух пивотов",
    "L5": "+ pp: минутный прокол",
    "L6": "+ li: целостность сетапа",
    "L7": "+ fw: ожидание 30 мин, касание, проторговка (вариант C)",
}
ON_RULES = {"on-lm": "lm", "on-lz": "lz", "on-pp": "pp", "on-li": "li (с lm)", "on-fw": "fw (ожидание, касание, проторговка)"}
# строки последовательной воронки: (исход, подпись, ключ «первого», «единственного» и «всегда не сдан»); порядок — порядок проверок движка
SEQ = [
    ("l_none", "Цена не дошла до зоны входа (уровень жил до конца периода)", "none", None, None),
    ("l_pp", "Убит минутным проколом (pp) до зоны", "pp", "pp", None),
    ("l_li", "Старение / членов меньше n (li)", "li", None, None),
    ("l_pierce", "Часовой прокол основного пивота", "pierce", None, None),
    ("l_hclose", "Закрытие часа за уровнем", "hclose", None, None),
    ("l_inner", "Внутренний пивот вышел", "inner", None, None),
    ("g_natr", "Фильтр монеты (NATR, natr_min)", "natr", "natr", "natr"),
    ("g_vxhr", "Потолок волатильности / окно часа", "vxhr", "vxhr", "vxhr"),
    ("g_t1h", "Оборот за час (t1h)", "t1h", "t1h", "t1h"),
    ("g_t24", "Оборот за сутки (t24)", "t24", "t24", "t24"),
    ("g_wait", "Ожидание 30 мин после постановки (fw)", "wait", "wait", "wait"),
    ("g_touch", "Нет касания в последних fk минутах (fw)", "touch", "touch", "touch"),
    ("g_share", "Проторговка: доля минут у уровня (fm, fb)", "share", "share", "share"),
    ("g_close", "Закрытие на уровне / за ним в окне проторговки", "close", "close", "close"),
    ("g_sharec", "Проторговка: не сданы и доля, и закрытие за уровнем", None, None, None),
]
OUT = [
    ("nosig", "Кандидат есть, сигнала по ленте не было"),
    ("sig", "Сигнал по ленте, портфель не решил (нет отказа и нет сделки)"),
    ("rej0", "Отказ портфеля: уровень уже торговался"),
    ("rej1", "Отказ портфеля: монета занята"),
    ("rej2", "Отказ портфеля: пауза монеты"),
    ("rej3", "Отказ портфеля: общая пауза"),
    ("rej4", "Отказ портфеля: потолок P"),
    ("ent_beyond", "Отказ входа: цена за уровнем"),
    ("ent_stale", "Отказ входа: сигнал устарел"),
    ("ent_unfilled", "Отказ входа: заявка не исполнена"),
    ("ent_touched", "Отказ входа: уровень уже достигнут"),
    ("ent_notick", "Отказ входа: нет ленты"),
    ("ent_noroom", "Отказ входа: нет места"),
    ("trade", "Сделка"),
]


def pick(lst, k=3):
    lst = sorted(lst, key=lambda s: (s["win"], s["born"], s["sym"], s["level"]))
    if len(lst) <= k:
        return lst
    return [lst[int(len(lst) * (i + 0.5) / k)] for i in range(k)]


def agg_bars(b, a, z, maxbars=320):
    """Минутки [a, z] → столбцы шагом `step` минут: время начала, открытие, максимум, минимум, закрытие (цены в долях цены)."""
    step = max(1, -(-(z - a + 1) // maxbars))
    t, o, h, l, c = [], [], [], [], []
    for m0 in range(a, z + 1, step):
        sl = range(m0, min(z, m0 + step - 1) + 1)
        pres = [m for m in sl if b[6][m]]
        if not pres:
            continue
        t.append(m0)
        o.append(float(b[0][pres[0]]) / 1e8)
        h.append(max(float(b[1][m]) for m in pres) / 1e8)
        l.append(min(float(b[2][m]) for m in pres) / 1e8)
        c.append(float(b[3][pres[-1]]) / 1e8)
    return step, t, o, h, l, c


def example(s, t0, pub, trades_by_key):
    import tk741_cluster as C
    b = C.bars(s["win"], s["sym"])
    if b is None:
        return None
    n = len(b[0])
    lo_m = s["first"]
    hi_m = max([lo_m] + [m for m in (s["zone_min"], s["pp_min"]) if m >= 0] + ([s["end"]] if s["end"] >= lo_m else []))
    a = max(0, lo_m - 360)
    z = min(n - 1, hi_m + 360)
    if z - a > 2880:
        a = z - 2880
    step, t, o, h, l, c = agg_bars(b, a, z)
    ex = dict(win=s["win"], sym=s["sym"], level=s["level"], price=abs(s["price"]) / 1e8, cat=s["cat"], first=s["first_killer"], sole=s["sole"], fail_all=s["fail_all"],
              t0=t0[s["win"]] + a * 60000, step=step, t=[x - a for x in t], o=o, h=h, l=l, c=c,
              born=t0[s["win"]] + s["born"] * 60000, start=t0[s["win"]] + s["first"] * 60000,
              zone=None if s["zone_min"] < 0 else t0[s["win"]] + s["zone_min"] * 60000, pp=None if s["pp_min"] < 0 else t0[s["win"]] + s["pp_min"] * 60000,
              end=None if s["end"] < 0 else t0[s["win"]] + s["end"] * 60000, why=s["why"])
    tr = trades_by_key.get((s["win"], s["sym"], s["level"]))
    if tr:
        ex["trade"] = dict(entry=tr["entry_ms"], exit=tr["exit_ms"], pnl=round(tr["pnl"], 4), kind=tr["kind"], i=pub.get((tr["sym"], tr["entry_ms"])))
    return ex


def main(root, mans, out, pubdir=None):
    manifest = []
    for m in mans.split(","):
        manifest += F.manifest(m)
    ids = [i for i, _, _ in manifest]
    keys = {i: k for i, _, k in manifest}
    runs = F.load(root, ids)
    if "L7" not in runs or "L2" not in runs:
        raise SystemExit("нет прогонов L2 / L7")
    c = runs["L7"]
    pub = {}
    if pubdir and os.path.exists(pubdir + "/res/trades.json"):
        pub = {(x["sym"], x["entry_ms"]): x["i"] for x in json.load(open(pubdir + "/res/trades.json", encoding="utf-8"))}

    def row(i, ref=None):
        r = runs[i]
        d = dict(id=i, keys=keys.get(i, ""), n=r["n"], sum=round(r["sum"], 2), setups=r["n_setups"], zone=r["check"]["zone"][1], cand=r["n_cand"], traded=r["cats"].get("trade", 0),
                 zakol=r["counts"].get("zakol", 0))
        if ref:
            a = {(t[0], t[1]): t[2] for t in runs[ref]["tl"]}
            b = {(t[0], t[1]): t[2] for t in r["tl"]}
            let = [v for k, v in b.items() if k not in a]
            lost = [v for k, v in a.items() if k not in b]
            d.update(ref=ref, dn=r["n"] - runs[ref]["n"], dsum=round(r["sum"] - runs[ref]["sum"], 2), let_n=len(let), let_sum=round(sum(let), 2), lost_n=len(lost), lost_sum=round(sum(lost), 2))
        return d

    base = [dict(row(i), name=NAMES[i]) for i in ("L0", "L1") if i in runs]
    ladder, prev = [], None
    for i in ("L1", "L2", "L3", "L4", "L5", "L6", "L7"):
        if i in runs:
            d = dict(row(i, prev), name=NAMES[i])
            ladder.append(d)
            prev = i
    on = [dict(row(i, "L2"), rule=ON_RULES[i], name=ON_RULES[i]) for i in ON_RULES if i in runs]
    off = [dict(row("off-" + k, "L7"), rule=k, name=F.OFF_RU[k]) for k in F.OFF if "off-" + k in runs]
    pairs = [dict(row(i, "L7"), name=i[5:].replace("-", " + ")) for i in ids if i.startswith("pair-") and i in runs]
    cats, first, sole, fail_all = c["cats"], c["first"], c["sole"], c["fail_all"]
    t0 = {w: v["t0_ms"] for w, v in c["periods"].items()}
    trades_by_key = {(t["win"], t["sym"], t["level"]): t for t in c["trades"]}
    setups_by_cat = {}
    for s in c["setups"]:
        setups_by_cat.setdefault(s["cat"], []).append(s)
    exs, seq = [], []
    for key, label, fk, sk, ak in SEQ + [(k, l, None, None, None) for k, l in OUT]:
        lst = setups_by_cat.get(key, [])
        ids_ = []
        for s in pick(lst):
            e = example(s, t0, pub, trades_by_key)
            if e:
                exs.append(e)
                ids_.append(len(exs) - 1)
        seq.append(dict(key=key, label=label, cut=len(lst), first=first.get(fk, 0) if fk else None, sole=sole.get(sk, 0) if sk else None, fail_all=fail_all.get(ak, 0) if ak else None, ex=ids_))
    form = {k: c["counts"].get(k, 0) for k in ("pivots", "joined", "tried", "small", "zakol", "born", "alive")}
    obj = dict(v=1, label="найдено на этих данных · набор «30 дней» 26.10–24.11 (окна wc + n1), шорт, без выбора по P&L", lo=c["lo"], hi=c["hi"], base=base, ladder=ladder, on=on, off=off, pairs=pairs,
               formation=form, seq=seq, examples=exs, first=first, sole=sole, fail_all=fail_all, periods=c["periods"], meaning=json.load(open(HERE + "/tk749_meaning.json", encoding="utf-8")),
               ckeys=keys["L7"], n_setups=c["n_setups"], n_trades=c["n"], sum=c["sum"])
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    json.dump(obj, open(out, "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"), allow_nan=False)
    print("funnel.json: %d КБ; прогонов %d, примеров %d, сетапов %d, сделок C %d" % (os.path.getsize(out) // 1024, len(runs), len(exs), c["n_setups"], c["n"]))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
