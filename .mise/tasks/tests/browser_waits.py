"""Waits for the browser tests: wait for what a check needs, never for a fixed time.

`.mise/tasks/tests/fixed_waits.py` explains why.
"""

import time

# Generous, so a busy runner never fails a check that passes on a quiet computer.
TIMEOUT_SECONDS = 20


def generous_expect(expect):
    """Give each Playwright `expect` the generous time limit, in place of its 5 seconds."""
    expect.set_options(timeout=TIMEOUT_SECONDS * 1000)


def wait_until(page, check, what, timeout=TIMEOUT_SECONDS):
    """Wait until `check()` is true, letting Playwright handle events, such as a held request,
    between tries. Fail with `what` when it is still false after `timeout` seconds."""
    deadline = time.monotonic() + timeout
    while not check():
        if time.monotonic() > deadline:
            raise AssertionError(f'still waiting after {timeout} s: {what}')
        page.wait_for_timeout(20)
