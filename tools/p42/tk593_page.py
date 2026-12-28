"""П-42 TK-593: сборка страницы П-42 :8090 (один HTML, данные внутри). Вкладки: «Эквити» (виды «Варианты» и «Веер»), «Сделки» (TK-741; TK-742 — приложение trades-app: <каталог>/trades-app/trades.js и trades.css), «Признаки».

Использование: <venv>/bin/python tk593_page.py <template.html> <выход: каталог страницы> [features.json]
TK-770 (29.11): «Эквити» — только прогоны review_loop из data/equity/runs.json (tools/p42/eq_runs.py) и блоки; варианты, веер и их данные со страницы убраны (код и данные — в git и на srv).
Пишет <каталог>/old.html (TK-1125: корень :8090 — страница палок, tk1125/macd_site; страница статическая: после правки JSON — запустить сборку ещё раз).
В-238: деньги страницы — position.py (позиция 1 500 $, маржа 500 $), вшиваются как window.P42_POS (метка /*__POS__*/ шаблона).
TK-696: вкладка «Цели TK-598» убрана (владелец 23.11: «удаляй»); данные целей и схема — docs/archive/page-8090-removed-tabs-2026-11-22/.
TK-606: вкладка «Признаки» — features.json (по умолчанию <каталог>/data/features.json; источник — tools/p42/ml_features.json, схема ml_features.schema.json,
плюс проверки: ссылки src ∈ sources, имена признаков не повторяются, у набора «идёт» нет цифр).
"""
from __future__ import annotations

import json
import os
import sys

import jsonschema

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import position  # noqa: E402     # В-238: position 1 500 $, margin 500 $ — the only source (window.P42_POS)

tpl_path, out_dir = sys.argv[1:3]
features_path = sys.argv[3] if len(sys.argv) > 3 else f"{out_dir}/data/features.json"
HERE = os.path.dirname(os.path.abspath(__file__))


def check_features(f):
    """Смысловые проверки features.json сверх схемы (TK-606)."""
    names = [x["name"] for s in f["sets"] for g in s["groups"] for x in g["features"]]
    dup = sorted({n for n in names if names.count(n) > 1})
    assert not dup, f"features.json: имя признака повторяется: {dup}"
    ns = sorted(x["n"] for s in f["sets"] for g in s["groups"] for x in g["features"])
    assert ns == list(range(1, len(ns) + 1)), "features.json: номера признаков n — с повторами или пропусками (должны быть 1…N)"
    bad_rel = sorted({(x["n"], k) for s in f["sets"] for g in s["groups"] for x in g["features"] for k in x.get("rel", []) if k == x["n"] or k not in ns})
    assert not bad_rel, f"features.json: rel ведёт на несуществующий или свой номер: {bad_rel}"
    bad = sorted({(x["name"], k) for s in f["sets"] for g in s["groups"] for x in g["features"] for k in x["src"] if k not in f["sources"]})
    assert not bad, f"features.json: src не из sources: {bad}"
    assert len({s["id"] for s in f["sets"]}) == len(f["sets"]), "features.json: id набора повторяется"
    for s in f["sets"]:
        assert s["status"] == "done" or not s["numbers"], f"features.json: у набора {s['id']} со статусом «идёт» цифр быть не должно"
        assert s["numbers"] == [] or s["reports"], f"features.json: у набора {s['id']} есть цифры, но нет отчёта"


def blob(x):
    return json.dumps(x, ensure_ascii=False, allow_nan=False, separators=(",", ":")).replace("</", "<\\/")


def main():
    features = json.load(open(features_path, encoding="utf-8"))
    jsonschema.validate(features, json.load(open(os.path.join(HERE, "ml_features.schema.json"), encoding="utf-8")))
    check_features(features)
    tpl = open(tpl_path, encoding="utf-8").read()
    app_js = f"{out_dir}/trades-app/trades.js"      # TK-742: version of the «Trades» app — file addresses with ?v=<file time> (browser cache)
    app_v = str(int(os.path.getmtime(app_js))) if os.path.exists(app_js) else ""
    trades_js = open(os.path.join(HERE, "tk741_trades.js"), encoding="utf-8").read().replace("/*__TRADESV__*/''", repr(app_v))
    assert os.path.exists(app_js), "нет trades-app/trades.js: сначала tools/p42/trades-app/build.sh и ml_page_update.sh (кладёт dist на srv)"
    parts = {"/*__TRADESJS__*/": trades_js, "/*__FEATURES__*/": blob(features), "/*__POS__*/null": blob(position.page())}
    assert all(tpl.count(k) == 1 for k in parts), "шаблон: метки данных"
    html = tpl
    for k, v in parts.items():
        html = html.replace(k, v)
    os.makedirs(f"{out_dir}/data", exist_ok=True)
    open(f"{out_dir}/old.html", "w", encoding="utf-8").write(html)
    print("old.html", len(html.encode("utf-8")), "байт; признаки", features["updated"], f"({len(features['sets'])} наборов)", flush=True)


if __name__ == "__main__":
    main()
