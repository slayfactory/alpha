#!/usr/bin/env bash
# TK-760: выкладка блоков «Эквити» (data/equity/blocks, eq_block.py) на живую :8090 — только шаблон страницы tk593_template.html (пересборка index.html tk593_page.py, данные не пересчитываются);
# trades.js / funnel.* / сервер страницы не трогает. Шаблон: TEMPLATE=<файл> (по умолчанию tools/p42/tk593_template.html).
#   bash tools/p42/tk760_publish.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../_ssh.sh"
cd "$(dirname "$0")"
KEY=("${SSH_ID[@]}" -o ConnectTimeout=15 -o BatchMode=yes)
HOST=root@5.231.25.224
ROOT=/data/pages/ml; SRCD=/data/pages/_src; PORT=8090
TPL=${TEMPLATE:-tk593_template.html}
ssh "${KEY[@]}" "$HOST" "cp -f $SRCD/tk593_template.html $SRCD/tk593_template.html.pre-tk760 2>/dev/null; mkdir -p $ROOT/data/equity/blocks; [ -s $ROOT/data/equity/blocks/index.json ] || echo '{\"blocks\":[]}' > $ROOT/data/equity/blocks/index.json"
tr -d '\r' < "$TPL" | ssh "${KEY[@]}" "$HOST" "cat > $SRCD/tk593_template.html && /opt/venv/bin/python $SRCD/tk593_page.py $SRCD/tk593_template.html $ROOT"
for u in "" data/equity/blocks/index.json; do
  curl -s -o /dev/null -w "$u %{http_code} %{size_download} байт\n" "http://5.231.25.224:$PORT/$u"
done
echo "страница: http://5.231.25.224:$PORT/#equity"
