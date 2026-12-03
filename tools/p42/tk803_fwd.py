#!/usr/bin/env python3
"""TK-803: наблюдение вперёд за замороженной R2 (L-567) и базой графа 0221 на живом движке — сутки с 25.11 по последние завершённые. Только srv, stdlib.
Наблюдение, мало суток — вердикта нет (В-115). Единицы — В-238 / п. 39, 42: $ на позицию 1 500 $ (= net движка × 3), % — от маржи 500 $, компаунд — по суткам
счёт × (1 + Σ $ суток / 500 $), старт 500 $.

  python3 tk803_fwd.py run <бинарь> <окно> [T0]                     # base, r2, f190, f225 одним вызовом `breakout tick --graph`; окно = каталог из tk794_n2_prep.sh (<окно>/n2/{cache,tree})
  python3 tk803_fwd.py report <окно> <первые сутки> <последние сутки> [<sqlite>]

Ключи R2 — ровно L-567 (как tk794_fwd.py), база — граф 0221 без ключей; прочие ключи — умолчания движка. Сутки — по дню входа UTC.
TK-848 (PS-1146, Летопись): с 25.11 рядом с R2 две линии — f190 (основная гипотеза) = ключи R2 + nc24=190000 и f225 (контроль) = ключи R2 + nc24=225000; больше ничем
не отличаются, тот же бинарь и данные. Вердикт — не здесь: PS-1146 читается в первые сутки, когда у R2 ≥ READ_N сделок вперёд; отчёт только считает сделки и показывает,
какие сделки R2 линия сняла и какие новые взяла на освободившихся уровнях."""
from __future__ import annotations

import csv
import datetime
import hashlib
import json
import math
import os
import sqlite3
import subprocess
import sys

D = datetime.date
DAY_MS = 86_400_000
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import position  # noqa: E402     # В-238: единственный источник (позиция 1 500 $, маржа 500 $)

POS_K = position.SCALE          # $ движка (номинал 500 $) → $ позиции 1 500 $
MARGIN = position.MARGIN_USD    # % и компаунд — от маржи 500 $
YEAR_DAYS = 365
EPS = 1e-9
T0_DEF = "2026-11-05"
GRAPH = "/data/p42-review/fx300rk-jw33-0221/graph.json"
TICKS = "/data/p42-tk599/tick-store"
R2_KEYS = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"       # L-567, не менять
VARIANTS = [
    ("base", ""),
    ("r2", R2_KEYS),
    ("f190", R2_KEYS + " nc24=190000"),     # PS-1146: основная (замороженная) гипотеза
    ("f225", R2_KEYS + " nc24=225000"),     # PS-1146: контрольная линия, на неё не переключаемся
]
FILTER_LINES = ("f190", "f225")            # линии с фильтром nc24; сравниваются с r2
READ_N = 60                                # PS-1146: читается в первые сутки, когда у R2 ≥ READ_N сделок вперёд


def md5(p):
    h = hashlib.md5()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def cmd_run(binp, win, t0=T0_DEF):
    out = f"{win}/out"
    os.makedirs(out, exist_ok=True)
    vf = f"{out}/variants.txt"
    with open(vf, "w") as f:
        f.write("".join(f"{lab} {keys}".rstrip() + "\n" for lab, keys in VARIANTS))
    syms = open(f"{win}/universe/symbols-crypto.txt").read().strip()
    real = os.path.realpath(binp)
    meta = {"bin": binp, "real": real, "md5": md5(real), "graph_md5": md5(GRAPH), "t0": t0, "symbols": len(syms.split(","))}
    env = dict(os.environ, P42_T0=t0, P42_SIDES="short")
    cmd = [real, "breakout", "tick", "--cache", f"{win}/n2/cache", "--trades", f"{win}/n2/tree/aggtrades", "--variants", vf, "--out", f"{out}/w",
           "--symbols", syms, "--threads", "6", "--cap-gb", "20", "--tick-store", TICKS, "--tick-store-cap-gb", "3", "--tick-store-min-free-gb", "5",
           "--graph", GRAPH]
    t = datetime.datetime.now()
    rc = subprocess.run(cmd, env=env, stdout=open(f"{out}/w.log", "w"), stderr=subprocess.STDOUT).returncode
    meta.update(rc=rc, sec=round((datetime.datetime.now() - t).total_seconds()))
    with open(f"{out}/run.json", "w") as f:
        json.dump(meta, f, ensure_ascii=False, indent=1)
    if rc != 0:
        raise SystemExit(f"engine rc={rc}")


def utc(t0, ms):
    return (datetime.datetime.fromisoformat(t0) + datetime.timedelta(milliseconds=ms)).strftime("%d.%m %H:%M")


def read_trades(win, t0, lo, hi):
    """{метка: [строка]} — сделки с суток входа [lo; hi]; usd — $ на позицию 1 500 $."""
    d0 = D.fromisoformat(t0)
    res = {}
    for lab, _ in VARIANTS:
        rows = []
        for r in csv.DictReader(open(f"{win}/out/w/{lab}/short-trades.csv")):
            ems = int(r["entry_ms"])
            day = d0 + datetime.timedelta(days=ems // DAY_MS)
            if lo <= day <= hi:
                rows.append({"day": day, "sym": r["sym"], "entry_ms": ems, "exit_ms": int(r["exit_ms"]), "entry": utc(t0, ems), "exit": utc(t0, int(r["exit_ms"])), "kind": r["kind"],
                             "takes": int(r["takes"]), "usd": float(r["net"]) * POS_K, "net": float(r["net"])})
        res[lab] = sorted(rows, key=lambda x: x["entry_ms"])
    return res


def sharpe(s):
    n = len(s)
    if n < 2:
        return None
    m = sum(s) / n
    sd = math.sqrt(sum((x - m) ** 2 for x in s) / (n - 1))
    return m / sd * math.sqrt(YEAR_DAYS) if sd > EPS else None


def maxdd(s):
    c = pk = dd = 0.0
    for x in s:
        c += x
        pk = max(pk, c)
        dd = max(dd, pk - c)
    return dd


def gaps(s):
    """Перехай: самый длинный зазор между новыми максимумами накопленного ряда и хвост после последнего максимума, сутки (как tk800_run.gaps)."""
    c = pk = 0.0
    last, gs = -1, []
    for i, x in enumerate(s):
        c += x
        if c > pk + EPS:
            if i - last > 1:
                gs.append(i - last)
            last, pk = i, c
    tail = len(s) - 1 - last
    allg = gs + ([tail] if tail > 0 else [])
    return max(allg) if allg else 0, tail


def stats(trs, lo, hi):
    nd = (hi - lo).days + 1
    s = [0.0] * nd
    for t in trs:
        s[(t["day"] - lo).days] += t["usd"]
    acct, days = MARGIN, []
    cum = 0.0
    for i, x in enumerate(s):
        acct *= 1 + x / MARGIN
        cum += x
        dd = maxdd(s[: i + 1])
        day = lo + datetime.timedelta(days=i)
        today = [t for t in trs if t["day"] == day]
        days.append({"day": day.isoformat(), "n": len(today), "usd": x, "pct": x / MARGIN * 100, "cum": cum, "acct": acct, "dd": dd, "ddp": dd / MARGIN * 100,
                     "wins": sum(1 for t in today if t["usd"] > 0)})
    dd = maxdd(s)
    gl, gt = gaps(s)
    tot = {"n": len(trs), "usd": sum(s), "pct": sum(s) / MARGIN * 100, "acct": acct, "comp": (acct / MARGIN - 1) * 100, "dd": dd, "ddp": dd / MARGIN * 100,
           "sharpe": sharpe(s), "gap": gl, "tail": gt, "wins": sum(1 for t in trs if t["usd"] > 0), "days_pos": sum(1 for x in s if x > EPS), "nd": nd}
    return days, tot


def f(x, p=2, sign=False):
    return "—" if x is None else (f"{x:+.{p}f}" if sign else f"{x:.{p}f}")


STOP_KIND = "stop"


def agg(rows):
    """Сводка списка сделок: число, Σ $ при плече 1 (номинал 500 $ движка) и 3 (позиция 1 500 $), стопы (число и Σ $ при плече 1)."""
    st = [t for t in rows if t["kind"] == STOP_KIND]
    return {"n": len(rows), "usd1": sum(t["net"] for t in rows), "usd3": sum(t["usd"] for t in rows), "stops": len(st), "stops_usd1": sum(t["net"] for t in st)}


def effect(r2_rows, line_rows):
    """PS-1146: что линия с фильтром сделала со сделками R2 (сопоставление по монете и времени входа).
    removed — сделки R2, которых у линии нет; new — сделки линии на освободившихся уровнях (у R2 их нет); changed — тот же вход, другой исход (пары R2, линия)."""
    a = {(t["sym"], t["entry_ms"]): t for t in r2_rows}
    b = {(t["sym"], t["entry_ms"]): t for t in line_rows}
    same = lambda x, y: (x["exit_ms"], x["kind"], x["takes"], round(x["net"], 9)) == (y["exit_ms"], y["kind"], y["takes"], round(y["net"], 9))
    return {"removed": [a[k] for k in a if k not in b], "new": [b[k] for k in b if k not in a],
            "changed": [(a[k], b[k]) for k in a if k in b and not same(a[k], b[k])]}


def digest(tr, lo, hi):
    """Начало отчёта (PS-1146): счётчик R2 вперёд / READ_N, таблица линий при плече 1 и 3, действие фильтра на сделки R2. Вердикта нет."""
    nd = (hi - lo).days + 1
    n_r2 = len(tr["r2"])
    L = [f"R2 forward trades so far: **{n_r2} / {READ_N}** (PS-1146 is read at ≥ {READ_N} R2 forward trades; no verdict before).", "",
         f"Forward days {lo:%d.%m} … {hi:%d.%m} ({nd}). Lev 1 = position 500 $, lev 3 = 1 500 $ (В-238; lev 1 = lev 3 ÷ 3).", "",
         "| line | trades | Σ $ lev 1 | Σ $ lev 3 | stops | stops Σ $ lev 1 |", "|---|---|---|---|---|---|"]
    for lab, _ in VARIANTS:
        a = agg(tr[lab])
        L.append(f"| {lab} | {a['n']} | {f(a['usd1'], 2, True)} | {f(a['usd3'], 2, True)} | {a['stops']} | {f(a['stops_usd1'], 2, True)} |")
    L += ["", "Filter lines against R2 (matched by coin + entry time; lev 1 $):", "",
          "| line | R2 trades removed: n / Σ $ / stops | new on freed levels: n / Σ $ / stops | changed: n / Δ $ | Σ line − Σ R2 |", "|---|---|---|---|---|"]
    for lab in FILTER_LINES:
        e = effect(tr["r2"], tr[lab])
        rm, nw = agg(e["removed"]), agg(e["new"])
        chg = sum(y["net"] - x["net"] for x, y in e["changed"])
        L.append(f"| {lab} | {rm['n']} / {f(rm['usd1'], 2, True)} / {rm['stops']} | {nw['n']} / {f(nw['usd1'], 2, True)} / {nw['stops']} | "
                 f"{len(e['changed'])} / {f(chg, 2, True)} | {f(agg(tr[lab])['usd1'] - agg(tr['r2'])['usd1'], 2, True)} |")
    return L


def effect_sections(tr):
    """По линии с фильтром: списки снятых, новых и изменённых сделок R2 (их мало)."""
    L = []
    for lab in FILTER_LINES:
        e = effect(tr["r2"], tr[lab])
        for title, rows in (("R2 trades removed", e["removed"]), ("new trades on freed levels", e["new"])):
            L += ["", f"## {lab} — {title}", "", "| day | coin | entry UTC | exit UTC | exit | takes | $ lev 3 |", "|---|---|---|---|---|---|---|"]
            for t in rows:
                L.append(f"| {t['day']:%d.%m} | {t['sym']} | {t['entry']} | {t['exit']} | {t['kind']} | {t['takes']} | {f(t['usd'], 2, True)} |")
        L += ["", f"## {lab} — changed trades (same entry, other outcome): R2 → {lab}", "", "| day | coin | entry UTC | R2 exit / takes / $ lev 3 | line exit / takes / $ lev 3 |", "|---|---|---|---|---|"]
        for x, y in e["changed"]:
            L.append(f"| {x['day']:%d.%m} | {x['sym']} | {x['entry']} | {x['kind']} / {x['takes']} / {f(x['usd'], 2, True)} | {y['kind']} / {y['takes']} / {f(y['usd'], 2, True)} |")
    return L


def cmd_report(win, lo_s, hi_s, db=None):
    run = json.load(open(f"{win}/out/run.json"))
    t0 = run["t0"]
    lo, hi = D.fromisoformat(lo_s), D.fromisoformat(hi_s)
    tr = read_trades(win, t0, lo, hi)
    res = {lab: stats(tr[lab], lo, hi) for lab, _ in VARIANTS}
    L = [f"# П-42 · наблюдение вперёд R2 (L-567), базы 0221 и линий F190 / F225 (PS-1146): {lo:%d.%m}–{hi:%d.%m}.{hi:%Y} ({(hi - lo).days + 1} сут.)",
         ""] + digest(tr, lo, hi) + [
         "",
         f"Наблюдение, мало суток — вердикта нет (В-115). Движок `{os.path.basename(run['real'])}` (md5 `{run['md5'][:8]}…`), граф 0221 (md5 `{run['graph_md5'][:8]}…`), "
         f"ключи по умолчанию движка (f190 / f225 = ключи R2 + nc24=190000 / 225000); T0 {t0}; монет {run['symbols']}; Binance USD-M, шорт.",
         "$ — на позицию 1 500 $ (маржа 500 $ × плечо 3, В-238), % — от маржи 500 $; счёт — компаунд по суткам от 500 $ (п. 39). Сутки — по дню входа UTC.",
         "",
         "| | N | Σ $ | Σ % | счёт $ (компаунд) | компаунд % | просадка $ (%) | Шарп сут. | перехай: долг. / хвост, сут | плюсовых сделок | плюсовых суток |",
         "|---|---|---|---|---|---|---|---|---|---|---|"]
    for lab, _ in VARIANTS:
        t = res[lab][1]
        L.append(f"| {lab} | {t['n']} | {f(t['usd'], 2, True)} | {f(t['pct'], 1, True)} | {f(t['acct'])} | {f(t['comp'], 1, True)} | {f(t['dd'])} ({f(t['ddp'], 1)} %) | "
                 f"{f(t['sharpe'])} | {t['gap']} / {t['tail']} | {t['wins']} из {t['n']} | {t['days_pos']} из {t['nd']} |")
    for lab, _ in VARIANTS:
        days, _ = res[lab]
        L += ["", f"## {lab} — по суткам", "", "| сутки | N | Σ $ | % | Σ накопл. $ | счёт $ | просадка до суток $ (%) | плюсовых сделок |", "|---|---|---|---|---|---|---|---|"]
        for d in days:
            L.append(f"| {d['day']} | {d['n']} | {f(d['usd'], 2, True)} | {f(d['pct'], 1, True)} | {f(d['cum'], 2, True)} | {f(d['acct'])} | {f(d['dd'])} ({f(d['ddp'], 1)} %) | {d['wins']} |")
        L += ["", f"## {lab} — сделки", "", "| сутки | монета | вход UTC | выход UTC | выход | тейков | $ |", "|---|---|---|---|---|---|---|"]
        for t in tr[lab]:
            L.append(f"| {t['day']:%d.%m} | {t['sym']} | {t['entry']} | {t['exit']} | {t['kind']} | {t['takes']} | {f(t['usd'], 2, True)} |")
    L += effect_sections(tr)
    text = "\n".join(L) + "\n"
    print(text)
    with open(f"{win}/out/report.md", "w", encoding="utf-8") as fh:
        fh.write(text)
    if db:
        con = sqlite3.connect(db)
        con.execute("create table if not exists tk803_tot(lo text, hi text, cand text, n int, usd real, pct real, acct real, comp real, dd real, ddp real, sharpe real, "
                    "gap int, tail int, wins int, days_pos int, nd int, engine text, md5 text)")
        con.execute("create table if not exists tk803_day(lo text, hi text, cand text, day text, n int, usd real, pct real, cum real, acct real, dd real, ddp real, wins int)")
        con.execute("create table if not exists tk803_trade(lo text, hi text, cand text, day text, sym text, entry text, exit text, kind text, takes int, usd real)")
        con.execute("create table if not exists tk803_line(lo text, hi text, cand text, n int, usd1 real, usd3 real, stops int, stops_usd1 real, "
                    "rem_n int, rem_usd1 real, rem_stops int, new_n int, new_usd1 real, new_stops int, chg_n int, chg_usd1 real, r2_n int, read_n int)")
        for tb in ("tk803_tot", "tk803_day", "tk803_trade", "tk803_line"):
            con.execute(f"delete from {tb} where lo=? and hi=?", (lo_s, hi_s))
        for lab, _ in VARIANTS:
            days, t = res[lab]
            con.execute("insert into tk803_tot values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                        (lo_s, hi_s, lab, t["n"], t["usd"], t["pct"], t["acct"], t["comp"], t["dd"], t["ddp"], t["sharpe"], t["gap"], t["tail"], t["wins"], t["days_pos"],
                         t["nd"], os.path.basename(run["real"]), run["md5"]))
            for d in days:
                con.execute("insert into tk803_day values(?,?,?,?,?,?,?,?,?,?,?,?)",
                            (lo_s, hi_s, lab, d["day"], d["n"], d["usd"], d["pct"], d["cum"], d["acct"], d["dd"], d["ddp"], d["wins"]))
            for x in tr[lab]:
                con.execute("insert into tk803_trade values(?,?,?,?,?,?,?,?,?,?)",
                            (lo_s, hi_s, lab, x["day"].isoformat(), x["sym"], x["entry"], x["exit"], x["kind"], x["takes"], x["usd"]))
            a = agg(tr[lab])
            e = effect(tr["r2"], tr[lab]) if lab in FILTER_LINES else {"removed": [], "new": [], "changed": []}
            rm, nw = agg(e["removed"]), agg(e["new"])
            con.execute("insert into tk803_line values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                        (lo_s, hi_s, lab, a["n"], a["usd1"], a["usd3"], a["stops"], a["stops_usd1"], rm["n"], rm["usd1"], rm["stops"], nw["n"], nw["usd1"], nw["stops"],
                         len(e["changed"]), sum(y["net"] - x["net"] for x, y in e["changed"]), len(tr["r2"]), READ_N))
        con.commit()


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) in (3, 4) and a[0] == "run":
        cmd_run(*a[1:])
    elif len(a) in (4, 5) and a[0] == "report":
        cmd_report(*a[1:])
    else:
        print(__doc__)
        sys.exit(2)
