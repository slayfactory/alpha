#!/usr/bin/env bash
# TK-749: запуск пакета прогонов воронки на srv (юнит tk749-run, один движок за раз).
#   bash tools/p42/tk749_batch.sh [--bin <бинарь на srv>] [--man <манифест>] [--lo ISO --hi ISO] [--only id,id…] [--bg]
# Код tools/p42 → /data/p42-tk749/code (LF); результаты — /data/p42-tk749/runs/<id>/f749.json; журнал — /data/p42-tk749/batch.log. --bg — не ждать (юнит живёт на srv, журнал дописывается).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
BIN=/data/p42-tk749/bin/alpha-tk749; MAN=tk749_runs.tsv; LO=2026-10-26; HI=2026-11-24; ONLY=""; BG=0
while [ $# -gt 0 ]; do
  case $1 in
    --bin) BIN=$2; shift 2;; --man) MAN=$2; shift 2;; --lo) LO=$2; shift 2;; --hi) HI=$2; shift 2;; --only) ONLY=$2; shift 2;; --bg) BG=1; shift;;
    *) echo "неизвестный ключ $1"; sed -n 2,5p "$0"; exit 2;;
  esac
done
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
tar -cz *.py *.sh *.json *.js *.tsv -C ../../.claude/skills/alpha-research/scripts selection_bias.py 2>/dev/null | ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-tk749/code /data/p42-tk749/runs && tar -xz -C /data/p42-tk749/code && cd /data/p42-tk749/code && sed -i "s/\r$//" *.py *.sh *.tsv'
W="--wait --pipe"; [ "$BG" = 1 ] && W=""
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed tk749-run 2>/dev/null; systemd-run --quiet $W --unit tk749-run -p MemoryMax=40G -p CPUQuota=490% -p Nice=10 -E THR=${THR:-7} bash -c 'bash /data/p42-tk749/code/tk749_srv.sh /data/p42-tk749/code/$MAN $BIN $LO $HI $ONLY 2>&1 | tee -a /data/p42-tk749/batch.log'" 2>&1
