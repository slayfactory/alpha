#!/usr/bin/env python3
"""TK-823: контрольные утверждения координатора K1–K6 (PS-1115 §0) — пересчёт из сырых сделок R2.
  python3 control.py [<sqlite>]        (srv)
Вход — /data/p42-tk800/out-fix1/<окно>/r2/short-trades.csv (загрузка `phase_a.load`, сутки окна по таблице WIN),
входы 01.01–24.11.2026; деньги — на позицию 1 500 $ (`net` × 3). Таблица sqlite `control` (утверждение, метрика, значение).
"""
import datetime
import os
import sqlite3
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import phase_a as A  # noqa: E402

FIX1 = "/data/p42-tk800/out-fix1"
LO, HI = datetime.date(2026, 1, 1), datetime.date(2026, 11, 24)


def main():
    db = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk823/tk823.sqlite"
    tr = [t for t in A.load(FIX1, "r2") if LO <= t["day"] <= HI]
    tr.sort(key=lambda t: (t["entry_utc"], t["sym"]))
    tot = sum(t["net"] for t in tr)
    out = []

    def put(k, metric, value):
        out.append((k, metric, float(value)))
        print(f"{k} | {metric} | {value:.4f}" if isinstance(value, float) else f"{k} | {metric} | {value}")

    put("K0", "trades", len(tr))
    put("K0", "sum_usd", tot)

    # K1: шестичасовые блоки по часу входа UTC
    for b in range(4):
        x = [t["net"] for t in tr if int(t["entry_utc"][11:13]) // 6 == b]
        put("K1", f"block_{6 * b:02d}_{6 * b + 6:02d}_n", len(x))
        put("K1", f"block_{6 * b:02d}_{6 * b + 6:02d}_usd", sum(x))

    # K2: цена входа 0,01–0,1 $ (обе трактовки границ)
    for name, f in (("[0.01,0.1)", lambda p: 0.01 <= p < 0.1), ("[0.01,0.1]", lambda p: 0.01 <= p <= 0.1), ("(0.01,0.1]", lambda p: 0.01 < p <= 0.1)):
        x = [t["net"] for t in tr if f(t["entry_px"])]
        put("K2", f"px{name}_n", len(x))
        put("K2", f"px{name}_usd", sum(x))
        put("K2", f"px{name}_share", sum(x) / tot)
    for name, f in (("<0.01", lambda p: p < 0.01), ("[0.1,1)", lambda p: 0.1 <= p < 1), (">=1", lambda p: p >= 1)):
        x = [t["net"] for t in tr if f(t["entry_px"])]
        put("K2", f"px{name}_n", len(x))
        put("K2", f"px{name}_usd", sum(x))

    # K3: монеты с Σ $ > 0
    coins = {}
    for t in tr:
        coins[t["sym"]] = coins.get(t["sym"], 0.0) + t["net"]
    put("K3", "coins", len(coins))
    put("K3", "coins_pos", sum(v > 0 for v in coins.values()))
    put("K3", "coins_neg", sum(v < 0 for v in coins.values()))
    put("K3", "coins_pos_share", sum(v > 0 for v in coins.values()) / len(coins))

    # K4: самая длинная серия убыточных сделок подряд по времени входа
    for name, f in (("net<0", lambda v: v < 0), ("net<=0", lambda v: v <= 0)):
        best = cur = 0
        end = None
        for t in tr:
            cur = cur + 1 if f(t["net"]) else 0
            if cur > best:
                best, end = cur, t["entry_utc"]
        put("K4", f"longest_loss_run_{name}", best)
        print(f"K4 | конец серии {name} | {end}")
    xs = sorted(tr, key=lambda t: (t["exit_utc"], t["sym"]))
    best = cur = 0
    for t in xs:
        cur = cur + 1 if t["net"] < 0 else 0
        best = max(best, cur)
    put("K4", "longest_loss_run_by_exit", best)

    # K5: 20 лучших сделок
    o = sorted((t["net"] for t in tr), reverse=True)
    put("K5", "top20_usd", sum(o[:20]))
    put("K5", "top20_share", sum(o[:20]) / tot)
    put("K5", "rest_n", len(o) - 20)
    put("K5", "rest_usd", sum(o[20:]))

    # K6: удержание ≤ 10 минут
    for name, f in (("<=10min", lambda h: h <= 10.0), ("<10min", lambda h: h < 10.0)):
        x = [t["net"] for t in tr if f(t["hold_min"])]
        y = [t["net"] for t in tr if not f(t["hold_min"])]
        put("K6", f"hold{name}_n", len(x))
        put("K6", f"hold{name}_share", len(x) / len(tr))
        put("K6", f"hold{name}_usd", sum(x))
        put("K6", f"hold{name}_rest_n", len(y))
        put("K6", f"hold{name}_rest_usd", sum(y))

    con = sqlite3.connect(db)
    con.execute("DROP TABLE IF EXISTS control")
    con.execute("CREATE TABLE control (claim TEXT, metric TEXT, value REAL)")
    con.executemany("INSERT INTO control VALUES (?,?,?)", out)
    con.commit()


if __name__ == "__main__":
    main()
