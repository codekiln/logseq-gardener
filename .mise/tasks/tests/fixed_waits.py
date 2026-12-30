"""Find a fixed sleep that a test check follows.

A test that sleeps for a fixed time and then checks passes on a quiet computer and fails at
random on a busy one. Wait for the condition the check needs instead, with a generous time
limit. A sleep that ends a polling loop is a wait for a condition, so it passes.

A fixed wait that is truly needed carries a comment that starts with `fixed-wait:` and says
why, on the sleep's line or in the comment lines just above it. A check that nothing happens,
such as no second render, is the usual reason: there is no event to wait for.
"""

from __future__ import annotations

import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

MARK = 'fixed-wait:'

SLEEPS = {
    'rust': [r'thread::sleep\(', r'time::sleep\(', r'(^|[^\w:])sleep\(\s*(std::time::)?Duration'],
    'lua': [
        r'\bvim\.wait\(\s*[\w.]+\s*\)',
        r'\bvim\.wait\(\s*[\w.]+\s*,\s*function\s*\(\)\s*return\s+false\s+end\s*\)',
        r'\b(vim\.uv|vim\.loop|uv)\.sleep\(',
        r'\bvim\.cmd\.sleep\b',
        r'\bvim\.cmd\(\s*["\'](\d+m?)?sleep',
        r'^\s*(pause|sleep)\(\s*[\w.]+\s*\)\s*$',
    ],
    'python': [r'\bwait_for_timeout\(', r'\btime\.sleep\('],
    'js': [
        r'\bwaitForTimeout\(',
        r'setTimeout\(\s*\w+\s*,\s*[\w.]+\s*\)\s*\)',
        r'\bawait\s+(sleep|delay|pause)\(',
    ],
    'shell': [r'(^|;|&&)\s*sleep\s+[\d.]+\s*$'],
}

CHECKS = {
    'rust': [r'^(assert\w*!|panic!|debug_assert\w*!)'],
    'lua': [r'^(assert|expect\w*|eq|same|check\w*)\s*\(', r'^if\b'],
    'python': [r'^assert\b', r'^expect\(', r'^self\.assert\w*\(', r'^if\b'],
    'js': [r'^(assert(\.\w+)*|expect|t\.\w+)\s*\(', r'^if\b'],
    'shell': [r'^\[\[?\s', r'^test\s', r'^fail\b', r'^if\b', r'^grep\s+-\w*q', r'^(cmp|diff)\s', r'\|\|\s*fail\b'],
}

# Statements that only gather what the check reads, so the sleep still comes before the check.
GATHER = {
    'rust': r'^let\b',
    'lua': r'^local\b',
    'python': r'^[\w.]+(\s*,\s*[\w.]+)*\s*=[^=]',
    'js': r'^(const|let|var)\b',
    'shell': r'^(local\s+)?\w+=',
}

COMMENT = {'rust': '//', 'lua': '--', 'python': '#', 'js': '//', 'shell': '#'}
CLOSERS = re.compile(r'^(}|end\b|done\b|fi\b|\)|]|else\b|elif\b|elseif\b|except\b|finally\b)')
SUFFIXES = {'.rs': 'rust', '.lua': 'lua', '.py': 'python', '.js': 'js', '.cjs': 'js', '.mjs': 'js',
            '.sh': 'shell', '.bash': 'shell'}
# Where tests live. Source files outside these hold test modules too, so `.rs` files are read
# everywhere.
ROOTS = ('tests/', '.mise/tasks/', 'experiments/', 'crates/', 'src/')


@dataclass
class Finding:
    path: str
    line: int
    sleep: str
    check: str

    def __str__(self) -> str:
        return f'{self.path}:{self.line}: a fixed wait comes before a check: {self.sleep.strip()} -> {self.check.strip()}'


def language(path: Path, text: str) -> str | None:
    found = SUFFIXES.get(path.suffix)
    if found:
        return found
    if path.suffix == '' and text.startswith('#!'):
        first = text.split('\n', 1)[0]
        if 'python' in first:
            return 'python'
        if 'bash' in first or first.endswith('/sh') or ' sh' in first:
            return 'shell'
        if 'node' in first:
            return 'js'
    return None


def indent(line: str) -> int:
    return len(line) - len(line.lstrip())


def is_code(line: str, lang: str) -> bool:
    stripped = line.strip()
    return bool(stripped) and not stripped.startswith(COMMENT[lang])


def marked(lines: list[str], at: int, lang: str) -> bool:
    if MARK in lines[at]:
        return True
    above = at - 1
    while above >= 0 and lines[above].strip().startswith(COMMENT[lang]):
        if MARK in lines[above]:
            return True
        above -= 1
    return False


def check_after(lines: list[str], at: int, lang: str) -> str | None:
    """The check the sleep on line `at` comes before, or None."""
    base = indent(lines[at])
    seen = 0
    for number in range(at + 1, len(lines)):
        line = lines[number]
        if not is_code(line, lang):
            continue
        stripped = line.strip()
        if indent(line) < base or (seen == 0 and CLOSERS.match(stripped)):
            # The sleep is the last statement of a loop's body, so it polls.
            return None
        if indent(line) > base:
            # A line that continues the statement above it.
            continue
        if any(re.search(pattern, stripped) for pattern in CHECKS[lang]):
            if stripped.startswith('if') and lang in ('lua', 'js', 'shell', 'python'):
                return line if re.search(r'\b(fail|error|assert|throw|exit|raise)\b', ''.join(lines[number:number + 3])) else None
            return line
        if re.search(GATHER[lang], stripped) and seen < 3:
            seen += 1
            continue
        return None
    return None


def scan(path: str, text: str) -> list[Finding]:
    lang = language(Path(path), text)
    if lang is None:
        return []
    lines = text.split('\n')
    findings = []
    for at, line in enumerate(lines):
        if not is_code(line, lang):
            continue
        code = line.split(COMMENT[lang], 1)[0] if lang != 'shell' else re.sub(r'\s#.*$', '', line)
        if not any(re.search(pattern, code) for pattern in SLEEPS[lang]):
            continue
        if marked(lines, at, lang):
            continue
        check = check_after(lines, at, lang)
        if check is not None:
            findings.append(Finding(path, at + 1, line, check))
    return findings


def tracked_files(root: Path) -> list[str]:
    listed = subprocess.run(['git', 'ls-files'], cwd=root, check=True, capture_output=True, text=True)
    return [name for name in listed.stdout.splitlines() if name.startswith(ROOTS)]


def main(argv: list[str]) -> int:
    root = Path(subprocess.run(['git', 'rev-parse', '--show-toplevel'], check=True, capture_output=True,
                               text=True).stdout.strip())
    names = argv or tracked_files(root)
    findings = []
    for name in names:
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
        print(f'\nerror: wait for what each check needs instead of a fixed time, or mark a wait that is '
              f'truly needed with a `{MARK} <reason>` comment. See .mise/tasks/tests/fixed_waits.py.',
              file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
