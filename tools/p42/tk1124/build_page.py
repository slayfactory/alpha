"""TK-1124: build kb/task/TK-1124/vessels-model.html = page_template.html + vcore.js + the 639 trades + params.json (run fit_model.py first)."""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(__file__))
from vmodel import ROOT, load

HERE = os.path.dirname(__file__)
OUT = os.path.join(ROOT, "kb", "task", "TK-1124")
P = json.load(open(os.path.join(OUT, "params.json"), encoding="utf-8"))
d = load()
MON = ["янв", "фев", "мар", "апр", "май", "июн", "июл", "авг", "сен", "окт", "ноя", "дек"]
names = [f"{MON[int(m[5:]) - 1]} {m[:4]}" for m in d["months"]]
starts = [int((np.datetime64(m + "-01") - np.datetime64("2025-08-01")).astype(int)) for m in d["months"]]
mdays = [starts[i + 1] - starts[i] for i in range(16)] + [31]
trades = [[int(a), int(b), round(float(c), 5)] for a, b, c in zip(d["t_day"], d["t_c"], d["t_x"])]
RU = {
    "n0": "639 сделок / 16,32 мес. (16 полных и 10 дней)",
    "sd_n": "разброс числа сделок по 16 полным месяцам (от 21 до 76)",
    "stop": "46 стопов из 639 сделок",
    "small": "251 мелкий минус из 639",
    "W": "среднее по 342 выигрышам",
    "S": "среднее по 251 мелкому минусу",
    "L": "среднее по 46 стопам",
    "cvW": "разброс размера (σ / среднее) по 342 выигрышам",
    "cvS": "то же по 251 мелкому минусу",
    "cvL": "то же по 46 стопам",
}
fit = {k: {"value": v["value"], "source": RU[k]} for k, v in P["fit"].items()}
data = {"names": names, "monthStart": starts, "monthDays": mdays, "trades": trades, "fit": fit, "regime": P["regime"], "edge_se": P["edge_se"]}
html = open(os.path.join(HERE, "page_template.html"), encoding="utf-8").read()
html = html.replace("/*VCORE*/", open(os.path.join(HERE, "vcore.js"), encoding="utf-8").read())
html = html.replace("/*DATA*/null", json.dumps(data, ensure_ascii=False, separators=(",", ":")))
out = os.path.join(OUT, "vessels-model.html")
open(out, "w", encoding="utf-8").write(html)
print("written", out, len(html), "bytes;", len(trades), "trades")
