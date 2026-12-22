#!/usr/bin/env python3
"""Fail when a RuleSync instruction tells an agent to use a skill that no harness has.

A skill is named as "the `name` skill" or "the name-with-hyphens skill". The name
must be a project skill in .rulesync/skills/ or a skill installed for a harness on
this computer. Where no harness keeps skills, such as in CI, only project skills can
be checked, so the other names are listed and pass. Link text is skipped, so a rule
can link an issue whose title names a retired skill.
"""
from pathlib import Path
import re
import sys

ROOT = Path('.rulesync')
HARNESS_SKILL_DIRS = [Path.home() / d for d in ('.claude/skills', '.agents/skills', '.codex/skills', '.copilot/skills')]
NAME = re.compile(r'(?:`([a-z0-9][a-z0-9-]*)`|\b([a-z0-9]+(?:-[a-z0-9]+)+))\s+skill\b')
LINK_TEXT = re.compile(r'\[[^\]]*\]\(')
FENCE = re.compile(r'^\s*(```|~~~)')


def skills_in(directory):
    if not directory.is_dir():
        return set()
    return {p.name for p in directory.iterdir() if (p / 'SKILL.md').is_file()}


def named_skills(path):
    in_fence = False
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        for match in NAME.finditer(LINK_TEXT.sub('(', line)):
            yield number, match.group(1) or match.group(2)


def main():
    project = skills_in(ROOT / 'skills')
    harness_dirs = [d for d in HARNESS_SKILL_DIRS if d.is_dir()]
    installed = set().union(*(skills_in(d) for d in harness_dirs)) if harness_dirs else set()
    missing, unchecked = [], []
    for path in sorted(ROOT.rglob('*.md')):
        for number, name in named_skills(path):
            if name in project or name in installed:
                continue
            (missing if harness_dirs else unchecked).append(f'{path}:{number}: `{name}`')
    for entry in unchecked:
        print(f'skill_names: no harness skills on this computer to check {entry} against', file=sys.stderr)
    if missing:
        print('These instructions name a skill that no harness on this computer has.', file=sys.stderr)
        print('Name a skill that exists, or say what the agent does instead:', file=sys.stderr)
        for entry in missing:
            print(f'  {entry}', file=sys.stderr)
        sys.exit(1)


if __name__ == '__main__':
    main()
