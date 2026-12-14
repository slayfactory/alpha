"""TK-1056 v4: reachability of the touch plus (critic line A) and the mirrored reclaim long (critic line D), recounted from the stored fill records.
Reads kb/task/TK-1056/data/v3/fills_rows.csv.gz (real, b = 1.0 %), stdlib only, seconds. Usage: python fill_delay.py <fills_rows.csv.gz> <out.md>"""
import csv, gzip, statistics as st, sys

SRC, OUT = sys.argv[1], sys.argv[2]
RT = 6.0
ANCH = (("p0", "A0 level"), ("p0.1", "A1 10 bps"), ("p0.3", "A2 30 bps"), ("p0.5", "A3 50 bps"), ("p0.75", "A4 75 bps"))
BINS = ((0.0, 0.0035, "<= 3 ms"), (0.0035, 0.3, "3 ms - 0.3 s"), (0.3, 1.0, "0.3 - 1 s"), (1.0, 5.0, "1 - 5 s"), (5.0, 1e12, "> 5 s"))
CUTS = (0.0035, 0.02, 0.1, 0.24, 0.3, 1.0)
rows = [r for r in csv.DictReader(gzip.open(SRC, "rt")) if r["kind"] == "real" and r["b"] == "1.0" and r["filled"] == "1"]


def short(r):                                    # P1 short, net of the round trip
    o = r["o1.0_1.0"]
    return (100.0 if o == "take" else -100.0 if o == "stop" else float(r["term"]) * 100.0) - RT


def long_(r, k, s, t):                           # the mirror long: same fill, take = the short's stop distance, stop = the short's take distance
    o = r["o" + k]
    return (s * 100.0 if o == "stop" else -t * 100.0 if o == "take" else -float(r["term"]) * 100.0) - RT


def cell(S):
    return f"{len(S)} / {st.mean(S):+.1f}" if S else "0 / -"


L = ["# TK-1056 v4 - fill delay of the touch line and the mirrored long (model on stored rows; money per fill in bps net of 6, P1 unless named)", "",
     "## 1. Touch line, real, b = 1.0 %: fills / mean by delay after the break print", "",
     "| anchor | all | " + " | ".join(b[2] for b in BINS) + " |", "|---|---|" + "---|" * len(BINS)]
for a, lab in ANCH:
    R = [r for r in rows if r["line"] == "touch" and r["anchor"] == a]
    L.append(f"| {lab} | {cell([short(r) for r in R])} | " + " | ".join(cell([short(r) for r in R if lo <= float(r["tfill"]) < hi]) for lo, hi, _ in BINS) + " |")
L += ["", "## 2. Retained fills: touch fills whose delay is above a placement delay (the fills the order would still catch; fills replaced by a later first touch are not in - an approximation, not the exact line)", "",
      "| anchor | " + " | ".join(f"> {c * 1000:g} ms" for c in CUTS) + " |", "|---|" + "---|" * len(CUTS)]
for a, lab in ANCH:
    R = [r for r in rows if r["line"] == "touch" and r["anchor"] == a]
    L.append(f"| {lab} | " + " | ".join(cell([short(r) for r in R if float(r["tfill"]) > c]) for c in CUTS) + " |")
L += ["", "## 3. Same-millisecond and 1-3 ms counts (touch line)", "", "| anchor | fills | 0 ms | 1 ms | 2 ms | 3 ms | 4-10 ms |", "|---|---|---|---|---|---|---|"]
for a, lab in ANCH:
    R = [r for r in rows if r["line"] == "touch" and r["anchor"] == a]
    ms = [round(float(r["tfill"]) * 1000) for r in R]
    L.append(f"| {lab} | {len(R)} | " + " | ".join(str(sum(1 for m in ms if m == k)) for k in range(4)) + f" | {sum(1 for m in ms if 4 <= m <= 10)} |")
L += ["", "## 4. Mirrored reclaim long on lat1 (model: same fill, same 6 bps; take = the short's stop distance, stop = the short's take distance)", "",
      "| anchor | fills | P1 (s 1 % / t 1 %) | P3 (take 1 % / stop 2 %) |", "|---|---|---|---|"]
for a, lab in ANCH:
    R = [r for r in rows if r["line"] == "lat1" and r["anchor"] == a]
    L.append(f"| {lab} | {len(R)} | {st.mean([long_(r, '1.0_1.0', 1.0, 1.0) for r in R]):+.1f} | {st.mean([long_(r, '1.0_2.0', 1.0, 2.0) for r in R]):+.1f} |")
open(OUT, "w", encoding="utf-8").write("\n".join(L) + "\n")
print("\n".join(L))
