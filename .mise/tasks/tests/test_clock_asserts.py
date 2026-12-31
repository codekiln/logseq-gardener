"""Tests of clock_asserts.py: which asserts it reports and which it lets pass."""

import unittest

from clock_asserts import scan


def found(name, text):
    return [finding.line for finding in scan(name, text)]


class ReportsAClockAssert(unittest.TestCase):
    def test_one_line(self):
        self.assertEqual(found('t.rs', 'fn t() {\n    assert!(started.elapsed().as_secs() < 2);\n}\n'), [2])

    def test_across_lines(self):
        text = 'fn t() {\n    assert!(\n        started.elapsed() < LIMIT,\n        "slow"\n    );\n}\n'
        self.assertEqual(found('t.rs', text), [2])

    def test_assert_eq(self):
        self.assertEqual(found('t.rs', 'assert_eq!(started.elapsed().as_secs(), 0);\n'), [1])


class LetsOtherCodePass(unittest.TestCase):
    def test_a_marked_bound(self):
        text = '// clock-bound: the process would run for a minute.\nassert!(started.elapsed() < D);\n'
        self.assertEqual(found('t.rs', text), [])

    def test_a_mark_above_other_comment_lines(self):
        text = '// clock-bound: waiting takes ten seconds,\n// so five tells them apart.\nassert!(started.elapsed() < D);\n'
        self.assertEqual(found('t.rs', text), [])

    def test_an_assert_on_steps(self):
        self.assertEqual(found('t.rs', 'assert!(meter.steps() > LIMIT);\n'), [])

    def test_elapsed_outside_an_assert(self):
        self.assertEqual(found('t.rs', 'if started.elapsed() >= timeout {\n    kill();\n}\n'), [])

    def test_an_example(self):
        self.assertEqual(found('crates/x/examples/bench.rs', 'assert!(started.elapsed() < D);\n'), [])

    def test_the_time_limit_of_a_polling_loop(self):
        text = 'while busy() {\n    assert!(started.elapsed() < D, "stuck");\n    sleep(P);\n}\n'
        self.assertEqual(found('t.rs', text), [])

    def test_the_time_limit_of_a_loop_that_gives_a_value(self):
        text = 'let status = loop {\n    assert!(\n        started.elapsed() < D\n    );\n};\n'
        self.assertEqual(found('t.rs', text), [])

    def test_an_assert_in_an_if(self):
        text = 'if done {\n    assert!(started.elapsed() < D);\n}\n'
        self.assertEqual(found('t.rs', text), [2])

    def test_a_for_loop_over_cases(self):
        text = 'for case in CASES {\n    run(case);\n    assert!(started.elapsed() < D);\n}\n'
        self.assertEqual(found('t.rs', text), [3])

    def test_elapsed_only_in_the_message(self):
        self.assertEqual(found('t.rs', 'assert!(ok, "{:?}", started.elapsed());\n'), [])

    def test_a_deadline_for_a_wait(self):
        self.assertEqual(found('t.rs', 'assert!(Instant::now() < deadline, "timed out");\n'), [])

    def test_parentheses_in_a_string_end_no_statement_early(self):
        text = 'assert!(home.contains("<a href=\\"(x\\">"));\nlet t = started.elapsed();\n'
        self.assertEqual(found('t.rs', text), [])

    def test_an_assert_after_a_clock_read(self):
        text = 'assert!(ok);\nlet t = started.elapsed();\n'
        self.assertEqual(found('t.rs', text), [])


if __name__ == '__main__':
    unittest.main()
