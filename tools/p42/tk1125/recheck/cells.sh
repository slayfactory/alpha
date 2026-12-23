#!/bin/bash
# Glue: TK-1125 PS-1508, the cell file of the re-check map: the string of cell 1504 as 1700 (base), P01 - P29 as 1701 - 1729 (one change each), 1730 = 1700 without the dead keys (gate only).
# cells.sh <cells.in of the all-coins run, grid p> <out.in>
set -eu
awk -F'\t' 'BEGIN{OFS="\t"}
  function put(id, name, from, to,   s, r, i, out, f) {
    s = base
    if (from == "+") s = s ";" to
    else if (from != "") { if (index(s, ";" from ";") == 0) { print "no key " from > "/dev/stderr"; exit 3 }; sub(";" from ";", to == "" ? ";" : ";" to ";", s) }
    split(row, f, "\t"); f[1] = id; f[3] = s; f[7] = name; out = f[1]; for (i = 2; i in f; i++) out = out OFS f[i]; print out }
  NR == 1 { print; next }
  $1 == 1504 { row = $0; base = $3 }
  END {
    if (base == "") exit 4
    put(1700, "base", "", "")
    put(1701, "p01-be3", "be=5", "be=3"); put(1702, "p02-be4", "be=5", "be=4"); put(1703, "p03-be6", "be=5", "be=6"); put(1704, "p04-be8", "be=5", "be=8")
    put(1705, "p05-bw300", "+", "bw=300"); put(1706, "p06-bw3000", "+", "bw=3000")
    put(1707, "p07-bb1", "bb=2", "bb=1"); put(1708, "p08-bb3", "bb=2", "bb=3")
    put(1709, "p09-bq15s", "+", "bq=15000"); put(1710, "p10-bq300s", "+", "bq=300000")
    put(1711, "p11-bo0.1", "+", "bo=0.1"); put(1712, "p12-bo0.3", "+", "bo=0.3")
    put(1713, "p13-wave12", "+", "wf=12;ws=104;wg=42")
    put(1714, "p14-x2-39-15", "mf=12;ms=104;mg=42", "mf=2;ms=39;mg=15"); put(1715, "p15-x6-52-21", "mf=12;ms=104;mg=42", "mf=6;ms=52;mg=21")
    put(1716, "p16-x8-70-28", "mf=12;ms=104;mg=42", "mf=8;ms=70;mg=28"); put(1717, "p17-x18-156-63", "mf=12;ms=104;mg=42", "mf=18;ms=156;mg=63")
    put(1718, "p18-x24-208-84", "mf=12;ms=104;mg=42", "mf=24;ms=208;mg=84")
    put(1719, "p19-rs0.15", "rs=0.25", "rs=0.15"); put(1720, "p20-rs0.35", "rs=0.25", "rs=0.35;rsh=20"); put(1721, "p21-rs0.5", "rs=0.25", "rs=0.5;rsh=20")
    put(1722, "p22-stop1pct", "rs=0.25", "ihs=1;sr=a;sg=0")
    put(1723, "p23-tgt2", "rx=b", "rx=t;rt=2"); put(1724, "p24-tgt3", "rx=b", "rx=t;rt=3"); put(1725, "p25-run1", "rx=b", "rx=r;rt=1")
    put(1726, "p26-wave3", "+", "wf=3;ws=26;wg=10")
    put(1727, "p27-led", "rx=b", "rx=s;rw=1:0;rn3=3")
    put(1728, "p28-bf5", "bf=4", "bf=5"); put(1729, "p29-bf6", "bf=4", "bf=6")
    base = base ";"
    n = split("rg ls lk ln rn dmax kg cl nw sf taux", dead, " ")
    for (i = 1; i <= n; i++) if (sub(";" dead[i] "=[^;]*;", ";", base) != 1) { print "no dead key " dead[i] > "/dev/stderr"; exit 5 }
    sub(/;$/, "", base)
    put(1730, "base-no-dead-keys", "", "")
  }' "$1" > "$2"
[ "$(wc -l < "$2")" -eq 32 ] || { echo "cells: $(wc -l < "$2") lines"; exit 1; }
