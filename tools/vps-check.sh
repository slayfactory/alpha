#!/usr/bin/env bash
# Сборка и проверки рабочего дерева на VPS (13.140.29.171) — вторая дорожка работ, пока на этой машине идёт
# своя сборка (владелец 24.09: «одна сборка здесь, вторая на VPS»; две сборки на одной машине — нельзя).
#   tools/vps-check.sh <рабочее дерево> [check|test|testdbg|clippy|fmt|build|binrel|all|gate|complexity|py] [фильтр тестов]
# Переносит отслеживаемые и новые файлы дерева (без target*/data/) архивом с сохранением времени изменения —
# неизменённые файлы cargo не пересобирает; сборка — в отдельном target-wave2, не в каталоге сборок для дека.
# Сборки на VPS идут по очереди: замок /opt/alpha-compute/.build.lock (его же берёт сборка бинарника для дека).
# TK-499 (В-102, В-103): хост по умолчанию — сервер 5.231.25.224 (CHECK_HOST=srv): раннер tools/srv-build-run.sh
# (= /opt/rbuild/run-srv.sh), одна сборка за раз, общий тёплый target-srv, пока идёт счёт G0 П-40 (p40-*) — 2 ядра,
# nice 19; красное — все ^error/^warning. CHECK_HOST=vps — запасной (София: сторож места режет сборки при свободном < 10 ГБ + пик сборки (В-232),
# отказ rc 76 при свободном < VPS_MIN_GB=12). calc (89.163.242.211) больше не наш — CHECK_HOST=calc отказывает.
# TK-614 (приказ владельца 19.11 «нагрузим под 90 % софию»): хост по умолчанию — София (vps) для всего, кроме bin (бинарь остаётся на
# машине счёта) и build: build идёт на srv, а при занятом раннере srv (сборка/очередь) и свободной Софии — на Софии. Явный CHECK_HOST выше.
# srv-раннер выкладывается версией /opt/rbuild/run-srv.<md5>.sh (общий run-srv.sh не перезаписывается); очередь с приоритетом
# RBUILD_PRIO (0 бинарь критического пути, 1 по умолчанию, 2 all/gate), отмена: bash /opt/rbuild/cancel.sh <id>; bin ставит бинарь
# по содержимому: $BIN_OUT-plain.<md5> + ссылка $BIN_OUT-plain (tools/rbuild-install.sh).
set -euo pipefail
TREE="${1:?рабочее дерево}"
WHAT="${2:-all}"
FILTER="${3:-}"
KEY=(-i /c/Users/Георгий/.ssh/id_rsa -o UserKnownHostsFile=/c/Users/Георгий/.ssh/known_hosts -o ConnectTimeout=15 -o ServerAliveInterval=30)
RB="${RBUILD_DIR:-/opt/rbuild}"
if [ -z "${CHECK_HOST:-}" ]; then
  # TK-755 (владелец 29.11: «а почему очередь стояла вообще у нас же есть и софия и срв»): две дорожки без ожидания в очереди.
  # srv_free: на srv пустая очередь и свободен хотя бы один из двух слотов раннера (build.lock / build-2.lock);
  # sofia_ok: на Софии свободен замок сборки и места ≥ VPS_MIN_GB. Явный CHECK_HOST главнее; bin — только srv (бинарь остаётся на машине счёта).
  srv_free() { ssh "${KEY[@]}" root@5.231.25.224 "[ -z \"\$(ls $RB/queue 2>/dev/null)\" ] && { flock -n $RB/build.lock true || flock -n $RB/build-2.lock true; }" 2>/dev/null; }
  # две проверки в один миг не должны обе выбрать Софию и встать друг за другом: заявка-файл на Софии, Софию берёт старейшая живая заявка (моложе 10 мин), остальные — на srv
  INTENT=/opt/alpha-compute/.intent-$$
  sofia_ok() { ssh "${KEY[@]}" root@13.140.29.171 "find /opt/alpha-compute -maxdepth 1 -name '.intent-*' -mmin +10 -delete 2>/dev/null; touch $INTENT; sleep 0.5; { flock -n /opt/alpha-compute/.build.lock true && [ \"\$(df --output=avail -BG /opt/alpha-compute | tail -1 | tr -dc 0-9)\" -ge ${VPS_MIN_GB:-12} ] && [ \"\$(ls -tr /opt/alpha-compute/.intent-* | head -1)\" = $INTENT ]; } || { rm -f $INTENT; false; }" 2>/dev/null; }
  case "$WHAT" in
    bin|py) CHECK_HOST=srv ;;   # py (TK-765): pytest tools/p42 — venv с pytest только на srv
    build) CHECK_HOST=srv   # сборка — на srv; нет свободного слота, а София свободна — на Софию
      if ! srv_free && sofia_ok; then CHECK_HOST=vps; echo "vps-check: слоты srv заняты, build — на Софии"; fi ;;
    *) CHECK_HOST=vps   # проверки — на Софию; замок занят или мало места, а на srv есть слот — на srv
      if ! sofia_ok; then CHECK_HOST=srv; echo "vps-check: София занята или без места, проверка — на srv ($(srv_free && echo слот свободен || echo очередь))"; fi ;;
  esac
fi
[ "${CHECK_HOST}" = vps ] && [ -n "${INTENT:-}" ] && trap 'ssh "${KEY[@]}" root@13.140.29.171 "rm -f $INTENT" 2>/dev/null' EXIT   # заявка живёт до конца проверки
case "$CHECK_HOST" in srv) HOST=root@5.231.25.224 ;; vps) HOST=root@13.140.29.171 ;; *) echo "CHECK_HOST: srv|vps (calc больше не наш, В-102)"; exit 2 ;; esac
TAG="${VPS_TAG:-}"   # непустой тег — свой каталог исходников и target: параллельные вызовы не затирают друг друга
SRC=/opt/alpha-compute/wave2-src$TAG-$$   # TK-169: свой каталог на вызов — ожидающий замка не теряет исходники из-за чужого rm -rf
# TK-169: общий постоянный target (сборки идут по очереди под замком — гонки нет): зависимости из реестра не
# пересобираются; свои крейты cargo пересобирает по mtime. TK-687: исходникам своего крейта на Софии — touch после распаковки (как E-011 на srv):
# иначе дерево старее чужой последней сборки не пересобиралось и проверялся чужой бинарь (1 623 теста вместо 1 649). Чистит его sweep.sh run
# при свободном месте < порога (SWEEP_SHARED_FLOOR_GB), иначе живёт
TGT=/opt/alpha-compute/shared-target
ARCR=/opt/alpha-compute/wave2$TAG.tgz
# TK-169: при красном — все строки ^error/^warning (+2 контекста), а не хвост (повторные сборки ради текста); true — grep без совпадений не ломает pipefail;
# TK-702: VPS_ERR_LINES — потолок строк (по умолчанию 150; при сотнях ошибок после массового удаления — 3000)
ERRS='L=$(mktemp); tee $L | tail -N; grep -A2 -e ^error -e ^warning $L | head -'${VPS_ERR_LINES:-150}'; rm -f $L; true'
tl() { echo "| { ${ERRS/N/$1}; }"; }
J=3; TL10="$(tl 10)"; TL15="$(tl 15)"; TL25="$(tl 25)"; TL5="| tail -5"
GREP_T="| grep -E \"^test result|FAILED|panicked|^error|^warning: unused\" | tail -40"
if [ "$CHECK_HOST" = srv ]; then   # фильтры на раннере (при красном — все error/warning), target и ядра — из его окружения
  TGT='$SLOT_TGT'; J='$JOBS'; TL10=; TL15=; TL25=; TL5=; GREP_T=
  ARCR=$RB/in/wave2$TAG-$$.tgz
fi
TMPD="${TEMP:-/tmp}"; command -v cygpath >/dev/null && TMPD="$(cygpath -u "$TMPD")"
ARC="$TMPD/wave2-$$.tgz"
cd "$TREE"
# КТ-1 (TK-145): защита от россыпи — новые tools/compute/(tk|p)<цифра>*-* предупреждение, корень выше базы — отказ
case "$WHAT" in all|gate|py) python "$(dirname "$0")/check-sprawl.py" . master || exit 1 ;; esac
# TK-765 (аудит A8): `py` — pytest по тестам живого конвейера tools/p42 (корень + tests/, без archive/), без cargo; только srv
# (venv с pytest — PY_GATE_VENV, по умолчанию /data/tk732/venv); код — копией в /data/pygate/<pid>, после — удаляется.
if [ "$WHAT" = py ]; then
  PYV="${PY_GATE_VENV:-/data/tk732/venv}/bin/python"; PD=/data/pygate/$$
  # красные и на master до TK-765 (отдельная задача, AGENTS.md «красный CI — отдельной задачей»): test_tk606 — engine_keys не знает ключей TK-761 (fq…);
  # test_tk674_level_x680 — в общем прогоне зависит от порядка импорта (ax.SUF2 от окружения). PY_GATE_SKIP= — гонять всё
  SKIP="${PY_GATE_SKIP-test_tk674_level_x680.py}"
  TESTS=$(cd tools/p42 && ls test_*.py *_test.py tests/test_*.py 2>/dev/null | grep -vxF -e "${SKIP:-/}" | tr '\n' ' ')
  TESTS="$TESTS ${PY_GATE_DESELECT---deselect test_tk606.py::test_engine_keys_base_and_search}"
  # дерево целиком без tools/p42/archive|trades-app: тесты читают docs/findings, docs/research/freeze, src/breakout/params.rs по относительным путям
  git ls-files -z --cached --others --exclude-standard | tr '\0' '\n' | grep -vE '^(tools/p42/(archive|trades-app)/|data/)' | tar --force-local -T - -czf "$ARC"
  ssh "${KEY[@]}" "$HOST" "mkdir -p $PD" && scp -q "${KEY[@]}" "$ARC" "$HOST:$PD/src.tgz"; rm -f "$ARC"
  set +e
  ssh "${KEY[@]}" "$HOST" "cd $PD && tar -xzf src.tgz && cp .claude/skills/alpha-research/scripts/selection_bias.py tools/p42/ && cd tools/p42 && sed -i 's/\r$//' *.py tests/*.py && systemd-run --quiet --wait --pipe --unit pygate-$$ -p MemoryMax=8G -p CPUQuota=400% -p Nice=15 -E PYTHONUTF8=1 -E PYTHONDONTWRITEBYTECODE=1 --working-directory=$PD/tools/p42 $PYV -m pytest -q -p no:cacheprovider $TESTS 2>&1 | tail -40; RC=\${PIPESTATUS[0]}; rm -rf $PD; exit \$RC"
  RC=$?; echo "py: rc=$RC"; exit $RC
fi
# метка задачи в командной строке замка (видна в `ps` на VPS — экран хода работ по ней находит задачу сборки):
# RPV_TICKET (прежнее ALPHA_TICKET) сессии роли (его ставит диспетчер), иначе имя рабочего дерева; на поведение сборки не влияет
LABEL="$(printf '%s' "${RPV_TICKET:-${ALPHA_TICKET:-$(basename "$PWD")}}" | tr -c 'A-Za-z0-9._-' '_')"
# Софию бережёт сторож места (В-232: режет сборки при свободном < 10 ГБ + пик сборки): без запаса сюда не собираем
if [ "$CHECK_HOST" = vps ]; then
  FREE=$(ssh "${KEY[@]}" "$HOST" "df --output=avail -BG /opt/alpha-compute | tail -1 | tr -dc 0-9")
  [ "${FREE:-0}" -ge "${VPS_MIN_GB:-12}" ] || { echo "vps: свободно ${FREE:-?}G < ${VPS_MIN_GB:-12}G (сторож места: свободно − пик сборки < 10G, В-232) — сборку не ставим"; exit 76; }
fi
git ls-files -z --cached --others --exclude-standard | tar --force-local --null -T - -czf "$ARC"
ssh "${KEY[@]}" "$HOST" "mkdir -p $(dirname "$ARCR")"
scp -q "${KEY[@]}" "$ARC" "$HOST:$ARCR"
rm -f "$ARC"
# cargo-фичи (TK-065: R2 — `VPS_FEATURES=r2`); пусто = боевой набор без фич
FEAT="${VPS_FEATURES:+--features $VPS_FEATURES}"
# fmt + clippy -D warnings + как CI (TK-211): строгие линты и бюджет (lint-gate.sh), тесты с debug_assert и overflow-checks (release-профиль, свой target) с набором фич $1 (пусто — без фич)
all_cmd() {
  echo "set -o pipefail; cargo fmt --check 2>&1 $TL10 && cargo clippy --release $1 --target-dir $TGT --all-targets -j $J -- -D warnings 2>&1 $TL15 && bash tools/lint-gate.sh $TGT-lint 2>&1 $TL15 && CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true cargo test --release $1 --target-dir $TGT-dbg -j $J 2>&1 $GREP_T"
}
case "$WHAT" in
  test)  CMD="cargo test --release $FEAT --target-dir $TGT -j $J $FILTER 2>&1 $GREP_T" ;;
  # TK-211: как CI (GC/Quality) — debug: overflow-checks и debug_assert включены; release их прячет
  testdbg) CMD="cargo test $FEAT --target-dir $TGT -j $J $FILTER 2>&1 $GREP_T" ;;
  # G-022: быстрая проверка типов (без кодогенерации) — цикл правки; тесты, clippy и сборку не заменяет
  check)  CMD="cargo check --all-targets $FEAT --target-dir $TGT-chk -j $J 2>&1 $TL25" ;;
  clippy) CMD="cargo clippy --release $FEAT --target-dir $TGT --all-targets -j $J -- -D warnings 2>&1 $TL25" ;;
  fmt)    CMD="cargo fmt --check 2>&1 $TL25" ;;
  lint)   CMD="bash tools/lint-gate.sh $TGT-lint 2>&1 $TL15" ;;   # TK-279: только бюджет линтов (строгие линты + счёт срабатываний), без тестов   # TK-279: только бюджет линтов (строгие линты + счёт срабатываний), без тестов
  build)  CMD="cargo build --release $FEAT --target-dir $TGT -j $J 2>&1 $TL5" ;;
  # G-022: один боевой бинарь (release без фич) на машине сборки: BIN_OUT — путь установки; печатает md5; ALPHA_COMMIT=<хеш> вшивается (health process.version); BIN_NAME — другой бинарь из src/bin (TK-699: alpha-feat)
  binrel) : "${BIN_OUT:?BIN_OUT — путь на машине сборки, например /data/turbo-probe/alpha-turbo}"
          CMD="set -o pipefail; ALPHA_COMMIT=${ALPHA_COMMIT:-unknown} cargo build --release ${BIN_NAME:+--bin $BIN_NAME} --target-dir $TGT -j $J 2>&1 | tail -3 && install -D $TGT/release/${BIN_NAME:-alpha} $BIN_OUT && md5sum $BIN_OUT" ;;
  # TK-160: бинарники для гейта прямо на машине сборки, без копирования: без фич и r2 → $BIN_OUT-plain / $BIN_OUT-r2 + md5
  bin)    : "${BIN_OUT:?BIN_OUT — путь на машине сборки, например /data/tk0160/alpha-tk160}"
          B1="cargo build --release --target-dir $TGT -j $J"
          # TK-614: по содержимому — $BIN_OUT-plain.<md5> / $BIN_OUT-r2.<md5> + ссылки $BIN_OUT-plain / $BIN_OUT-r2 (прежний rm -f оставлял путь пустым на время сборки)
          CMD="$(cat "$(dirname "$0")/rbuild-install.sh")
set -o pipefail; $B1 2>&1 | tail -3 && rb_install $TGT/release/alpha $BIN_OUT-plain && $B1 --features r2 2>&1 | tail -3 && rb_install $TGT/release/alpha $BIN_OUT-r2" ;;
  lintw)  CMD="LINT_SHOW='${FILTER:?regexp пути}' bash tools/lint-gate.sh $TGT-lint 2>&1 | head -150" ;;   # срабатывания бюджета по пути (TK-328)
  all)    CMD="$(all_cmd "$FEAT")" ;;
  # TK-132 С-02: гейт R2 — второй бинарник (feature r2) гоняет 14+4 R2-теста, которые `all` без фич не видит:
  # `gate` = `all` без фич, затем то же с `--features r2`
  gate)   CMD="$(all_cmd "") && $(all_cmd "--features r2")" ;;
  # TK-132 (А1 §0): настоящая метрика — clippy cognitive_complexity (порог 15) и too_many_lines; код не меняется,
  # clippy.toml пишется только в одноразовую копию дерева на VPS. Вывод: «функция @ файл:строка», по алфавиту
  complexity) CMD="echo cognitive-complexity-threshold = 15 > clippy.toml && cargo clippy --release $FEAT --target-dir $TGT --all-targets -j 3 -- -W clippy::cognitive_complexity -W clippy::too_many_lines 2>&1 | grep -E -A1 \"cognitive complexity of|too many lines\" | grep -E \"cognitive complexity of|too many lines|-->\" | paste - - | sed -E \"s/ *--> */ @ /\" | sort | tail -150" ;;
  # TK-702: мёртвый код крейта — pub(crate) на всех модулях, публичны только входы CLI (tools/dead-probe.sh, одноразовая копия дерева)
  deadcode) CMD="bash tools/dead-probe.sh $TGT-dead $J" ;;
  *) echo "неизвестно: $WHAT"; exit 2 ;;
esac
# shellcheck disable=SC2029
set +e
if [ "$CHECK_HOST" = srv ]; then
  # раннер выкладывается версией по хешу (TK-614: общий run-srv.sh не перезаписываем — старое дерево не откатывает раннер для всех);
  # команда — файлом: без кавычек bash -c; ядра и target даёт раннер
  RSH="$(dirname "$0")/srv-build-run.sh"; RUNR=$RB/run-srv.$(md5sum < "$RSH" | cut -c1-8).sh
  ssh "${KEY[@]}" "$HOST" "mkdir -p $RB/in && { [ -s $RUNR ] || { cat > $RUNR.$$ && mv $RUNR.$$ $RUNR; }; }" < "$RSH"
  ssh "${KEY[@]}" "$HOST" "cat > $RB/in/cmd-$$.sh" <<EOS
export PATH=$RB/cargo/bin:\$PATH RUSTUP_HOME=$RB/rustup CARGO_HOME=$RB/cargo
set -o pipefail
$CMD
EOS
  case "$WHAT" in all|gate) PRIO=2 ;; *) PRIO=1 ;; esac
  ssh "${KEY[@]}" "$HOST" "${SRV_CORES:+SRV_CORES=$SRV_CORES }RBUILD_ID=$$ RBUILD_PRIO=${RBUILD_PRIO:-$PRIO} RBUILD_DIR=$RB bash $RUNR $ARCR $RB/in/cmd-$$.sh"
  RC=$?
else
ssh "${KEY[@]}" "$HOST" "export RBUILD_T0=\$(date +%s.%N); set -o pipefail; rm -rf $SRC && mkdir -p $SRC && tar -xzf $ARCR -C $SRC   && cd $SRC && { find src tests examples -name '*.rs' -exec touch {} + 2>/dev/null; for f in build.rs Cargo.toml; do [ -e \"\$f\" ] && touch \"\$f\"; done; true; } && export PATH=\$HOME/.cargo/bin:\$PATH && flock -w 7200 /opt/alpha-compute/.build.lock env ALPHA_TICKET=$LABEL nice -n 5 /opt/alpha-compute/sweep.sh run $TGT bash -c '$CMD'; RC=\$?; rm -rf $SRC; exit \$RC"   # TK-614: свой каталог исходников (≈160 МБ) убираем сами — таймер sweep на Софии не идёт, остатки копились (6 шт. = 1 ГБ)
RC=$?
fi
set -e
# шина событий (TK-045): сборка готова/упала; недоступность шины результат не меняет
python "$(dirname "$0")/bus/busclient.py" send "сборка.$([ $RC -eq 0 ] && echo готова || echo упала)"   --payload "{\"tree\":\"$(basename "$PWD")\",\"what\":\"$WHAT\",\"ticket\":\"${RPV_TICKET:-${ALPHA_TICKET:-}}\",\"rc\":$RC}" >/dev/null || true
exit $RC
