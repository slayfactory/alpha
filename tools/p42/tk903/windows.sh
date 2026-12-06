#!/bin/bash
# P-42 window roots — the ONE place every batch / gate runner takes its inputs from (TK-903; sourced, not run).
# Fixed data (TK-897): m06 = the rebuilt tree /data/p42-tk686/wj (no dead links since TK-893); wa / wb / wc / n1 = /data/tk897/fix-<w>/aggtrades
# (the old trees /data/p42-tk621/{wa,wb,wc} and /data/p42-tk700/n1/tree had 1 420…5 795 dead aggTrades links each → ~15 % of the coins silently without ticks).
# Minute bars (TK-899): every window cache dir holds B42 references into the merged store /data/bars/m42 → needs a binary with `bars42` (alpha-tk899b or later).
#   . tools/p42/tk903/windows.sh;  P42_WINS / P42_WT0 / P42_CACHE / P42_TRADES / P42_SYMS;  p42_check_trees <w>…  (refuses on any dead aggTrades link)
P42_T=/data/p42-tk621
P42_WINS="m01 m02 m03 m04 m05 m06 wa wb wc n1"
declare -A P42_WT0=([m01]=2025-12-12 [m02]=2026-01-12 [m03]=2026-02-09 [m04]=2026-03-12 [m05]=2026-04-11 [m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25 [fwd]=2026-11-05)
declare -A P42_CACHE=([m01]=$P42_T/m01/cache [m02]=$P42_T/m02/cache [m03]=$P42_T/m03/cache [m04]=$P42_T/m04/cache [m05]=$P42_T/m05/cache [m06]=/data/p42-tk686/wj/cache
  [wa]=$P42_T/wa/cache [wb]=$P42_T/wb/cache [wc]=$P42_T/wc/cache [n1]=$P42_T/n1/cache [fwd]=/data/tk855/bot/cache)
declare -A P42_TRADES=([m01]=$P42_T/m01/aggtrades [m02]=$P42_T/m02/aggtrades [m03]=$P42_T/m03/aggtrades [m04]=$P42_T/m04/aggtrades [m05]=$P42_T/m05/aggtrades
  [m06]=/data/p42-tk686/wj/aggtrades [wa]=/data/tk897/fix-wa/aggtrades [wb]=/data/tk897/fix-wb/aggtrades [wc]=/data/tk897/fix-wc/aggtrades [n1]=/data/tk897/fix-n1/aggtrades
  [fwd]=/data/tk855/bot/tree/aggtrades)
declare -A P42_SYMS=([m01]=/data/p42-tk700/universe/m01.txt [m02]=/data/p42-tk700/universe/m02.txt [m03]=/data/p42-tk700/universe/m03.txt [m04]=/data/p42-tk700/universe/m04.txt
  [m05]=/data/p42-tk700/universe/m05.txt [m06]=/data/p42-tk700/universe/m06.txt [wa]=$P42_T/wa/symbols-crypto.txt [wb]=$P42_T/wb/symbols-crypto.txt
  [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
P42_GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
P42_TICKS=/data/p42-tk599/tick-store

p42_fwd_syms() {  # the bot's latest universe (forward window)
  ls -d /data/p42-tk803/w-* | sort -r | while read -r w; do [ -s "$w/universe/symbols-crypto.txt" ] && [ -d "$w/n2/tree" ] && echo "$w/universe/symbols-crypto.txt" && break; done
}

p42_check_trees() {  # <w>…: every aggTrades zip link of the window resolves (TK-897 guard); prints «<w> dead 0» or returns 1
  local w n rc=0
  for w in "$@"; do
    n=$(find -L "${P42_TRADES[$w]}/" -mindepth 2 -maxdepth 2 -type l -name '*.zip' 2>/dev/null | wc -l)
    echo "$w dead $n"
    [ "$n" = 0 ] || rc=1
  done
  return $rc
}
