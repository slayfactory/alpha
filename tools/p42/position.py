"""В-238 (владелец 01.12: «плечо 3 на 500 баксах это 1500 денег на позицию»; «компаунд считается соответственно на изначальный деп, то есть изначально было 500 условно»):
единственный источник денег П-42 в отчётах и на страницах :8090.

- Позиция = 1 500 $ (маржа 500 $ × плечо 3): все $ в отчётах и на страницах — на позицию 1 500 $.
- Проценты (Σ, просадка, компаундинг) — от маржи 500 $.
- Движок считает в номинале 500 $ (`NOTIONAL_U` в src/breakout/trade.rs; байтовые ворота не трогаем): $ движка × SCALE = $ позиции.
- Компаундинг 100 % (preferences п. 39): счёт_0 = 500 $; позиция суток = счёт × плечо; счёт_{d+1} = счёт_d × (1 + P&L суток на 1 500 $ / 500 $); % = счёт / 500 − 1.

Страница получает те же числа через tk593_page.py (window.P42_POS, метка `/*__POS__*/` шаблона); trades-app читает window.P42_POS (src/lib/position.ts).
"""
from __future__ import annotations

ENGINE_USD = 500.0          # номинал сделки движка, $ (= NOTIONAL_U / 1e6; сверка — tests/test_position.py)
MARGIN_USD = 500.0          # маржа = стартовый депозит компаундинга, $
LEVERAGE = 3
POS_USD = MARGIN_USD * LEVERAGE     # 1 500 $ на позицию
SCALE = POS_USD / ENGINE_USD        # $ движка → $ позиции (× 3)
LABEL = "позиция 1 500 $ (маржа 500 $ × плечо 3)"
# маржа в единицах движка: исследовательские библиотеки, что считают $ на номинал 500 $ (tk736_lib, tk620_rr), берут % от неё —
# $ движка / MARGIN_ENGINE_USD = $ позиции / MARGIN_USD (те же проценты от маржи 500 $)
MARGIN_ENGINE_USD = MARGIN_USD / SCALE


def usd(x):
    """$ движка (номинал 500 $) → $ на позицию 1 500 $."""
    return x * SCALE


def pct(x):
    """$ на позицию → % от маржи 500 $."""
    return x / MARGIN_USD * 100.0


def compound(daily):
    """Суточный ряд P&L на позицию 1 500 $ (при счёте 500 $) → счёт на конец каждых суток при 100 % реинвесте; старт — MARGIN_USD."""
    acc, out = MARGIN_USD, []
    for x in daily:
        acc *= 1.0 + x / MARGIN_USD
        out.append(acc)
    return out


def compound_pct(daily):
    """Итог компаундинга, % от стартовой маржи (счёт_конец / 500 − 1)."""
    c = compound(daily)
    return ((c[-1] if c else MARGIN_USD) / MARGIN_USD - 1.0) * 100.0


def page():
    """Числа для страницы (window.P42_POS)."""
    return {"pos": POS_USD, "margin": MARGIN_USD, "lev": LEVERAGE, "engine": ENGINE_USD, "scale": SCALE, "label": LABEL}
