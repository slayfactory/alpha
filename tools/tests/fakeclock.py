"""TK-1093: a clock the test owns. A wall-clock bound («this call returns in under 2 s») fails on a loaded machine and lost a 27-min landing; the same
property is a COUNT: how many simulated seconds the code waited, how many sleeps, how many polls. `time.sleep` moves the clock, `time.time` reads it
(plus 1 microsecond per read, so a loop that never sleeps still ends). The patch is on the `time` module itself, so every module that calls `time.time()` /
`time.sleep()` inside the `with` sees it; keep the block short. Shared by test_child_limit.py and test_subagent_start.py."""
import contextlib
import time
from unittest import mock


class FakeClock:
    def __init__(self):
        self.t0 = self.now = time.time()
        self.sleeps = []

    def time(self):
        self.now += 1e-6
        return self.now

    def sleep(self, secs):
        self.sleeps.append(secs)
        self.now += secs

    @property
    def waited(self):
        """simulated seconds since the clock was made"""
        return self.now - self.t0

    @contextlib.contextmanager
    def patched(self):
        with mock.patch.object(time, "time", self.time), mock.patch.object(time, "sleep", self.sleep):
            yield self
