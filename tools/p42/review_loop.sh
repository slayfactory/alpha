#!/usr/bin/env bash
# TK-745: the loop «edit the code → look at the trades» on :8090 «Trades», the «30 days» set (by default — the default tab).
#   bash tools/p42/review_loop.sh [--bin <binary on srv>] [--graph <graph.json>] [--keys "<k=v …>"] [--tag <label>] [--lo ISO --hi ISO] [--app]
# One lap: puts the code on srv → the engine on the windows wc + n1 (unit rv-run, `--keep-trades --keep-orders`) → trade rows, orders and setup levels → data/trades of the :8090 page.
# Prints the number of trades, Σ $ and the step times; the goal is ≤ 10 min per lap (engine ≈ 20 s, packing ≈ 1 min, the rest is the upload).
#   --bin   the engine binary on srv (by default the page's engine /data/p42-live/bin/alpha — a link, md5 in :8090/VERSION, TK-764; your own — `CHECK_HOST=srv BIN_OUT=… bash tools/vps-check.sh <дерево> binrel`)
#   --preset TK-804 (D5): a key set from presets.json (`python engine_keys.py presets` — the names; v1-own — the v1-own base) before --keys
#   --keys  the cell's keys on top of V0nt (`fh=0` — V1, TK-744); without keys — exactly V0nt; with `--graph` — on top of the graph's blocks
#   --graph TK-776: the v1 block graph (docs/findings/p42-graph-v1-2026-11-29.md) — the cell's base instead of V0nt; the file is here (uploaded to /data/p42-review/graphs/<метка>.graph.json) or a path on srv;
#           the binary — with `breakout graph` (TK-776). Busy (another engine or a lap with the same label is running) — a BUSY line, code 4, nothing started
#   --tag   the run label (directory /data/p42-review/<метка>, default d60)
#   --lo / --hi  entry days ISO (default 2026-09-25 … 2026-11-24 — two months, TK-767)
#   --funnel  TK-749: the level funnel — environment key `P42_FUNNEL=<--lo>:<--hi>` (one variant; `short-funnel*.csv` files next to the trades); without it the run is as before
#   --sw    TK-775: the entry-rule switches (window from the pivot fw/fx, sharp approach ra/raw, consolidation fq) — environment key `P42_SW=1`: the engine relaxes them and writes the values on every signal
#           and the outcome without portfolio limits (`short-sw.csv`, `sw/`); the run's trades — as without the key; tk775_pack.py → res/sw.json → data/trades/sw.json (the page computes by itself)
#   --nopage  do not upload data/trades to :8090 (parallel laps: one goes to :8090, without --nopage; unit `rv-run-<метка>`, CPU share — CPUQ, default 490 %, threads — THR)
#   --nosync  do not upload the code to srv (parallel laps: the first uploads the code, the rest follow)
#   --winrange "wa:ISO:ISO,wb:…"  TK-805: own windows (wa / wb / wc) and the entry days of each instead of wc + n1 (the period «01.07–30.09»: wa:2026-07-01:2026-08-25,wb:2026-08-26:2026-09-24,wc:2026-09-25:2026-09-30)
#   --per <ID> --out <name>  TK-805: the period of the trade rows (default D30) and the page directory data/<имя> (default trades; «01.07–30.09» — Q3 and trades-q3)
#   --app   upload the page code from the commit (publish.sh, TK-764: the app, the template, the server, VERSION) — after edits in tools/p42/trades-app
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
# the code to srv (LF; directories and archives are not taken). TK-764 (C1): only changed files — md5 here (without CR for .py/.sh) against md5 on srv, one tar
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
        sys.stdout.buffer.write((f + "\n").encode())')      # without CRLF (python on the PC)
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
if [ -n "$GRAPH" ]; then   # TK-776: the busy check — before the graph upload (the same lock as in review_srv.sh: units tk7*-run, plus all rv-run-* — its own, the «Run» of the «Constructor», /api/recalc rv-run-ui-*, TK-776 M2)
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
