#!/usr/bin/env python3
"""TK-804 (аудит TK-762 D4, D5): ключи движка и наборы ключей из одного источника — `alpha breakout keys --json`
(src/breakout/keys.tsv + Params::base(), src/breakout/presets.json), его вывод лежит рядом: engine_keys.json (тест движка
`generated_files_are_fresh` держит файл равным коду). Руками ключи, умолчания, допустимое и подсказки здесь не пишутся.

  python tools/p42/engine_keys.py preset <имя> [--full]   # строка ключей набора (--full — с якорем over: V0nt + набор)
  python tools/p42/engine_keys.py presets                  # имена наборов
"""
from __future__ import annotations

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CAT = json.load(open(os.path.join(HERE, "engine_keys.json"), encoding="utf-8"))
KEYS = CAT["keys"]                       # строки таблицы в порядке keys.tsv
BY_KEY = {r["key"]: r for r in KEYS}
PRESETS = CAT["presets"]

# тип ключа движка → перевод «Конфига» (eq_config.conv): u — как есть, b — 0/1, pm — ÷1000, h — мин → ч, mu — ×1e-11 (млн $), s — строка
CONV = {"int": "u", "flag": "b", "milli": "pm", "musd": "mu", "hour": "h", "str": "s", "lohi": "s", "optnum": "s", "spec": "s"}
NUMERIC = ("int", "flag", "milli", "musd", "hour")
# поля Debug без своего ключа `set` (движок печатает, задаются другим ключом): путь → (ключ, перевод, единица, пояснение, раздел), после какого поля
DEBUG_ONLY = [
    ("exit.jw_pct", ("jw", "u", "%", "наклонная линия: доля лота линии (выход)", "Вход"), "sig.jd_pm"),
    ("exit.je_pm", ("je", "pm", "%", "наклонная линия: край зоны для e1 (= e)", "Вход"), "exit.jw_pct"),
]


def conv_of(r):
    return "e" if r["key"] == "kd" else CONV[r["ty"]]       # kd — перечисление 0/1/2 (TK-783), движок печатает 1 как прежний флаг


def _fields():
    out = {}

    def put(path, f):
        out[path] = f
        for p2, f2, after in DEBUG_ONLY:
            if after == path:
                put(p2, f2)

    for r in KEYS:
        put(r["field"], (r["key"], conv_of(r), r["unit"], r["note"], r["section"]))
    return out


# поле Params (путь Debug) → (ключ, перевод, единица, пояснение, раздел) — eq_config.F
FIELDS = _fields()
# умолчания движка в единицах строки ключей (флаг — 0/1) — axes_def.DEFAULTS; строковые ключи (fa, fo, fv, источники u*) — не числа, их нет
DEFAULTS = {r["key"]: r["def"] for r in KEYS if r["ty"] in NUMERIC}
# допустимые значения (из validate*) — eq_config_keys.ALLOWED
ALLOWED = {r["key"]: r["allowed"] for r in KEYS if r["allowed"]}
# подсказки «Конфига» (≤ 8 слов) — ключи движка; прочие строки «Конфига» — config_tips.json
TIPS = {r["key"]: r["tip"] for r in KEYS}


def _to_field(r):
    v, c = r["def"], conv_of(r)
    if v is None or c == "s":
        return v
    return {"b": lambda x: bool(x), "pm": lambda x: round(x * 1000), "h": lambda x: round(x * 60), "mu": lambda x: round(x * 1e11)}.get(c, int)(v)


def field_defaults():
    """Умолчания `Params::base()` в единицах поля (путь Debug → число / bool / None / строка) — для строк «нет в движке прогона»."""
    out = {r["field"]: _to_field(r) for r in KEYS}
    out.update({"exit.jw_pct": DEFAULTS["jw"], "exit.je_pm": 0})
    return out


def preset(name, full=False):
    """Строка ключей набора; full — с якорем `over` (строка прогона целиком)."""
    p = PRESETS[name]
    return (preset(p["over"], True) + " " + p["line"]) if full and p.get("over") else p["line"]


def main(argv):
    if argv[:1] == ["presets"]:
        print("\n".join(PRESETS))
        return 0
    if argv[:1] == ["preset"] and len(argv) in (2, 3):
        if argv[1] not in PRESETS:
            print("нет набора %s (есть: %s)" % (argv[1], ", ".join(PRESETS)), file=sys.stderr)
            return 2
        print(preset(argv[1], full="--full" in argv))
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
