# usage: bash waiter.sh <mode: 0 | 1 = also wake when tk968-q and tk968-qk are both inactive | 2 = also wake when tk956-fitm stops>
W=$1
until grep -q "step 1 models done\|FAIL" /data/tk956/pipe.log || ! systemctl is-active -q tk956-pipe || ! systemctl is-active -q tk956-ext2 \
  || [ "$(awk '/^anon /{print $2}' /sys/fs/cgroup/system.slice/tk956-ext2.service/memory.stat 2>/dev/null || echo 0)" -gt 25000000000 ] \
  || { [ "$W" = 1 ] && ! systemctl is-active -q tk968-q && ! systemctl is-active -q tk968-qk; } \
  || { [ "$W" = 2 ] && ! systemctl is-active -q tk956-fitm; }; do sleep 60; done
date -u +%T; grep "step 1 models done\|FAIL" /data/tk956/pipe.log | tail -2
echo "pipe $(systemctl is-active tk956-pipe) ext2 $(systemctl is-active tk956-ext2) fitm $(systemctl is-active tk956-fitm) q $(systemctl is-active tk968-q) qk $(systemctl is-active tk968-qk)"
echo "ext2 anon $(awk '/^anon /{print $2}' /sys/fs/cgroup/system.slice/tk956-ext2.service/memory.stat 2>/dev/null) done $(grep -c . /data/tk956/setstore/meta.jsonl)"; ls /data/tk956/model | grep -c model-w2; ls /data/tk956/model/months 2>/dev/null | tr "\n" " "
