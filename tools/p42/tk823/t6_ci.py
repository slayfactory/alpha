#!/usr/bin/env python3
"""TK-823, Т6 (PS-1116): ДИ Σ $ после удаления одних лучших суток — пункт предрегистрации, не посчитанный в phase_b.py.
  python3 t6_ci.py [<sqlite>]        (srv; numpy)
Ряды — готовые таблицы `phase_a_days` (движок R2, сутки с нулями) и `honest_days` (ряд «при исполнении» L-583);
бутстреп — `phase_b.boot` (круговой блочный, блок ⌈n^(1/3)⌉, 10 000 розыгрышей, seed 823). Строки дописываются в `tests`.
"""
import os
import sqlite3
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import phase_a as A  # noqa: E402
import phase_b as B  # noqa: E402

METRICS = ("sum_wo_top1_day_check", "lo95_wo_top1_day", "hi95_wo_top1_day", "p_le0_wo_top1_day")


def main():
    db = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk823/tk823.sqlite"
    con = sqlite3.connect(db)
    rng = np.random.default_rng(A.SEED)
    con.execute(f"DELETE FROM tests WHERE test = 'T6' AND metric IN ({', '.join('?' * len(METRICS))})", METRICS)
    honest = dict(con.execute("SELECT day, honest FROM honest_days"))
    for per in (B.P1, B.P2):
        days = con.execute("SELECT day, pnl FROM phase_a_days WHERE variant = 'r2' AND day BETWEEN ? AND ? ORDER BY day", per).fetchall()
        series = {"движок": np.array([p for _, p in days]), "честное": np.array([honest.get(d, 0.0) for d, _ in days])}
        for tag, s in series.items():
            cut = np.delete(s, int(np.argmax(s)))
            b = B.boot(cut, rng)
            scope = f"{tag} {B.NAMES[per]}"
            note = f"сутки {len(s)}, Σ ряда {s.sum():.2f}"
            for m, v in zip(METRICS, (cut.sum(), np.percentile(b, 2.5), np.percentile(b, 97.5), (b <= 0).mean())):
                con.execute("INSERT INTO tests VALUES (?,?,?,?,?)", ("T6", scope, m, float(v), note))
            print(scope, note, f"без лучших суток {cut.sum():.2f} [{np.percentile(b, 2.5):.1f}; {np.percentile(b, 97.5):.1f}] P(Σ ≤ 0) {(b <= 0).mean():.3f}")
    con.commit()


if __name__ == "__main__":
    main()
