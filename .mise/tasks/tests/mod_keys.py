"""Find a browser test that presses Control where the page listens for Mod.

The live view and the site read Mod as Command on macOS and Control elsewhere, as Logseq does.
A Playwright test that presses `Control+Shift+P` opens the palette on Linux, where CI runs, and
does nothing on a Mac, so the test passes in CI and fails on a developer's Mac. Press
`ControlOrMeta+…` instead: Playwright turns it into Command on macOS and Control elsewhere.

A key that is Control on every platform, such as `Control+n` in a list, carries a comment that
starts with `control-key:` and says why, on the press's line or in the comment lines just above it.
"""

from __future__ import annotations

import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

MARK = 'control-key:'
# A press, down or up of a key chord that starts with Control, in Python or JavaScript.
PRESS = re.compile(r'''\b(press|down|up|type)\(\s*(['"])Control\+''')
SUFFIXES = {'.py': '#', '.js': '//', '.cjs': '//', '.mjs': '//'}
ROOTS = ('tests/', '.mise/tasks/', 'experiments/')
# This check's own tests hold the presses it reports, as text.
OWN_TESTS = '.mise/tasks/tests/test_mod_keys.py'


@dataclass
class Finding:
    path: str
    line: int
    code: str

    def __str__(self) -> str:
        return f'{self.path}:{self.line}: presses Control where the page may listen for Mod: {self.code.strip()}'


def marked(lines: list[str], at: int, comment: str) -> bool:
    if MARK in lines[at]:
        return True
    above = at - 1
    while above >= 0 and lines[above].strip().startswith(comment):
        if MARK in lines[above]:
            return True
        above -= 1
    return False


def scan(path: str, text: str) -> list[Finding]:
    # A task file without a suffix, such as a shell script that runs Python from a heredoc, uses `#`.
    comment = SUFFIXES.get(Path(path).suffix, '#' if Path(path).suffix == '' and text.startswith('#!') else None)
    if comment is None or 'playwright' not in text:
        return []
    lines = text.split('\n')
    return [Finding(path, at + 1, line) for at, line in enumerate(lines)
            if PRESS.search(line.split(comment, 1)[0]) and not marked(lines, at, comment)]


def tracked_files(root: Path) -> list[str]:
    listed = subprocess.run(['git', 'ls-files'], cwd=root, check=True, capture_output=True, text=True)
    return [name for name in listed.stdout.splitlines() if name.startswith(ROOTS) and name != OWN_TESTS]


def main(argv: list[str]) -> int:
    root = Path(subprocess.run(['git', 'rev-parse', '--show-toplevel'], check=True, capture_output=True,
                               text=True).stdout.strip())
    findings = []
    for name in argv or tracked_files(root):
        path = root / name
        if not path.is_file():
            continue
        try:
            text = path.read_text()
        except UnicodeDecodeError:
            continue
        findings.extend(scan(name, text))
    for finding in findings:
        print(finding)
    if findings:
        print(f'\nerror: press `ControlOrMeta+…` for a Mod key, so the test runs on macOS too, or mark a key '
              f'that is Control on every platform with a `{MARK} <reason>` comment. See .mise/tasks/tests/mod_keys.py.',
              file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
