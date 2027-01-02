"""Tests of mod_keys.py: which Control presses it reports and which it lets pass."""

import unittest

from mod_keys import scan

PLAYWRIGHT = 'from playwright.sync_api import sync_playwright\n'


def found(name, text):
    return [finding.line for finding in scan(name, text)]


class ReportsAControlPress(unittest.TestCase):
    def test_keyboard_press(self):
        self.assertEqual(found('t.py', PLAYWRIGHT + "page.keyboard.press('Control+Shift+P')\n"), [2])

    def test_locator_press(self):
        self.assertEqual(found('t.py', PLAYWRIGHT + 'field.press("Control+Shift+a")\n'), [2])

    def test_javascript(self):
        self.assertEqual(found('t.mjs', "import { chromium } from 'playwright';\nawait page.keyboard.down('Control+k');\n"), [2])


    def test_a_task_without_a_suffix(self):
        self.assertEqual(found('browser-test', "#!/usr/bin/env bash\nuv run --with playwright python - <<'PY'\npage.keyboard.press('Control+o')\n"), [3])


class LetsAPressPass(unittest.TestCase):
    def test_control_or_meta(self):
        self.assertEqual(found('t.py', PLAYWRIGHT + "page.keyboard.press('ControlOrMeta+Shift+P')\n"), [])

    def test_marked_on_its_line(self):
        self.assertEqual(found('t.py', PLAYWRIGHT + "page.keyboard.press('Control+n')  # control-key: Ctrl+N on a Mac too\n"), [])

    def test_marked_above(self):
        text = PLAYWRIGHT + '# control-key: Ctrl+N and Ctrl+P pick a row\n# on every platform.\npage.keyboard.press("Control+n")\n'
        self.assertEqual(found('t.py', text), [])

    def test_a_file_without_playwright(self):
        self.assertEqual(found('t.py', "keys.press('Control+Shift+P')\n"), [])

    def test_in_a_comment(self):
        self.assertEqual(found('t.py', PLAYWRIGHT + "# page.keyboard.press('Control+Shift+P')\n"), [])


if __name__ == '__main__':
    unittest.main()
