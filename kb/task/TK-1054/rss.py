#!/usr/bin/env python3
"""rss.py <file> <cmd...>: run cmd, write the peak RSS of the child (kB) to <file>, exit with the child's code (no /usr/bin/time on srv)."""
import resource, subprocess, sys
rc = subprocess.call(sys.argv[2:])
open(sys.argv[1], "w").write(str(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss) + "\n")
sys.exit(rc)
