"""TK-985 gate G1 (PS-1332 §0): the dumped rows reproduce the TK-983 table."""
import sys
sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

EXP = {("K0N + e", "2025"): (36, 220, 49.5, 2.97, 4, 2, 9, 103, 11.2), ("K0N + e", "2026"): (22, 146, 55.7, 3.25, 1, 2, 5, 52, 4.7),
       ("K5N + e", "2025"): (30, 179, 50.0, 2.12, 5, 1, 8, 100, 7.4), ("K5N + e", "2026"): (15, 115, 59.1, 3.95, 1, 2, 5, 39, 4.2)}
ok = True
for name, cell in L.LINES:
    rows = L.load(cell)
    for y in L.YEARS:
        m = L.metrics(L.Year(rows, y))
        got = (m["st_n"], m["sm_n"], round(m["wr"], 1), round(m["mean_mo"], 2), m["neg"], m["ss"], m["mm"], round(m["gap"]), round(m["dd"], 1))
        e = EXP[(name, y)]
        g = all(abs(a - b) < 1e-9 for a, b in zip(got, e))
        ok &= g
        print(name, y, got, "PASS" if g else f"FAIL exp {e}", "sharpe", round(m["sharpe"], 2), "rr", round(m["rr"], 2))
print("G1", "PASS" if ok else "FAIL")
