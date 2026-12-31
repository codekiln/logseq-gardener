"""Find a Rust test assert that compares elapsed time with a bound.

An assert such as `assert!(started.elapsed().as_secs() < 2)` passes on a quiet computer and
fails at random on a busy one, such as a shared CI runner. Assert what the code guarantees
instead, such as the error it returns or the steps it counted, and keep speed checks in the
benchmarks under `mise run`.

An assert directly in a loop's body is the time limit of a wait for a condition, so it passes.
A bound that is itself the behavior under test, such as a timeout that must stop a process
long before the process would end, carries a comment that starts with `clock-bound:` and says
why the margin holds, on the assert's line or in the comment lines just above it.
"""

from __future__ import annotations

import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

MARK = 'clock-bound:'
ASSERT = re.compile(r'^\s*(debug_)?assert\w*!\s*\(')
# `Instant::now() < deadline` ends a wait for a condition, so only `elapsed()` counts.
CLOCK = re.compile(r'\.elapsed\(\)')
STRINGS = re.compile(r'r(#*)".*?"\1|"(\\.|[^"\\])*"')
# Benchmarks and timing examples report times; they assert nothing about them.
SKIP = ('/examples/', '/benches/')


@dataclass
class Finding:
    path: str
    line: int
    text: str

    def __str__(self) -> str:
        return f'{self.path}:{self.line}: an assert compares elapsed time with a bound: {self.text.strip()}'


def marked(lines: list[str], at: int) -> bool:
    if MARK in lines[at]:
        return True
    above = at - 1
    while above >= 0 and lines[above].strip().startswith('//'):
        if MARK in lines[above]:
            return True
        above -= 1
    return False


# A `for` loop usually walks test cases, so only `loop` and `while` count as waits.
LOOP = re.compile(r'^(loop\b|while\b|let\s+\w+\s*=\s*loop\b)')


def in_a_loop(lines: list[str], at: int) -> bool:
    """Whether the assert on line `at` sits directly in a loop's body, where it ends a wait."""
    depth = len(lines[at]) - len(lines[at].lstrip())
    for line in reversed(lines[:at]):
        stripped = line.strip()
        if stripped and len(line) - len(line.lstrip()) < depth:
            return bool(LOOP.match(stripped))
    return False


def condition(lines: list[str], at: int) -> str:
    """What the assert that starts on line `at` checks, leaving out its message."""
    depth = 0
    out = []
    for line in lines[at:]:
        code = STRINGS.sub('""', line).split('//', 1)[0]
        for char in code:
            if char in '([{':
                depth += 1
            elif char in ')]}':
                depth -= 1
                if depth == 0:
                    return ''.join(out)
            elif char == ',' and depth == 1 and not ''.join(out).lstrip().startswith(('assert_eq', 'assert_ne')):
                return ''.join(out)
            out.append(char)
        out.append(' ')
    return ''.join(out)


def scan(path: str, text: str) -> list[Finding]:
    if not path.endswith('.rs') or any(part in f'/{path}' for part in SKIP):
        return []
    lines = text.split('\n')
    findings = []
    for at, line in enumerate(lines):
        if not ASSERT.match(line):
            continue
        if CLOCK.search(condition(lines, at)) and not marked(lines, at) and not in_a_loop(lines, at):
            findings.append(Finding(path, at + 1, line))
    return findings


def tracked_files(root: Path) -> list[str]:
    listed = subprocess.run(['git', 'ls-files', '*.rs'], cwd=root, check=True, capture_output=True, text=True)
    return listed.stdout.splitlines()


def main(argv: list[str]) -> int:
    root = Path(subprocess.run(['git', 'rev-parse', '--show-toplevel'], check=True, capture_output=True,
                               text=True).stdout.strip())
    findings = []
    for name in argv or tracked_files(root):
        path = root / name
        if path.is_file():
            findings.extend(scan(name, path.read_text()))
    for finding in findings:
        print(finding)
    if findings:
        print(f'\nerror: assert what the code guarantees instead of how long it took, or mark a bound that '
              f'is the behavior under test with a `{MARK} <reason>` comment. See .mise/tasks/tests/clock_asserts.py.',
              file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
