#!/bin/bash
# Glue (TK-1129), on srv: `/stage-bot/` = the live page as it is, with the new `bot.html` and the head link «Бот» in index.html
# (the one line that differs; everything else is the live files by symlink). `publish` = the same two files become live (after
# the verifier's PUBLISH only); the way back is `publish`'s copies. usage: stage.sh <dir with bot.html> [publish|back]
set -euo pipefail
P=/data/pages/ml
S=$1
OLD='<a id="n-equity" href="#equity">Эквити</a></nav>'
NEW='<a id="n-equity" href="#equity">Эквити</a><a href="bot.html">Бот</a></nav>'
if [ "${2:-}" = back ]; then
  cp -p "$P/index.html.pre-tk1129" "$P/index.html"
  cp -p "$P/bot.html.pre-tk1129" "$P/bot.html"
  echo BACK
  exit 0
fi
T=$P/stage-bot
rm -rf "${T:?}"
mkdir -p "$T"
for f in "$P"/*; do
  n=${f##*/}
  case $n in index.html | bot.html | stage*) ;; *) ln -s "$f" "$T/$n" ;; esac
done
cp "$S/bot.html" "$T/bot.html"
# a reader beside the live one (`data/bot-run-stage`) feeds the staged page
if [ -d "$P/data/bot-run-stage" ] && [ "${2:-}" != publish ]; then
  rm "$T/data"
  mkdir "$T/data"
  for f in "$P/data"/*; do
    [ "${f##*/}" = bot-run ] || ln -s "$f" "$T/data/${f##*/}"
  done
  ln -s "$P/data/bot-run-stage" "$T/data/bot-run"
fi
if grep -qF 'href="bot.html"' "$P/index.html"; then
  cp "$P/index.html" "$T/index.html"
else
  [ "$(grep -cF "$OLD" "$P/index.html")" = 1 ] || { echo "STOP: the head of index.html is not as expected"; exit 1; }
  sed "s|$OLD|$NEW|" "$P/index.html" >"$T/index.html"
fi
echo "lines of index.html that differ from the live one: $(diff "$P/index.html" "$T/index.html" | grep -c '^>' || true)"
if [ "${2:-}" = publish ]; then
  [ -e "$P/index.html.pre-tk1129" ] || cp -p "$P/index.html" "$P/index.html.pre-tk1129"
  [ -e "$P/bot.html.pre-tk1129" ] || cp -p "$P/bot.html" "$P/bot.html.pre-tk1129"
  for n in bot.html index.html; do
    cp "$T/$n" "$P/.$n.new"
    mv "$P/.$n.new" "$P/$n"
  done
  echo PUBLISHED
else
  echo "staged: http://5.231.25.224:8090/stage-bot/bot.html"
fi
