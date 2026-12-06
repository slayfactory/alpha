#!/bin/bash
# TK-902: move one cold /data/<name> dir to the Storage Box (box:srv-cold/<name> = /box/srv-cold/<name>),
# verify, then delete the srv copy. No symlink is left behind (an srv cleanup must never reach box data
# through a link); the move is recorded in /data/srv-cold-MOVED.tsv.
# usage (srv, root): move_cold.sh NAME CUTOFF   (CUTOFF e.g. 2026-12-04: abort if anything was written since;
#   srv / is mounted noatime, so reads leave no trace — readers are excluded by the reference scan, link_scan.py)
# Output: one line per dir to stdout: NAME status files bytes symlinks dirs secs
set -u
N=$1; CUT=$2; D=/data/$N; T=srv-cold/$N; t0=$(date +%s)
say() { echo -e "$N\t$*\t$(( $(date +%s)-t0 ))s"; }
[ -d "$D" ] && [ ! -L "$D" ] || { say "SKIP not-a-dir"; exit 0; }
hit=$(find "$D" -xdev ! -type d -newermt "$CUT" -print -quit 2>/dev/null)   # dirs excluded: a cleanup deleting inside bumps dir mtime
[ -z "$hit" ] || { say "SKIP written-since-$CUT $hit"; exit 0; }
if ls -l /proc/[0-9]*/cwd /proc/[0-9]*/fd/ 2>/dev/null | grep -q -- "-> $D\(/\|$\)"; then say "SKIP open-by-process"; exit 0; fi
# local inventory: files, bytes, symlinks, dirs (excluding the top dir)
read lf lb ll ld < <(find "$D" -mindepth 1 -xdev -printf '%y %s\n' | awk '{if($1=="f"){f++;b+=$2} else if($1=="l"){l++} else if($1=="d"){d++}} END{print f+0, b+0, l+0, d+0}')
rsync -a -H --mkpath "$D/" "box:$T/" 2>/tmp/tk902-mv-$N.err || { say "FAIL rsync $(tail -1 /tmp/tk902-mv-$N.err)"; exit 1; }
# verify 1: rsync dry-run (size + mtime + type of every entry) must report nothing to do
diff=$(rsync -a -H --dry-run -i "$D/" "box:$T/" | wc -l)
# verify 2: box-side listing — count + bytes by type
read rf rb rl rd < <(rsync -r --list-only "box:$T/" | awk '{t=substr($1,1,1); s=$2; gsub(",","",s); if($NF=="."){next} if(t=="-"){f++;b+=s} else if(t=="l"){l++} else if(t=="d"){d++}} END{print f+0, b+0, l+0, d+0}')
if [ "$diff" = 0 ] && [ "$lf $lb $ll $ld" = "$rf $rb $rl $rd" ]; then
  rm -rf --one-file-system "$D" && printf '%s\t/box/srv-cold/%s\t%s\t%s\t%s\n' "$N" "$N" "$lf" "$lb" "$(date -u +%FT%TZ)" >> /data/srv-cold-MOVED.tsv
  say "MOVED files=$lf bytes=$lb links=$ll dirs=$ld"
else
  say "FAIL verify diff=$diff local=$lf/$lb/$ll/$ld box=$rf/$rb/$rl/$rd (srv copy kept)"
fi
