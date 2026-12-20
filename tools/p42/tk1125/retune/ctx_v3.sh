#!/usr/bin/env bash
# TK-1125 retune spec v3 (G2): the contexts of every calendar month of the run from the STRICT window build (6 bursts known at D), and the windows per month under both rules.
#   old    = the stored rule (5 known): `alpha-wickwin ctx` over out-ab3 (inputs in-ab, day1 2026-11-13: A / B run, through 13.11.2026)
#   strict = the A / B inputs rebuilt under `--strict-known true` (out-ab-strict, same inputs, same day1)
#   one    = the ONE strict build through 18.12.2026 (out-c18-v2: inputs in-c18, rank watch-c18, day1 2026-12-18; the whole run, strict by default past 13.11)
# Output: $O/{old,strict,one}/<YYYY-MM>/ (context dirs) and $O/counts.tsv (windows with D inside the month, windows that only end inside it, per rule) and $O/cmp.txt (strict vs one: windows.tsv equal?).
# Glue only (the computation is `alpha-wickwin ctx`, Rust). Run under the engine lock as an own systemd unit on srv.
set -u
BIN=${BIN:-/data/tk1125/win/bin/alpha-wickwin5}; W=/data/tk1125/win; O=${O:-/data/tk1125/retune-v3/ctx}; TH=${THREADS:-8}
mkdir -p $O; : > $O/counts.tsv; : > $O/cmp.txt
months="2025-12 2026-01 2026-02 2026-03 2026-04 2026-05 2026-06 2026-07 2026-08 2026-09 2026-10 2026-11 2026-12"
ms() { python3 -c "import datetime,sys; y,m=map(int,sys.argv[1].split('-')); a=datetime.datetime(y,m,1,tzinfo=datetime.timezone.utc); b=datetime.datetime(y+(m==12),m%12+1,1,tzinfo=datetime.timezone.utc); print(int(a.timestamp()*1000), int(b.timestamp()*1000))" $1; }
printf 'month\trule\twin_D_in_month\twin_ending_in_month\tcoins\n' >> $O/counts.tsv
for ym in $months; do
  read -r M0 M1 <<< "$(ms $ym)"
  # a month that the A / B run does not reach (after 13.11.2026) has no old / strict-AB cut
  for rule in old strict one; do
    case $rule in
      old)    A="--inputs $W/in-ab --wins $W/out-ab3 --day1 2026-11-13";;
      strict) A="--inputs $W/in-ab --wins $W/out-ab-strict --day1 2026-11-13";;
      one)    A="--inputs $W/in-c18 --rank $W/watch-c18 --wins $W/out-c18-v2 --day1 2026-12-18";;
    esac
    if [ $ym = 2026-12 ] && [ $rule != one ]; then continue; fi
    out=$O/$rule/$ym; rm -rf $out; mkdir -p $out
    s=$(date +%s.%N)
    # shellcheck disable=SC2086
    "$BIN" ctx $A --out $out --ms0 $M0 --ms1 $M1 --threads $TH > $out.log 2>&1; rc=$?
    w=$(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}')
    nin=$(awk -F'\t' -v a=$M0 -v b=$M1 'NR>1 && $3>=a && $3<b' $out/windows.tsv | wc -l); nall=$(( $(wc -l < $out/windows.tsv) - 1 )); nc=$(awk -F'\t' 'NR>1{c[$1]=1} END{n=0; for(k in c)n++; print n}' $out/windows.tsv)
    printf '%s\t%s\t%s\t%s\t%s\n' $ym $rule $nin $nall $nc >> $O/counts.tsv
    echo "WALL ctx $rule $ym rc=$rc $w s" >> $O/wall.txt
  done
  if [ -f $O/strict/$ym/windows.tsv ] && [ -f $O/one/$ym/windows.tsv ]; then
    if cmp -s $O/strict/$ym/windows.tsv $O/one/$ym/windows.tsv; then echo "$ym windows.tsv strict(A/B inputs) = one(c18 build): byte-equal" >> $O/cmp.txt; else echo "$ym windows.tsv strict vs one DIFFER ($(diff <(cut -f1-4 $O/strict/$ym/windows.tsv) <(cut -f1-4 $O/one/$ym/windows.tsv) | grep -c '^[<>]') lines)" >> $O/cmp.txt; fi
  fi
done
