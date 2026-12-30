#!/usr/bin/env python3
"""Fail when a RuleSync instruction tells an agent to use a skill that is not installed.

A skill is named in backticks next to the word "skill", as in "the `name` skill",
"the `a` and `b` skills" or "skill `name`". The name must be a project skill in
.rulesync/skills/ or a skill installed on this computer for an agent tool, such as
Claude Code or Codex, including skills that come from plugins. Where no agent tool
keeps skills, such as in CI, only project skills can be checked, so the other names
are listed and pass. Link text and fenced code are skipped, so a rule can link an
issue whose title names a retired skill.
"""
from pathlib import Path
import re
import sys

ROOT = Path('.rulesync')
HOME = Path.home()
TOOL_SKILL_DIRS = [HOME / d for d in ('.claude/skills', '.agents/skills', '.codex/skills', '.copilot/skills')]
PLUGIN_DIRS = [HOME / '.claude/plugins']
TICKED = r'`([a-z0-9][a-z0-9:-]*)`'
# One or more ticked names joined by commas or "and"/"or", then "skill" or "skills".
BEFORE = re.compile(rf'{TICKED}(?:\s*,\s*(?:and\s+|or\s+)?{TICKED}|\s+(?:and|or)\s+{TICKED})*\s+skills?\b', re.I)
AFTER = re.compile(rf'\bskills?\s+{TICKED}', re.I)
NAMES_IN = re.compile(TICKED)
LINK_TEXT = re.compile(r'\[[^\]]*\]\(')
FENCED = re.compile(r'^\s*(```|~~~).*?^\s*\1[^\n]*$', re.M | re.S)


def skills_in(directory):
    if not directory.is_dir():
        return set()
    return {p.parent.name for p in directory.glob('*/SKILL.md')}


def plugin_skills(directory):
    if not directory.is_dir():
        return set()
    return {p.parent.name for p in directory.glob('**/skills/*/SKILL.md')}


def blank(match):
    return re.sub(r'[^\n]', ' ', match.group(0))


def named_skills(path):
    text = FENCED.sub(blank, path.read_text())
    text = LINK_TEXT.sub(lambda m: ' ' * (len(m.group(0)) - 1) + '(', text)
    for pattern in (BEFORE, AFTER):
        for match in pattern.finditer(text):
            line = text.count('\n', 0, match.start()) + 1
            for name in NAMES_IN.findall(match.group(0)):
                yield line, name.split(':')[-1]


def main():
    project = skills_in(ROOT / 'skills')
    tool_dirs = [d for d in TOOL_SKILL_DIRS if d.is_dir()]
    installed = set().union(*(skills_in(d) for d in tool_dirs), *(plugin_skills(d) for d in PLUGIN_DIRS))
    missing, unchecked = [], []
    for path in sorted(ROOT.rglob('*.md')):
        for number, name in sorted(set(named_skills(path))):
            if name in project or name in installed:
                continue
            (missing if tool_dirs else unchecked).append(f'{path}:{number}: `{name}`')
    for entry in unchecked:
        print(f'skill_names: no agent tool skills on this computer to check {entry} against', file=sys.stderr)
    if missing:
        print('These instructions name a skill that is not installed on this computer.', file=sys.stderr)
        print('Name a skill that exists, or say what the agent does instead:', file=sys.stderr)
        for entry in missing:
            print(f'  {entry}', file=sys.stderr)
        sys.exit(1)


if __name__ == '__main__':
    main()
