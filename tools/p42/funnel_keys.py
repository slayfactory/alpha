"""TK-804 (аудит TK-762 B4, D5): набор «Воронки» (θ: ступени сетки осей и зона) → строка ключей движка для «Пересчитать движком».
Сервер страницы (ml_page_server.py) только принимает θ и ставит задачу; строку собирает этот модуль: база — набор `funnel` (engine_keys.json,
src/breakout/presets.json), пороговые ключи — ступени сетки (как src/breakout/universe.rs и tk754_pack.AXES). Строка набора не меняется
против прежнего сервера (тот же хэш → тот же result.json в /data/p42-tk754/recalc)."""
from __future__ import annotations

import engine_keys

# ступени сетки по осям: значение ключа движка по номеру ступени q = 1…N (0 — правило выкл.)
NATR = ["0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.35", "0.4", "0.45", "0.5", "0.55", "0.6", "0.65", "0.7", "0.75", "0.8", "0.85", "0.9", "0.95", "1"]
T1H = ["0.1", "0.2", "0.3", "0.5", "0.75", "1", "2"]
T24 = ["3", "6", "12", "24", "48"]
WAIT = ["5", "10", "15", "30", "60", "120"]
SHARE = ["10", "25", "50"]
RS = ["1000", "900", "800", "700", "600", "500"]      # TK-756: сжатие NATR r ≤ R; прежняя запись `nr` ×1000 (движок принимает её переходным правилом D6) — ради прежних хэшей наборов
SQ = [("1", " nb=1440"), ("1", " nb=4320"), ("2", "")]       # оси r24, r72, rlife → ключи движка (`nq`, `nb`); у движка одно правило сжатия за раз
ZONES = ["0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.4", "0.5", "0.75", "1", "1.5", "2"]
BASE_KEYS = engine_keys.preset("funnel")     # структура уровней v1-own + fk=30 fb=1; пороговые ключи — из набора
LIMITS = [len(NATR), len(T1H), len(T24), len(WAIT), len(SHARE), 1, 1, len(RS), len(RS), len(RS)]
NQ_MSG = "движок считает одно правило сжатия NATR за раз: оставьте одно из r24 / r72 / rlife"


def keys_of(q, zone):
    """Набор → строка ключей движка; None — набор не из белого списка."""
    if not (isinstance(q, list) and len(q) == len(LIMITS) and all(isinstance(x, int) and not isinstance(x, bool) and 0 <= x <= m for x, m in zip(q, LIMITS))):
        return None
    if not (isinstance(zone, int) and not isinstance(zone, bool) and 0 <= zone < len(ZONES)):
        return None
    g = lambda arr, i: arr[i - 1] if i else "0"      # noqa: E731
    sq = "".join(" nq=%s%s nr=%s" % (SQ[k][0], SQ[k][1], RS[q[7 + k] - 1]) for k in range(3) if q[7 + k])
    return "%s natr_min=%s t1h=%s t24=%s fw=%s fm=%s ft=%d fc=%d e=%s%s" % (BASE_KEYS, g(NATR, q[0]), g(T1H, q[1]), g(T24, q[2]), WAIT[q[3] - 1] if q[3] else "1", g(SHARE, q[4]), q[5], q[6], ZONES[zone], sq)


def check(q, zone):
    """(строка ключей, None) или (None, текст отказа) — всё, что сервер проверяет в наборе."""
    if isinstance(q, list) and len(q) == len(LIMITS) and sum(1 for x in q[7:] if x) > 1:
        return None, NQ_MSG
    keys = keys_of(q, zone)
    return (keys, None) if keys is not None else (None, "набор не из сетки")
