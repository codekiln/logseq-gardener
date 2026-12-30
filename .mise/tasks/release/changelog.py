"""Reader-facing changelog entries.

Each pull request that changes what a reader sees has a `## Changelog` section in its
description. `check` validates that section for the required `title` check, and `rewrite`
replaces the entries release-plz wrote in the newest `CHANGELOG.md` section with the bullets
from those sections. `.rulesync/rules/changelog.md` says how to write the bullets.
"""
from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path
from typing import Callable, Optional, Union

# The order bullets appear in within a release, as in Claude Code's changelog: what is new
# first, what was broken last.
VERBS = (
    'Added',
    'Improved',
    'Made',
    'Changed',
    'Renamed',
    'Reduced',
    'Deprecated',
    'Removed',
    'Fixed',
)

# Title types that put an entry in the changelog, matching release-plz.toml.
RELEASING_TYPES = {'feat', 'fix', 'perf', 'revert'}

TITLE = re.compile(r'^\S+\s+([a-z]+)(\([a-z0-9._/-]+\))?(!)?:\s+\S')
# The attribution line that ends a pull request description written by an agent.
ATTRIBUTION = re.compile(r'^\s*\U0001f916\s+Generated with\b')
HEADING = re.compile(r'^(#{1,6})\s+(.*?)\s*#*\s*$')
COMMENT = re.compile(r'<!--.*?-->', re.DOTALL)
SCOPE = re.compile(r'^\*\([^)]*\)\*\s*')
PR_NUMBER = re.compile(r'\s*\(#(\d+)\)\s*$')
BREAKING = '[**breaking**] '

NO_ENTRY = 'None'
EMPTY_RELEASE = '- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested'

# A section is None when the description has no `## Changelog` heading, NO_ENTRY when it says
# None, and otherwise its bullets, which may be empty.
Section = Union[None, str, list]

EXAMPLE = '''## Changelog

- Fixed `.` repeating the `o` that opens a block after its properties'''


def changelog_section(body: Optional[str]) -> Section:
    """Return the `## Changelog` section of a pull request description."""
    if not body:
        return None
    lines = COMMENT.sub('', body).splitlines()
    start = None
    for i, line in enumerate(lines):
        m = HEADING.match(line)
        if m and len(m.group(1)) == 2 and m.group(2).lower() == 'changelog':
            start = i + 1
            break
    if start is None:
        return None
    text = []
    for line in lines[start:]:
        m = HEADING.match(line)
        if (m and len(m.group(1)) <= 2) or ATTRIBUTION.match(line):
            break
        text.append(line)
    words = ' '.join(line.strip() for line in text).strip()
    if words.rstrip('.').lower() == NO_ENTRY.lower():
        return NO_ENTRY
    bullets: list[str] = []
    for line in text:
        stripped = line.strip()
        if not stripped:
            continue
        if re.match(r'^[-*+]\s+', stripped) and not line.startswith((' ', '\t')):
            bullets.append(re.sub(r'^[-*+]\s+', '', stripped))
        elif bullets:
            bullets[-1] += ' ' + stripped
        else:
            bullets.append(stripped)
    return bullets


def is_releasing(title: str) -> bool:
    m = TITLE.match(title)
    return bool(m) and (m.group(1) in RELEASING_TYPES or m.group(3) == '!')


def bullet_problem(bullet: str) -> Optional[str]:
    if SCOPE.match(bullet):
        return 'starts with a scope; say what changed for the reader instead'
    first = re.split(r'\s+', bullet, maxsplit=1)[0]
    if first not in VERBS:
        return f'starts with "{first}"; start it with one of: {", ".join(VERBS)}'
    return None


def check(title: str, body: Optional[str]) -> list[str]:
    """Return the problems with a pull request's changelog section; empty when it passes."""
    section = changelog_section(body)
    if section is None or section == []:
        if not is_releasing(title):
            return []
        what = 'has no' if section is None else 'has an empty'
        return [
            f'the description {what} "## Changelog" section, which a feat, fix, perf, revert '
            f'or breaking pull request needs. Add bullets for readers, for example:\n\n{EXAMPLE}\n\n'
            f'or the single line "{NO_ENTRY}" when a reader won\'t notice the change.'
        ]
    if section == NO_ENTRY:
        return []
    problems = []
    for bullet in section:
        problem = bullet_problem(bullet)
        if problem:
            problems.append(f'"{bullet}" {problem}')
    return problems


def _clean_title_entry(text: str) -> str:
    text = SCOPE.sub('', text)
    if text and text[0].isalpha():
        text = text[0].upper() + text[1:]
    return text


def _rank(bullet: str) -> int:
    """Sort position of a bullet; one that starts with no known verb sorts with Changed."""
    text = bullet[len(BREAKING):] if bullet.startswith(BREAKING) else bullet
    first = re.split(r'\s+', text, maxsplit=1)[0]
    return VERBS.index(first if first in VERBS else 'Changed')


def rewrite_section(changelog: str, lookup: Callable[[int], Optional[str]]) -> str:
    """Rewrite the newest release section of CHANGELOG.md with the Changelog bullets from pull request descriptions.

    `lookup` returns the description of a pull request by number, or None.
    """
    lines = changelog.splitlines(keepends=True)
    start = next(
        (i for i, line in enumerate(lines) if line.startswith('## [') and not line.startswith('## [Unreleased]')),
        None,
    )
    if start is None:
        return changelog
    end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith('## ')), len(lines))

    entries: list[tuple[int, int, str]] = []
    expanded: set[str] = set()
    for line in lines[start + 1:end]:
        stripped = line.strip()
        if not stripped.startswith('- '):
            continue
        text = stripped[2:]
        breaking = text.startswith(BREAKING)
        if breaking:
            text = text[len(BREAKING):]
        prefix = BREAKING if breaking else ''
        number_match = PR_NUMBER.search(text)
        number = number_match.group(1) if number_match else None
        section = changelog_section(lookup(int(number))) if number else None
        if section == NO_ENTRY:
            continue
        if isinstance(section, list) and section:
            # A section that was already rewritten lists one line per bullet; expand each pull
            # request once.
            if number in expanded:
                continue
            expanded.add(number)
            for bullet in section:
                bullet = bullet if PR_NUMBER.search(bullet) else f'{bullet} (#{number})'
                entries.append((_rank(bullet), len(entries), prefix + bullet))
        else:
            bullet = prefix + _clean_title_entry(text)
            entries.append((_rank(bullet), len(entries), bullet))

    body = [f'- {bullet}\n' for _, _, bullet in sorted(entries)] or [EMPTY_RELEASE + '\n']
    section_lines = [lines[start], '\n', *body]
    if end < len(lines):
        section_lines.append('\n')
    return ''.join(lines[:start] + section_lines + lines[end:])


def gh_lookup(repo: Optional[str]) -> Callable[[int], Optional[str]]:
    def lookup(number: int) -> Optional[str]:
        cmd = ['gh', 'pr', 'view', str(number), '--json', 'body', '--jq', '.body']
        if repo:
            cmd += ['--repo', repo]
        result = subprocess.run(cmd, capture_output=True, text=True)
        if result.returncode != 0:
            print(f'changelog: cannot read pull request #{number}: {result.stderr.strip()}', file=sys.stderr)
            return None
        return result.stdout

    return lookup


def version_bullets(changelog: str, version: str) -> list[str]:
    """The bullets of a version's section in CHANGELOG.md, or none when the file has no section for it."""
    match = re.search(r'^## \[?' + re.escape(version) + r'\]?[ (\]].*?$(.*?)(?=^## |\Z)', changelog, re.M | re.S)
    return [line for line in (match.group(1) if match else '').splitlines() if line.startswith('- ')]


def missing_notes(changelog: str, version: str, notes: str) -> list[str]:
    """The bullets of a version's CHANGELOG.md section that its release notes leave out."""
    have = {line.strip() for line in notes.splitlines()}
    return [bullet for bullet in version_bullets(changelog, version) if bullet.strip() not in have]


def released_versions(changelog: str) -> list[str]:
    """The versions CHANGELOG.md has sections for, newest first."""
    return re.findall(r'^## \[(\d+\.\d+\.\d+)\]', changelog, re.M)


def gh_release_notes(tag: str, repo: Optional[str]) -> Optional[str]:
    """A GitHub release's notes, or None when the tag has no release."""
    command = ['gh', 'release', 'view', tag, '--json', 'body', '--jq', '.body']
    if repo:
        command += ['--repo', repo]
    result = subprocess.run(command, capture_output=True, text=True)
    return result.stdout if result.returncode == 0 else None


def main(argv: Optional[list[str]] = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest='command', required=True)
    check_cmd = commands.add_parser('check', help="Check a pull request description's changelog section")
    check_cmd.add_argument('--title', required=True)
    check_cmd.add_argument('--body-file', type=Path, required=True)
    rewrite_cmd = commands.add_parser('rewrite', help='Rewrite the newest CHANGELOG.md section with Changelog bullets')
    rewrite_cmd.add_argument('changelog', type=Path)
    rewrite_cmd.add_argument('--repo', help='owner/name of the repository the pull requests are in')
    notes_cmd = commands.add_parser('notes', help="Check that each release's notes hold its CHANGELOG.md bullets")
    notes_cmd.add_argument('changelog', type=Path)
    notes_cmd.add_argument('--repo', help='owner/name of the repository the releases are in')
    notes_cmd.add_argument('--last', type=int, default=10, help='how many of the newest releases to check')
    args = parser.parse_args(argv)

    if args.command == 'check':
        problems = check(args.title, args.body_file.read_text())
        for problem in problems:
            print(f'invalid changelog section: {problem}', file=sys.stderr)
        if problems:
            print('See .rulesync/rules/changelog.md for how to write the section.', file=sys.stderr)
            return 1
        print('valid changelog section')
        return 0

    if args.command == 'notes':
        changelog = args.changelog.read_text()
        failed = False
        for version in released_versions(changelog)[:args.last]:
            notes = gh_release_notes(f'v{version}', args.repo)
            if notes is None:
                continue
            for bullet in missing_notes(changelog, version, notes):
                failed = True
                print(f'v{version}: the release notes leave out {bullet}', file=sys.stderr)
        if failed:
            print('Add each bullet with gh release edit, as .rulesync/rules/changelog.md says.', file=sys.stderr)
            return 1
        print(f'the notes of the newest {args.last} releases hold their CHANGELOG.md bullets')
        return 0

    sys.stdout.write(rewrite_section(args.changelog.read_text(), gh_lookup(args.repo)))
    return 0


if __name__ == '__main__':
    sys.exit(main())
