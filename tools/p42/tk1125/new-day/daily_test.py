"""Glue: TK-1125, unit cases of `daily.py` over the turn of the year. usage: python3 daily_test.py"""
import daily

for last, days in [("2026-12-31", 92), ("2027-01-01", 93), ("2027-01-07", 99), ("2027-01-08", 100), ("2027-02-01", 124)]:
    to, limit = daily.span(last)
    assert limit == days, (last, limit)
    assert (to + 1 - daily.FROM) // daily.DAY == days, (last, to)
print("daily: ok")
