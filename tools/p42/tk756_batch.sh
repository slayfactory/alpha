#!/usr/bin/env bash
# TK-756: запуск пакета прогонов «сжатие NATR» на srv (юнит tk756-run, один движок за раз).
#   bash tools/p42/tk756_batch.sh --bin <бинарь на srv> --man <манифест> [--lo ISO --hi ISO] [--only id,id…]
# Код tools/p42 → /data/p42-tk756/code (LF); результаты — /data/p42-tk756/runs/<id>/; журнал — /data/p42-tk756/batch.log.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
BIN=/data/p42-tk756/bin/alpha-tk756; MAN=tk756_runs.tsv; LO=2026-10-26; HI=2026-11-24; ONLY=""
while [ $# -gt 0 ]; do
  case $1 in
    --bin) BIN=$2; shift 2;; --man) MAN=$2; shift 2;; --lo) LO=$2; shift 2;; --hi) HI=$2; shift 2;; --only) ONLY=$2; shift 2;;
    *) echo "неизвестный ключ $1"; sed -n 2,5p "$0"; exit 2;;
  esac
done
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
tar -cz *.py *.sh *.json *.js *.tsv -C ../../.claude/skills/alpha-research/scripts selection_bias.py 2>/dev/null | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk756/code /data/p42-tk756/runs && tar -xz -C /data/p42-tk756/code && cd /data/p42-tk756/code && sed -i "s/\r$//" *.py *.sh *.tsv'
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk756-run 2>/dev/null; systemd-run --quiet --wait --pipe --unit tk756-run -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 -E THR=${THR:-7} bash -c 'bash /data/p42-tk756/code/tk756_srv.sh /data/p42-tk756/code/$MAN $BIN $LO $HI $ONLY 2>&1 | tee -a /data/p42-tk756/batch.log'" 2>&1
