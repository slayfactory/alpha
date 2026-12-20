#!/usr/bin/env bash
# TK-1125 month C: the causality cut (the verifier's caveat: `tk.tsv`, `natr/` and `rank.tsv` of a month-C context span the whole run, so the entry engine must read them by time only).
# A copy of the context is CUT at T (wick times after T dropped, NATR minutes after T dropped, hour-rank hours after T dropped); the entry engine runs on the cut context; every fill whose window ends before T
# must be byte for byte the fill of the run on the full context, and the windows that end after T must NOT all equal it (the control: the cut does bite). Glue only: the entries are `alpha-wickentry run`; the file cut and the
# row comparison below move text, they compute nothing.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-monthc-cut --collect --wait -p MemoryMax=40G -p Nice=19 -E BE=<alpha-wickentry> bash monthc_cut.sh
set -u
BE=${BE:?BE}; R=${R:-/data/tk1125/month-c}; CTX=${CTX:-/data/tk1125/win/ctx-c18-v2}; FULL=${FULL:-$R/run/entries1}; TH=${THREADS:-8}
T=${T:-1796083200000}                                                                # 2026-12-01 00:00 UTC
MONTH=${MONTH:-2026-11-14:2026-12-18}
C=$R/cut; rm -rf "$C"; mkdir -p "$C/ctx/natr"
PY=${PY:-python3}
$PY - "$CTX" "$C/ctx" "$T" <<'EOF'
import os, sys, struct
src, dst, T = sys.argv[1], sys.argv[2], int(sys.argv[3])
DAY0 = 20434; T0 = DAY0 * 86400000
nmin = (T - T0) // 60000 + 1                    # minutes 0 .. the minute of T
nhr = (T - T0) // 3600000 + 1                   # hours 0 .. the hour of T
open(os.path.join(dst, "windows.tsv"), "wb").write(open(os.path.join(src, "windows.tsv"), "rb").read())
n_tk = n_tk_cut = 0
with open(os.path.join(src, "tk.tsv")) as f, open(os.path.join(dst, "tk.tsv"), "w") as g:
    for line in f:
        sym, _, rest = line.rstrip("\n").partition("\t")
        ts = [int(x) for x in rest.split(",") if x]
        k = [x for x in ts if x <= T]
        n_tk += len(ts); n_tk_cut += len(k)
        g.write(sym + "\t" + ",".join(map(str, k)) + "\n")
n_rk = 0
with open(os.path.join(src, "rank.tsv")) as f, open(os.path.join(dst, "rank.tsv"), "w") as g:
    for line in f:
        sym, _, rest = line.rstrip("\n").partition("\t")
        r = rest.split(",")
        n_rk += len(r)
        g.write(sym + "\t" + ",".join(r[:nhr]) + "\n")
n_nat = n_nat_cut = 0
for fn in os.listdir(os.path.join(src, "natr")):
    b = open(os.path.join(src, "natr", fn), "rb").read()
    n_nat += len(b) // 4; n_nat_cut += min(len(b) // 4, nmin)
    open(os.path.join(dst, "natr", fn), "wb").write(b[: 4 * nmin])
print(f"cut at {T}: wick times {n_tk} -> {n_tk_cut}, rank hours {n_rk} -> kept first {nhr} per coin, NATR minutes {n_nat} -> {n_nat_cut}")
EOF
s=$(date +%s.%N); "$BE" run --ctx "$C/ctx" --out "$C/entries" --threads $TH --month $MONTH --cut-end > "$C/entries.json" 2> "$C/entries.err"; rc=$?
echo "WALL cut-entries rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s"
$PY - "$FULL" "$C/entries" "$T" <<'EOF'
import os, sys
full, cut, T = sys.argv[1], sys.argv[2], float(sys.argv[3])
tot_before = tot_before_eq = tot_after = tot_after_eq = 0
for fn in sorted(os.listdir(full)):
    if not fn.startswith("fills-"):
        continue
    def rows(p):
        L = [l.rstrip("\n").split("\t") for l in open(p) if not l.startswith("#")]
        return L[0], L[1:]
    h, a = rows(os.path.join(full, fn)); h2, b = rows(os.path.join(cut, fn))
    iw = h.index("wend")
    ka = {tuple(r) for r in a if float(r[iw]) < T}; kb = {tuple(r) for r in b if float(r[iw]) < T}
    tot_before += len(ka); tot_before_eq += len(ka & kb)
    xa = {tuple(r) for r in a if float(r[iw]) >= T}; xb = {tuple(r) for r in b if float(r[iw]) >= T}
    tot_after += len(xa); tot_after_eq += len(xa & xb)
    print(f"{fn}: before T {len(ka)} fills, {len(ka & kb)} equal, {len(ka ^ kb)} differ in the symmetric difference; from T on {len(xa)} fills, {len(xa & xb)} equal")
print(f"TOTAL before T: {tot_before} fills, {tot_before_eq} equal (must be all); from T on: {tot_after} fills, {tot_after_eq} equal (control: fewer than all)")
EOF
