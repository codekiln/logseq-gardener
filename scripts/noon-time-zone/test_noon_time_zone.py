"""Tests for noon-time-zone, which keeps a Neovim check on one date for its whole run."""

import datetime
import pathlib
import subprocess
import unittest
from zoneinfo import ZoneInfo

SCRIPT = pathlib.Path(__file__).with_name("noon-time-zone")
# 2026-12-29 23:59:59 UTC, a second before the UTC date changes.
BEFORE_MIDNIGHT = 1_798_588_799


def zone_at(moment=None):
    args = [str(SCRIPT)] if moment is None else [str(SCRIPT), "--at", str(moment)]
    return subprocess.run(args, check=True, capture_output=True, text=True).stdout.strip()


def local(moment, zone):
    return datetime.datetime.fromtimestamp(moment, ZoneInfo(zone))


class NoonTimeZoneTest(unittest.TestCase):
    def test_a_check_that_starts_just_before_midnight_keeps_its_date(self):
        zone = zone_at(BEFORE_MIDNIGHT)
        start = local(BEFORE_MIDNIGHT, zone)
        self.assertEqual(start.hour, 12)
        # A check that runs for the next ten hours still sees the date it started on.
        self.assertEqual(local(BEFORE_MIDNIGHT + 10 * 3600, zone).date(), start.date())

    def test_every_hour_of_the_utc_day_is_noon_somewhere(self):
        for hour in range(24):
            moment = BEFORE_MIDNIGHT + 1 + hour * 3600 + 1800
            with self.subTest(utc_hour=hour):
                self.assertEqual(local(moment, zone_at(moment)).hour, 12)

    def test_now(self):
        zone = zone_at()
        # The UTC hour may change between the two readings of the clock.
        self.assertIn(local(datetime.datetime.now().timestamp(), zone).hour, (12, 13))


if __name__ == "__main__":
    unittest.main()
