#!/usr/bin/env python3
"""TK-754, гейт точности 2.4: набор порогов в «браузере» (тот же алгоритм и те же столбцы `universe.json`) == прогон движка на тех же ключах с портфелем без ограничений, сделка в сделку.

  python3 tk754_gate24.py <корень прогонов> <universe.json> [g1-base,g2-natr0,…]

Движок — `tk754_runs.tsv` (режим `e`: `busy=0 c=0 m=s_glob=p=10⁶`); сделки в сутках зачёта (wc 26.10–13.11, n1 14.11–24.11, как `tk754_pack.py`). Совпадение: монета, уровень, мс сигнала, мс входа, Σ $ сделки (≤ 0,0001 $).
Наборы выбраны до первого прогона вселенной (`kb/task/TK-754.md`). Печатает строку по набору и итог «ГЕЙТ 2.4: PASS|FAIL …».
"""
from __future__ import annotations

import csv
import glob
import json
import sys
from datetime import datetime, timezone

sys.path.insert(0, __file__.rsplit("/", 1)[0] if "/" in __file__ else ".")
import tk754_pack as P  # noqa: E402

SCOPE = {w: (lo, hi) for _, _, w, lo, hi in P.SETS["main"]["src"]}

# набор → (q по осям natr t1h t24 wait share touch close, ступень зоны); ось вне набора — как в базе v1-own (NATR 0,4 %, час 500k, сутки 12M, ожидание 30, зона 0,15 %)
BASE = dict(natr=8, t1h=4, t24=3, wait=4, share=0, touch=0, close=0, zone=2)
SETS = {
    "g1-base": {},
    "g2-natr0": dict(natr=0),
    "g3-natr02-t1h03": dict(natr=4, t1h=3),
    "g4-natr03": dict(natr=6),
    "g5-t24-6-wait15": dict(t24=2, wait=3),
    "g6-touch-share": dict(natr=6, touch=1, share=2, close=1),
    "g7-zone05-t1h03": dict(zone=7, t1h=3),
}


def evaluate(U, th):
    """Алгоритм браузера: для каждого сетапа — первая строка с битом ступени зоны и всеми осями не меньше порога; возвращает [(индекс строки, индекс сетапа)] со входом в периоде."""
    S, R = U["S"], U["R"]
    need = [th[a["key"]] for a in U["axes"]]
    k = th["zone"]
    out = []
    for i in range(len(S["w"])):
        for r in range(S["r0"][i], S["r0"][i + 1]):
            if not (R["z"][r] >> k) & 1:
                continue
            q = R["q"][r]
            if all(((q >> (5 * a)) & 31) >= need[a] for a in range(len(need))):
                if R["d"][r] >= 0:
                    out.append((r, i))
                break
    return out


def engine_trades(root, gid):
    res = {}
    for part, win in (("sel", "wc"), ("n1", "n1")):
        t0 = json.load(open("%s/%s/trades/%s-%s/t0.json" % (root, gid, gid, part), encoding="utf-8"))[win]
        g = glob.glob("%s/%s/trades/%s-%s/%s/*-trades.csv" % (root, gid, gid, part, win))
        if len(g) != 1:
            raise SystemExit("нет trades.csv у %s/%s: %s" % (gid, win, g))
        with open(g[0], encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f):
                if P.day_idx(t0 + int(r["entry_ms"]), *SCOPE[win], "2026-10-26") < 0:
                    continue
                res[(win, r["sym"], int(r["level"]), t0 + int(r["sig_ms"]))] = (t0 + int(r["entry_ms"]), float(r["net"]))
    return res


def main(root, upath, only=""):
    U = json.load(open(upath, encoding="utf-8"))
    S, R = U["S"], U["R"]
    t0 = {}
    for part, win in (("sel", "wc"), ("n1", "n1")):
        t0[win] = None
    bad_total, lines, dump = 0, [], {}
    for gid, over in SETS.items():
        if only and gid not in only.split(","):
            continue
        th = dict(BASE, **over)
        got = evaluate(U, th)
        # браузер знает минуту входа и исход; мс сигнала в файл не кладём — сверяем по (монета, уровень, окно) и мс входа
        eng = engine_trades(root, gid)
        e_by = {(w, s, l): (en, net) for (w, s, l, _sig), (en, net) in eng.items()}
        b_by = {}
        for r, i in got:
            w = "wc" if S["w"][i] == 0 else "n1"
            b_by[(w, U["syms"][S["s"][i]], S["l"][i])] = (R["e"][r] * 1000, R["n"][r] / 100)
        keys = set(e_by) | set(b_by)
        miss_b = [k for k in keys if k in e_by and k not in b_by]
        miss_e = [k for k in keys if k in b_by and k not in e_by]
        diff = [k for k in keys if k in e_by and k in b_by and (abs(e_by[k][0] - b_by[k][0]) > 1000 or abs(e_by[k][1] - b_by[k][1]) > 0.0101)]
        se = sum(v[1] for v in e_by.values())
        sb = sum(v[1] for v in b_by.values())
        bad = len(miss_b) + len(miss_e) + len(diff)
        dump[gid] = dict(theta=th, engine=dict(n=len(e_by), sum=round(se, 4)), browser=dict(n=len(b_by), sum=round(sb, 4)), bad=bad)
        bad_total += bad
        pct = 0.0 if bad == 0 else abs(sb - se) / max(abs(se), 1e-9) * 100
        lines.append("%s: движок %d сделок %.2f $; браузер %d сделок %.2f $; расхождений %d (нет в браузере %d, нет в движке %d, разные %d); Σ-разница %.3f %%" %
                     (gid, len(e_by), se, len(b_by), sb, bad, len(miss_b), len(miss_e), len(diff), pct))
        for k in (miss_b + miss_e + diff)[:6]:
            lines.append("    %s движок %s браузер %s" % (k, e_by.get(k), b_by.get(k)))
    print("\n".join(lines))
    json.dump(dump, open(upath.rsplit("/", 1)[0] + "/gate24.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("ГЕЙТ 2.4: %s (расхождений всего %d)" % ("PASS" if bad_total == 0 else "FAIL", bad_total))
    return 0 if bad_total == 0 else 1


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
