#!/usr/bin/env python3
"""TK-1115 window profile: a poller started by prof_wrap.sh beside one engine process.
  prof_poll.py <log file> <out prefix> <pid> <cpu 1|0>
Writes <prefix>.clock (wall and monotonic seconds at start), <prefix>.logts.tsv (monotonic second at which each log line was seen, 20 ms resolution) and, with cpu=1,
<prefix>.cpu.tsv every 50 ms: monotonic second, process CPU jiffies (/proc/<pid>/stat utime+stime, dead threads included, 10 ms each), threads that used >= 3 of the last 5 jiffies, threads alive.
Stops when /proc/<pid> is gone. Cost: one stat per 20 ms and one pass over /proc/<pid>/task per 50 ms."""
import os, sys, time
log, pre, pid, cpu = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4] == '1'
m0 = time.monotonic()
open(pre + '.clock', 'w').write('%.6f %.6f\n' % (time.time(), m0))
lf = open(pre + '.logts.tsv', 'w'); cf = open(pre + '.cpu.tsv', 'w') if cpu else None
pos = 0; buf = b''; prev = {}; next_cpu = 0.0
def jif(tid):
    try:
        s = open(('/proc/%d/stat' % pid) if tid == 0 else ('/proc/%d/task/%d/stat' % (pid, tid)), 'rb').read()
        f = s[s.rindex(b')') + 2:].split()
        return int(f[11]) + int(f[12])
    except Exception:
        return None
while True:
    t = time.monotonic()
    try: sz = os.stat(log).st_size
    except OSError: sz = pos
    if sz > pos:
        with open(log, 'rb') as f: f.seek(pos); buf += f.read(sz - pos)
        pos = sz
        while b'\n' in buf:
            l, buf = buf.split(b'\n', 1); lf.write('%.4f\t%s\n' % (t, l.decode('utf-8', 'replace')[:400]))
    if cf and t >= next_cpu:
        next_cpu = t + 0.05; tot = busy = n = 0; cur = {}
        try: tids = [int(x) for x in os.listdir('/proc/%d/task' % pid)]
        except OSError: tids = []
        for tid in tids:
            j = jif(tid)
            if j is None: continue
            cur[tid] = j; tot += j; n += 1
            if j - prev.get(tid, j) >= 3: busy += 1
        tot = jif(0) or tot   # the process total (utime+stime) keeps the time of the threads that already ended; the task list does not
        prev = cur; cf.write('%.4f\t%d\t%d\t%d\n' % (t, tot, busy, n))
    if not os.path.exists('/proc/%d' % pid): break
    time.sleep(0.02)
lf.write('%.4f\tPOLL-END\n' % time.monotonic()); lf.close()
if cf: cf.close()
