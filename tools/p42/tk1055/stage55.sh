#!/bin/bash
# TK-1055: the class-B move to the Storage Box (В-298, unit tk1035-move2) deleted /data/tk947, /data/tk897 and is moving /data/tk904, /data/tk957, /data/tk1024, /data/p42-tk695, /data/p42-tk686, /data/p42-past06, /data/p42-tk790
# while the window roots of windows.sh still point there. This script builds a self-contained root /data/tk1055/r (copies and restores from /box/srv-cold, nothing deleted anywhere) and the window table windows55.sh over it.
#   copies (local):  tk957code (windows.sh), tk1024code (lib.py), tk904w (y windows), p42-tk695, p42-tk686, p42-past06, syms-wc.txt
#   restores (box):  tk947w (m01-m06 trees), tk897/fix-wa|wb|wc, tk985code-s1b-a3 (ev_tape.py)   = `rclone copy --links box:srv-cold/<dir> ...` (stage2.sh)
# then: relink.py rewrites the symlinks that point into the moved dirs; this script writes windows55.sh.
set -euo pipefail
R=/data/tk1055/r
sed -e "s#/data/tk904/w#$R/tk904w#g" -e "s#/data/tk897/#$R/tk897/#g" -e "s#/data/p42-tk790/syms-wc.txt#$R/syms-wc.txt#g" -e "s#/data/tk947/w#$R/tk947w#g" $R/tk957code/windows.sh > $R/windows55.sh
grep -c "$R" $R/windows55.sh
