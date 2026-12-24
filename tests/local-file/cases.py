"""Shared assertions. The worker path comes only from the runner."""
import os
import unittest

from worker import Worker

WORKER = os.environ["LOCAL_PAGE_WORKER"]


class Case(unittest.TestCase):
    def start(self, **options):
        return Worker(WORKER, **options)

    def frame(self, source, **view):
        with self.start() as worker:
            return worker.open(source, **view)

    def same(self, reply, source):
        # Both frames use the pinned fonts, so exact equality is the test.
        # Never print pixels or page text on a mismatch.
        self.assertTrue(reply.pixels == self.frame(source).pixels, "frames differ")
