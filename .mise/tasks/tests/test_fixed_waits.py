"""Tests of fixed_waits.py: which sleeps it reports and which it lets pass."""

import unittest

from fixed_waits import scan


def found(name, text):
    return [finding.line for finding in scan(name, text)]


class ReportsASleepBeforeACheck(unittest.TestCase):
    def test_rust(self):
        self.assertEqual(found('t.rs', 'fn t() {\n    std::thread::sleep(D);\n    assert!(ok());\n}\n'), [2])

    def test_rust_with_a_gathered_value(self):
        text = 'fn t() {\n    thread::sleep(D);\n    let lines = fixture\n        .lines();\n    assert_eq!(lines, 1);\n}\n'
        self.assertEqual(found('t.rs', text), [2])

    def test_lua(self):
        self.assertEqual(found('t.lua', 'vim.wait(500)\nif x then\n  fail("x")\nend\n'), [1])

    def test_python(self):
        self.assertEqual(found('t.py', 'page.wait_for_timeout(100)\nassert held\n'), [1])

    def test_javascript(self):
        self.assertEqual(found('t.cjs', 'await new Promise((r) => setTimeout(r, 100));\nassert.equal(a, 1);\n'), [1])

    def test_shell_at_the_end_of_a_line(self):
        self.assertEqual(found('t.sh', 'send x; sleep 0.5\n[ "$(state)" = 1 ] || fail "x"\n'), [1])

    def test_shell_with_a_check_that_fails_after_it(self):
        self.assertEqual(found('t.sh', 'send z c; sleep 1\nexpr_true x || fail "zc"\n'), [1])

    def test_rust_sleep_imported_by_name(self):
        self.assertEqual(found('t.rs', 'fn t() {\n    sleep(Duration::from_millis(5));\n    assert!(ok());\n}\n'), [2])

    def test_rust_async_sleep(self):
        self.assertEqual(found('t.rs', 'async fn t() {\n    tokio::time::sleep(D).await;\n    assert!(ok());\n}\n'), [2])

    def test_python_if_that_raises(self):
        self.assertEqual(found('t.py', 'time.sleep(1)\nif x:\n    raise AssertionError(x)\n'), [1])

    def test_a_shebang_names_the_language(self):
        self.assertEqual(found('task', '#!/usr/bin/env bash\nsleep 1\ngrep -q x f || fail "x"\n'), [2])


class LetsOtherSleepsPass(unittest.TestCase):
    def test_a_sleep_that_ends_a_polling_loop(self):
        text = 'loop {\n    if ready() {\n        break;\n    }\n    std::thread::sleep(D);\n}\nassert!(ok());\n'
        self.assertEqual(found('t.rs', text), [])

    def test_a_shell_polling_loop(self):
        text = 'for _ in 1 2 3; do\n  check && break\n  sleep 0.2\ndone\n[ ok ] || fail "x"\n'
        self.assertEqual(found('t.sh', text), [])

    def test_a_sleep_before_an_action(self):
        self.assertEqual(found('t.sh', 'sleep 1\ntype_text x\n[ ok ] || fail "x"\n'), [])

    def test_a_wait_for_a_condition(self):
        self.assertEqual(found('t.lua', 'vim.wait(5000, function() return ok end)\nif x then fail("x") end\n'), [])

    def test_a_marked_wait(self):
        text = '# fixed-wait: checks that nothing is stored.\npage.wait_for_timeout(500)\nassert nothing()\n'
        self.assertEqual(found('t.py', text), [])

    def test_a_mark_above_other_comment_lines(self):
        text = '-- fixed-wait: checks that no window opens,\n-- and nothing says none will.\npause(200)\nif x then fail("x") end\n'
        self.assertEqual(found('t.lua', text), [])

    def test_an_if_that_does_not_fail(self):
        self.assertEqual(found('t.lua', 'vim.wait(50)\nif x then\n  y()\nend\n'), [])


if __name__ == '__main__':
    unittest.main()
