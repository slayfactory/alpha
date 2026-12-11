#!/bin/bash
# TK-1000: republish the four TK-999 pages (#trades/<tag>, #equity/<tags>) for 01.08.2025–10.12.2026 at POSITION = DEPOSIT (lev 1, В-274), one builder at a time.
#   systemd-run --unit=tk1000-pg --collect -p MemoryMax=20G -p CPUQuota=400% -p Nice=15 bash /data/tk1000/code/pages.sh      (srv; the run root /data/tk1000/p/run = links to the stored windows + the new `fwd`)
set -uo pipefail
PY=/data/tk592/venv/bin/python; C=/data/tk1000/code; R=/data/tk1000/p/run; W=/data/tk1000/page; mkdir -p $W
[ -s $W/mpp.json ] || { cp /data/tk999/page/mpp.json $W/mpp.json; cp -a /data/tk999/page/charts $W/charts; }      # the per-trade caches do not depend on lev (keyed by coin | signal | exit | net)
TAIL="01.08.2025–10.12.2026 · по одной позиции"; POS="без плеча (позиция = депозит)"
NOTE=", движок TK-999 (alpha-tk999.65dcbf12), 15 сохранённых окон + окно вперёд из архива Binance (05.11–10.12.2026, дни 14.11–10.12 — после периода выбора правила), 01.08.2025–10.12.2026, по одной позиции, позиция = депозит (без плеча)"
b() { echo "== $1 $(date -u +%T)"; TK999_CODE=/data/tk891/code $PY -I $C/page_build.py $R "$2" "$1" "$3" "$4" --lev 1 || echo "FAIL $1 rc=$?"; }
b tk999-base x_e25_cn "База + ночь · 2,5 % · $POS · $TAIL" "K0N + e: база + ночь, стоп 2,5 %$NOTE"
b tk999-sk1 x_e25_cn_sk1 "База + ночь + выход застрявшей (60 с) + один перезаход · 2,5 % · $POS · $TAIL" "K0N + e + правило застрявшей позиции: один немедленный перезаход, стоп 2,5 %$NOTE"
b tk999-s10-sk cn_s10p0_m1_sk "База + ночь + выход застрявшей (60 с) · стоп 10 % без перезахода · $POS · $TAIL" "K0N + e + правило застрявшей позиции (60 с, занятая монета), стоп 10 %, без перезахода, обычный тейк$NOTE"
b tk999-s10f-sk cn_s10p0_m2_sk "База + ночь + выход застрявшей (60 с) · стоп 10 % + дальний тейк, без перезахода · $POS · $TAIL" "K0N + e + правило застрявшей позиции (60 с, занятая монета), стоп 10 % + дальний тейк, без перезахода$NOTE"
echo "== all done $(date -u +%T)"
