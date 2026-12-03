#!/usr/bin/env python3
"""TK-845: run a command, print wall seconds and peak RSS of the process tree (ru_maxrss of children, KB) to stderr. Usage: peak.py <cmd> [args...]"""
import os, resource, subprocess, sys, time
t = time.time()
rc = subprocess.call(sys.argv[1:])
ru = resource.getrusage(resource.RUSAGE_CHILDREN)
sys.stderr.write(f"PEAK wall_s={time.time() - t:.1f} maxrss_mb={ru.ru_maxrss / 1024:.0f} user_s={ru.ru_utime:.0f} sys_s={ru.ru_stime:.0f} rc={rc}\n")
sys.exit(rc)
