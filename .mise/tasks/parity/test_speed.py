"""Tests for .mise/tasks/parity/speed.py, the shared rules for time budgets."""
import random
import unittest

import speed


class PairedRoundsTest(unittest.TestCase):
    def test_a_slow_runner_slows_both_builds_and_leaves_the_ratio(self):
        # The same two builds on a runner 45% slower, as in issue #1914.
        fast = speed.median_ratio([4.0, 4.1, 4.0], [4.4, 4.5, 4.4])
        slow = speed.median_ratio([5.8, 5.9, 5.8], [6.4, 6.5, 6.4])
        self.assertAlmostEqual(fast, slow, places=2)

    def test_a_slow_moment_in_one_round_barely_moves_the_median_difference(self):
        self.assertAlmostEqual(speed.median_difference([20.0, 26.0, 20.1], [20.2, 26.3, 20.3]), 0.2)

    def test_rounds_interleave_the_commands(self):
        order = []
        result = speed.interleaved({'a': 'A', 'b': 'B'}, 2, lambda command: order.append(command) or len(order))
        self.assertEqual(order, ['A', 'B', 'A', 'B'])
        self.assertEqual(result, {'a': [1, 3], 'b': [2, 4]})


class ConfirmTest(unittest.TestCase):
    def check(self, measurements):
        calls = []

        def measure(keys):
            calls.append(keys)
            return measurements[len(calls) - 1]

        def judge(value):
            return {'build': f'{value} over 10'} if value > 10 else {}
        _, failures = speed.confirm(measure, judge, log=lambda _: None)
        return failures, calls

    def test_within_budget_measures_once(self):
        self.assertEqual(self.check([9]), ({}, [None]))

    def test_a_random_miss_passes_when_the_second_measurement_is_within_budget(self):
        self.assertEqual(self.check([11, 9]), ({}, [None, {'build'}]))

    def test_a_real_slowdown_misses_both_times_and_fails(self):
        self.assertEqual(self.check([12, 12]), ({'build': '12 over 10'}, [None, {'build'}]))

    def test_the_second_measurement_fails_only_what_missed_the_first(self):
        measurements = iter([{'a': 'a over'}, {'a': 'a over', 'b': 'b over'}])
        _, failures = speed.confirm(lambda _: next(measurements), lambda value: value, log=lambda _: None)
        self.assertEqual(failures, {'a': 'a over'})

    def test_noise_that_misses_one_time_in_twenty_rarely_fails(self):
        # Each measurement misses with probability 1/20; a real slowdown always misses.
        rng = random.Random(1914)
        failed = sum(bool(speed.confirm(lambda _: rng.random() < 0.05, lambda miss: {'x': 'miss'} if miss else {},
                                        log=lambda _: None)[1]) for _ in range(2000))
        self.assertLess(failed, 2000 * 0.01)
        self.assertTrue(speed.confirm(lambda _: True, lambda miss: {'x': 'miss'} if miss else {}, log=lambda _: None)[1])


if __name__ == '__main__':
    unittest.main()
