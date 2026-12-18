"""TK-1125 G56 follow-up: the observed cells of the MTM selection null (alpha-wick selnull) against the walker's own tables.

The null walks `stk-rgk0.25` and `stk-rgk0.25-offw` again on the resident windows; their numbers must equal the rows of the G56 `tables.csv` (largest MTM dd, fills, money ex-UAI).
usage: python wick_g56_mtmnull_check.py mtm-null.csv tables.csv   -> one JSON line (max abs differences, the rows that differ).  Glue only.
"""
import csv
import json
import sys

BASE_NAME = {"r0": "R0 gate cell", "W10s10": "W10s10"}


def main(null_csv, tables_csv):
    nulls = list(csv.DictReader(open(null_csv, encoding="utf-8")))
    tabs = {}
    for r in csv.DictReader(open(tables_csv, encoding="utf-8"), delimiter="\t"):
        tabs[(r["base"], int(r["phase_ms"]), r["cell"])] = r
    worst = {"dd_all_base": 0.0, "dd_all_test": 0.0, "fills_base": 0.0, "fills_test": 0.0, "money_ex_base": 0.0, "money_ex_test": 0.0}
    bad = []
    for n in nulls:
        base, ph = n["label"].split("-ph")
        key = (BASE_NAME[base], int(ph))
        a = tabs[key + ("stk-rgk0.25",)]
        b = tabs[key + ("stk-rgk0.25-offw",)]
        d = {
            "dd_all_base": abs(float(n["dd_all_base"]) - float(a["dd_mtm_pct_of_coin_capital"])),
            "dd_all_test": abs(float(n["dd_all_test"]) - float(b["dd_mtm_pct_of_coin_capital"])),
            "fills_base": abs(int(n["fills_base"]) - int(a["fills"])),
            "fills_test": abs(int(n["fills_test"]) - int(b["fills"])),
            "money_ex_base": abs(float(n["money_ex_base_usd"]) - float(a["money_exUAI_usd"])),
            "money_ex_test": abs(float(n["money_ex_test_usd"]) - float(b["money_exUAI_usd"])),
        }
        for k, v in d.items():
            worst[k] = max(worst[k], v)
        if d["fills_base"] or d["fills_test"] or d["dd_all_base"] > 6e-4 or d["dd_all_test"] > 6e-4 or d["money_ex_base"] > 6e-3 or d["money_ex_test"] > 6e-3:
            bad.append({"label": n["label"], **d})
    print(json.dumps({"stage": "check-vs-tables", "rows": len(nulls), "max_abs_diff": worst, "differ": bad}))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
