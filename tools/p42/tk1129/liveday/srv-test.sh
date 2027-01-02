#!/bin/bash
# Glue (TK-1129), on the PC: the head's sources (no kb, no docs) to srv, the two crates' tests and clippy there (srv-side.sh).
# usage: srv-test.sh
set -eu
W=/root/tk1129-liveday
S=(ssh -i "$HOME/.ssh/id_rsa" -o UserKnownHostsFile="$HOME/.ssh/known_hosts" root@5.231.25.224)
git archive HEAD -- . ':(exclude)kb' ':(exclude)docs' ':(exclude)data' | gzip |
  "${S[@]}" "rm -rf $W/head && mkdir -p $W/head && tar xzf - -C $W/head"
"${S[@]}" "bash $W/head/tools/p42/tk1129/liveday/srv-side.sh $W"
