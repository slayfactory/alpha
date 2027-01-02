#!/bin/bash
# Glue: TK-1125 new-day chain, a compared day onto the page «Бот» (TK-1129): the comparison linked into `cmp/`, the day's tick
# store put into the reader's `--store` (a trade's chart is then made from the store in seconds, not from the exchange's pages in
# minutes), the last two days' stores kept, the reader restarted; a reader that does not come up gets its unit back.
# usage (srv): page_link.sh <live|dry|tokyo> <day.sh's OUT> <date> <the day's run directory>
set -euo pipefail
. "$(dirname "$0")/days.sh"
P=${BOT_PAGE:-/root/bot-page}; U=${BOT_UNIT:-/etc/systemd/system/bot-page.service}
mkdir -p "$P/cmp/$1"; ln -sfn "$2" "$P/cmp/$1/$3"
echo "linked $P/cmp/$1/$3 -> $2"
old=$(sed -n 's/^ExecStart=.* --store \([^ ]*\).*/\1/p' "$U")
[ -n "$old" ] || { echo "STOP: no --store in $U"; exit 1; }
new=$(stores_line "$old" "$4/store")
[ "$old" != "$new" ] || { echo "stores as they were: $old"; exit 0; }
# a copy per change, named by its time: a failure puts back the unit as it was just now, a later hand edit included
back=$P/bot-page.service.pre-$3-$(date -u +%H%M%S.%N)
cp "$U" "$back"
sed -i "s| --store $old| --store $new|" "$U"
systemctl daemon-reload; systemctl restart bot-page; sleep 5
systemctl is-active -q bot-page || { cp "$back" "$U"; systemctl daemon-reload; systemctl restart bot-page; echo "STOP: the reader did not come up, unit back from $back"; exit 1; }
echo "stores: $new (before: $old, kept in $back)"
