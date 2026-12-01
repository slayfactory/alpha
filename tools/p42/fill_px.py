"""TK-810: средняя цена выхода шорта по исполнениям сделки из журнала заявок движка (`<клетка>-orders.csv`, `TK743_ORDERS=1`).

Прежняя формула `вход × (1 − gross / 500 $)` считала, что обе части вошли по цене первой: у сделки одной частью (вторая не вошла) линия
«выход (ср.)» вставала на половине хода, у сделки двумя частями ход второй части мерился от цены первой.

Здесь: монеты каждого выхода q = size_u / цена входа своей части (size_u — доля части в $ движка по цене её входа);
цена выхода = Σ q · px / Σ q по всем выходам (тейки, возврат к уровню, трейл, стоп — любые роли, кроме входов).
Валовой P&L по тем же исполнениям Σ size · (1 − px / вход части) сверяется с `gross` движка (`check_gross`).
Безубыток (`breakeven`) — цена выхода всех вошедших частей, при которой Σ size_части · (1 − x / вход части) = комиссии.
"""
from __future__ import annotations

ENTRY_ROLES = ("e1", "e2", "el")      # роли входа журнала (src/breakout/orders.rs role_name): e1, e2; el — лот линии `jw` (TK-773b, вместо e1)


def is_entry(role):
    """Вход: e1, e2, el и ступени лесенки `gk` g2…g8 (TK-808, лот j + 1); выходных ролей на «g» нет."""
    return role in ENTRY_ROLES or (role[:1] == "g" and role[1:].isdigit())
GROSS_TOL = 1e-4        # $ движка: `gross` в trades.csv — 6 знаков, цены — e8


def entries(orows):
    """Вошедшие части сделки: часть → (цена входа e8, size_u)."""
    ent = {}
    for r in orows:
        if r["event"] == "fill" and is_entry(r["role"]):
            lot = int(r["lot"])
            assert lot not in ent, ("часть вошла дважды", lot)
            ent[lot] = (int(r["px_e8"]), int(r["size_u"]))
    return ent


def breakeven(orows, fees):
    """Безубыток шорта (цена): Σ usd_части · (1 − x / вход части) = fees ($ движка) → x = (Σ usd − fees) / Σ (usd / вход)."""
    ent = entries(orows)
    assert ent, "нет входа"
    return (sum(sz / 1e6 for _, sz in ent.values()) - fees) / sum(sz / 1e6 / (e / 1e8) for e, sz in ent.values())


def exit_px(orows):
    """Строки журнала заявок одной сделки (dict: lot, role, event, px_e8, size_u) → (цена выхода, валовой P&L $ движка, частей вошло)."""
    ent = entries(orows)
    q = qx = g = 0.0
    out = {}
    for r in orows:
        if r["event"] != "fill" or is_entry(r["role"]):
            continue
        lot = int(r["lot"])
        assert lot in ent, ("выход части без входа", lot, r["role"])
        e, sz, px = ent[lot][0], int(r["size_u"]), int(r["px_e8"])
        qi = sz / e
        q += qi
        qx += qi * px
        g += sz / 1e6 * (1.0 - px / e)
        out[lot] = out.get(lot, 0) + sz
    assert ent and out == {k: v[1] for k, v in ent.items()}, ("выходы не закрыли вошедшие части", ent, out)
    return qx / q / 1e8, g, len(ent)


def check_gross(g, gross, key):
    assert abs(g - gross) <= GROSS_TOL, ("валовой P&L по исполнениям не равен движку", key, g, gross)
