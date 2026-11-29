"""TK-751: проверка `step_table` — датировка смены шага по суточному НОД (`python -m unittest tk751_binance_ticks_test` из каталога `tools/p42`)."""
import datetime
import unittest

from tk751_binance_ticks import MIN_RUN, step_table

D0 = datetime.date(2026, 9, 1)


def days(*runs):
    """runs — [(суток, НОД)] подряд с D0 → {сутки: НОД}."""
    out, d = {}, 0
    for n, g in runs:
        for _ in range(n):
            out[D0 + datetime.timedelta(days=d)] = g
            d += 1
    return out


def day(n):
    return D0 + datetime.timedelta(days=n)


class StepTable(unittest.TestCase):
    def test_constant(self):
        self.assertEqual(step_table(days((20, 10)), 10), ([(D0, 10)], None))

    def test_coarse_to_fine_is_dated_at_first_fine_day(self):
        # раньше 100, с суток 20 — 10 (биржа сейчас 10): G = B, прежняя таблица теряла прошлое
        t, why = step_table(days((20, 100), (20, 10)), 10)
        self.assertEqual(t, [(D0, 100), (day(20), 10)])
        self.assertIsNone(why)

    def test_coarse_to_fine_short_coarse_run_is_noise(self):
        t, _ = step_table(days((MIN_RUN - 1, 100), (20, 10)), 10)
        self.assertEqual(t, [(D0, 10)])

    def test_fine_to_coarse_is_dated_after_last_fine_day(self):
        t, why = step_table(days((20, 10), (20, 100)), 100)
        self.assertEqual(t, [(D0, 10), (day(20), 100)])
        self.assertIsNone(why)

    def test_fine_to_coarse_unconfirmed_keeps_fine_to_the_end(self):
        t, why = step_table(days((20, 10), (MIN_RUN - 1, 100)), 100)
        self.assertEqual(t, [(D0, 10)])
        self.assertIn("не подтверждена", why)

    def test_data_coarser_than_exchange_is_not_overwritten_by_future_step(self):
        # данные на сетке 100, биржа сейчас 10, мельчей сетки в данных нет — шаг 10 к прошлому не применяется
        t, why = step_table(days((40, 100)), 10)
        self.assertEqual(t, [(D0, 100)])
        self.assertIn("грубее", why)

    def test_coarse_to_fine_then_still_finer_than_exchange_tail(self):
        # 100 → 10 → (биржа сейчас 100): грубый — позже, подтверждён
        t, _ = step_table(days((20, 100), (20, 10), (20, 100)), 100)
        self.assertEqual(t, [(D0, 100), (day(20), 10), (day(40), 100)])

    def test_gap_days_do_not_count(self):
        d = days((MIN_RUN, 100))
        d[day(MIN_RUN + 30)] = 10                     # дни между — без данных
        t, _ = step_table(d, 10)
        self.assertEqual(t, [(D0, 100), (day(MIN_RUN + 30), 10)])


if __name__ == "__main__":
    unittest.main()
