#!/usr/bin/env bash
# TK-745: цикл «правим код → смотрим сделки» на :8090 «Сделки», набор «30 дней» (по умолчанию — вкладка по умолчанию).
#   bash tools/p42/review_loop.sh [--bin <бинарь на srv>] [--graph <graph.json>] [--keys "<k=v …>"] [--tag <метка>] [--lo ISO --hi ISO] [--app]
# Один круг: выкладывает код на srv → движок на окнах wc + n1 (юнит rv-run, `--keep-trades --keep-orders`) → строки сделок, заявки и уровни сетапа → data/trades страницы :8090.
# Печатает число сделок, Σ $ и время шагов; цель — ≤ 10 мин на круг (движок ≈ 20 с, упаковка ≈ 1 мин, остальное — выкладка).
#   --bin   бинарь движка на srv (по умолчанию движок страницы /data/p42-live/bin/alpha — ссылка, md5 в :8090/VERSION, TK-764; свой — `CHECK_HOST=srv BIN_OUT=… bash tools/vps-check.sh <дерево> binrel`)
#   --preset TK-804 (D5): набор ключей из presets.json (`python engine_keys.py presets` — имена; v1-own — база v1-own) перед --keys
#   --keys  ключи клетки поверх V0nt (`fh=0` — V1, TK-744); без ключей — ровно V0nt; с `--graph` — поверх блоков графа
#   --graph TK-776: граф блоков v1 (docs/findings/p42-graph-v1-2026-11-29.md) — база клетки вместо V0nt; файл здесь (выкладывается в /data/p42-review/graphs/<метка>.graph.json) или путь на srv;
#           бинарь — с `breakout graph` (TK-776). Занято (идёт другой движок или круг с той же меткой) — строка BUSY, код 4, ничего не запущено
#   --tag   метка прогона (каталог /data/p42-review/<метка>, по умолчанию d60)
#   --lo / --hi  сутки входа ISO (по умолчанию 2026-09-25 … 2026-11-24 — два месяца, TK-767)
#   --funnel  TK-749: воронка уровней — ключ окружения `P42_FUNNEL=<--lo>:<--hi>` (один вариант; файлы `short-funnel*.csv` рядом со сделками); без него прогон прежний
#   --sw    TK-775: переключатели правил входа (окно от пивота fw/fx, резкий подход ra/raw, проторговка fq) — ключ окружения `P42_SW=1`: движок ослабляет их и пишет значения на каждом сигнале
#           и исход без ограничений портфеля (`short-sw.csv`, `sw/`); сделки прогона — как без ключа; tk775_pack.py → res/sw.json → data/trades/sw.json (страница считает сама)
#   --nopage  не выкладывать data/trades на :8090 (параллельные круги: на :8090 уходит один, без --nopage; юнит `rv-run-<метка>`, доля процессора — CPUQ, по умолчанию 490 %, потоки — THR)
#   --nosync  не выкладывать код на srv (параллельные круги: код выкладывает первый, остальные идут следом)
#   --winrange "wa:ISO:ISO,wb:…"  TK-805: свои окна (wa / wb / wc) и сутки входа каждого вместо wc + n1 (период «01.07–30.09»: wa:2026-07-01:2026-08-25,wb:2026-08-26:2026-09-24,wc:2026-09-25:2026-09-30)
#   --per <ID> --out <имя>  TK-805: период строк сделок (по умолчанию D30) и каталог страницы data/<имя> (по умолчанию trades; «01.07–30.09» — Q3 и trades-q3)
#   --app   выложить код страницы из коммита (publish.sh, TK-764: приложение, шаблон, сервер, VERSION) — после правок tools/p42/trades-app
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
BIN=/data/p42-live/bin/alpha; KEYS=""; PRESET=""; GRAPH=""; TAG=d60; LO=2026-09-25; HI=2026-11-24; APP=0; NOPAGE=0; SYNC=1; FUN=0; SW=0; WRANGE=""; PER=D30; OUT=trades
while [ $# -gt 0 ]; do
  case $1 in
    --bin) BIN=$2; shift 2;; --keys) KEYS=$2; shift 2;; --preset) PRESET=$2; shift 2;; --graph) GRAPH=$2; shift 2;; --tag) TAG=$2; shift 2;; --lo) LO=$2; shift 2;; --hi) HI=$2; shift 2;; --app) APP=1; shift;; --nopage) NOPAGE=1; shift;; --nosync) SYNC=0; shift;; --funnel) FUN=1; shift;; --sw) SW=1; shift;; --winrange) WRANGE=$2; shift 2;; --per) PER=$2; shift 2;; --out) OUT=$2; shift 2;;
    *) echo "неизвестный ключ $1"; sed -n 2,20p "$0"; exit 2;;
  esac
done
case $TAG in *[!A-Za-z0-9_-]*|"") echo "метка — латиница, цифры, _ и -"; exit 2;; esac
if [ -n "$PRESET" ]; then PK=$(python engine_keys.py preset "$PRESET") || exit 2; KEYS="$PK${KEYS:+ $KEYS}"; fi
FUNENV=""; [ "$FUN" = 1 ] && FUNENV="-E P42_FUNNEL=$LO:$HI"
[ "$SW" = 1 ] && FUNENV="$FUNENV -E P42_SW=1"
case $WRANGE$PER$OUT in *[!A-Za-z0-9_:,-]*) echo "--winrange / --per / --out — латиница, цифры, : , - _"; exit 2;; esac
[ -n "$WRANGE" ] && FUNENV="$FUNENV -E P42_WINRANGE=$WRANGE"
FUNENV="$FUNENV -E P42_PER=$PER -E P42_OUT=$OUT"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
T0=$(date +%s)
lap() { echo "[$(( $(date +%s) - T0 )) с] $*"; }
if [ "$APP" = 1 ]; then
  bash publish.sh || exit 3
  lap "код страницы выложен (publish.sh)"
fi
# код на srv (LF; каталоги и архивы не берём). TK-764 (C1): только изменённые файлы — md5 здесь (без CR у .py/.sh) против md5 на srv, один tar
if [ "$SYNC" = 1 ]; then
  CH=$(ssh "${KEY[@]}" "$HOST" 'mkdir -p /data/p42-review/code && cd /data/p42-review/code && md5sum *.py *.sh *.json *.js 2>/dev/null' | python -c '
import glob, hashlib, sys
have = {}
for l in sys.stdin.read().splitlines():
    if l.strip():
        m, f = l.split(None, 1)
        have[f.strip()] = m
SB = "../../.claude/skills/alpha-research/scripts/selection_bias.py"   # TK-765: selection_bias — из репо (скилл), не копией с чужого каталога srv
for f in sorted(set(glob.glob("*.py") + glob.glob("*.sh") + glob.glob("*.json") + glob.glob("*.js"))) + ["selection_bias.py"]:
    b = open(SB if f == "selection_bias.py" else f, "rb").read()
    if f.endswith((".py", ".sh")):
        b = b.replace(b"\r\n", b"\n")
    if have.get(f) != hashlib.md5(b).hexdigest():
        sys.stdout.buffer.write((f + "\n").encode())')      # без CRLF (python на ПК)
  if [ -n "$CH" ]; then
    LF=$(echo "$CH" | grep -E '\.(py|sh)$' | tr '\n' ' ' || true)
    SBT=""; echo "$CH" | grep -qx selection_bias.py && SBT="-C ../../.claude/skills/alpha-research/scripts selection_bias.py"
    tar -c $(echo "$CH" | grep -vx selection_bias.py) $SBT | ssh "${KEY[@]}" "$HOST" "cd /data/p42-review/code && tar -x && { [ -z '$LF' ] || sed -i 's/\r\$//' $LF; }"
  fi
  echo "код: изменённых файлов $(echo -n "$CH" | grep -c . || true)"
fi
lap "код выложен"
UNIT=rv-run-$TAG
GENV=""
if [ -n "$GRAPH" ]; then   # TK-776: занятость — до выкладки графа (тот же замок, что в review_srv.sh: юниты tk7*-run, плюс все rv-run-* — свой, «Прогнать» «Конструктора», /api/recalc rv-run-ui-*, TK-776 M2)
  busy=$(ssh "${KEY[@]}" "$HOST" "systemctl list-units --no-legend --state=active 'tk7*-run*' 'rv-run-*' 2>/dev/null | awk '{print \$1}' | tr '\n' ' '")
  if [ -n "${busy// /}" ]; then echo "BUSY: идёт счёт ($busy) — один движок за раз; ждать"; exit 4; fi
  if [ -f "$GRAPH" ]; then
    SG=/data/p42-review/graphs/$TAG.graph.json
    ssh "${KEY[@]}" "$HOST" "mkdir -p /data/p42-review/graphs && cat > $SG" < "$GRAPH" || exit 3
    lap "граф выложен: $SG"
  else
    SG=$GRAPH
    ssh "${KEY[@]}" "$HOST" "test -f '$SG'" || { echo "нет графа $GRAPH (ни здесь, ни на srv)"; exit 2; }
  fi
  GENV="-E P42_GRAPH=$SG"
fi
ssh "${KEY[@]}" "$HOST" "systemctl reset-failed $UNIT 2>/dev/null; systemd-run --quiet --wait --pipe --unit $UNIT -p MemoryMax=40G -p CPUQuota=${CPUQ:-490}% -p Nice=10 -E THR=${THR:-7} -E NOPAGE=$NOPAGE $FUNENV $GENV bash /data/p42-review/code/review_srv.sh '$TAG' '$BIN' '$KEYS' '$LO' '$HI'" 2>&1 | tee /tmp/review-loop-$TAG.log
rc=${PIPESTATUS[0]}
[ "$rc" = 4 ] && echo "BUSY (код 4): движок занят — круг не запущен"
lap "готово (rc=$rc): http://5.231.25.224:8090/#trades — вкладка «Сделки»"
exit "$rc"
