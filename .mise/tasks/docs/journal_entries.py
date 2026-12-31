"""Journal entries that pull requests add to the docs graph, one file each, and the fold that appends them to the
day's journal.

A pull request logs its work in `logseq-gardener-docs/.journal-entries/<YYYY_MM_DD>/<branch>.md` instead of in
`journals/<YYYY_MM_DD>.md`, so two pull requests never change the same file and GitHub reports no conflict between
them: https://github.com/codekiln/logseq-gardener/issues/2133. Logseq and lsg skip folders whose names start with a
dot, so the entries are not pages. `mise run docs:journal-fold` appends each entry to the end of its day's journal, in
the order the entries landed on the current branch, and deletes the entry files. The Docs site workflow folds before
it publishes, so the published journal shows every entry, and the Journal fold workflow commits the fold to main.
"""
import datetime
import re
import subprocess
from pathlib import Path

DOCS = Path('logseq-gardener-docs')
ENTRIES = DOCS / '.journal-entries'
JOURNALS = DOCS / 'journals'
DATE_FOLDER = re.compile(r'^(\d{4})_(\d{2})_(\d{2})$')


def entry_files(root=Path('.')):
    """Every file below the entries folder, as a path relative to `root`, sorted."""
    entries = root / ENTRIES
    if not entries.is_dir():
        return []
    return sorted(path.relative_to(root) for path in entries.rglob('*') if path.is_file())


def check_entries(root=Path('.')):
    """Errors for entry files that the fold could not append: a file outside a `YYYY_MM_DD` folder of real date, a file
    that is not Markdown, or one whose first line does not open a top-level block."""
    errors = []
    for path in entry_files(root):
        parts = path.relative_to(ENTRIES).parts
        match = DATE_FOLDER.match(parts[0]) if len(parts) == 2 else None
        if not match:
            errors.append(f'{path}: a journal entry goes in a folder named for its day, such as '
                          f'{ENTRIES}/2026_12_30/<branch>.md')
            continue
        try:
            datetime.date(*map(int, match.groups()))
        except ValueError:
            errors.append(f'{path}: {parts[0]} is not a date')
            continue
        if path.suffix != '.md':
            errors.append(f'{path}: a journal entry is a Markdown file ending in .md')
            continue
        text = (root / path).read_text(encoding='utf-8')
        if not text.strip():
            errors.append(f'{path}: the journal entry is empty; write a top-level block such as "- Today we ..."')
        elif not text.startswith('- '):
            errors.append(f'{path}:1: a journal entry starts with a top-level block, "- ", as the journal does')
    return errors


def landed_times(root=Path('.')):
    """When each entry file was added on the current branch: commit time in seconds, by path relative to `root`.

    Following first parents only gives the time a pull request's squash or merge commit landed on main, not the time
    of the commit on the pull request's branch. A file added more than once keeps its newest addition."""
    result = subprocess.run(['git', '-C', str(root), 'log', '--first-parent', '--diff-filter=A', '--no-renames',
                             '--format=%x00%ct', '--name-only', '--relative', '--', str(ENTRIES)],
                            capture_output=True, text=True)
    if result.returncode != 0:
        return {}
    times = {}
    for commit in result.stdout.split('\0')[1:]:
        lines = commit.strip().splitlines()
        if not lines:
            continue
        time = int(lines[0])
        for name in lines[1:]:
            if name.strip():
                times.setdefault(Path(name.strip()), time)
    return times


def fold_order(paths, times):
    """Entries by day, then in the order they landed, then by file name. An entry not yet committed on this branch,
    such as the one a pull request adds, comes after every committed entry of its day."""
    def key(path):
        time = times.get(path)
        return (path.parent.name, time is None, time or 0, path.name)
    return sorted(paths, key=key)


def fold(root=Path('.')):
    """Append each entry to the end of its day's journal and delete the entry file. Returns the journals changed, or
    raises ValueError with the errors of check_entries when an entry can't be folded."""
    errors = check_entries(root)
    if errors:
        raise ValueError('\n'.join(errors))
    changed = []
    for path in fold_order(entry_files(root), landed_times(root)):
        journal = root / JOURNALS / f'{path.parent.name}.md'
        text = (root / path).read_text(encoding='utf-8')
        existing = journal.read_text(encoding='utf-8') if journal.exists() else ''
        if existing.strip() and not existing.endswith('\n'):
            existing += '\n'
        journal.parent.mkdir(parents=True, exist_ok=True)
        journal.write_text(existing + text.rstrip('\n') + '\n', encoding='utf-8')
        (root / path).unlink()
        if journal not in changed:
            changed.append(journal)
    entries = root / ENTRIES
    if entries.is_dir():
        for folder in sorted((p for p in entries.rglob('*') if p.is_dir()), reverse=True):
            if not any(folder.iterdir()):
                folder.rmdir()
        if not any(entries.iterdir()):
            entries.rmdir()
    return changed


def days(root=Path('.')):
    """Each day that has a journal or an entry: the journal's path and its top-level blocks once folded, as
    (path, line number, text). Used by docs:check to find an entry that repeats one already in the journal."""
    by_day = {}
    for journal in sorted((root / JOURNALS).glob('*.md')):
        by_day.setdefault(journal.stem, []).extend((journal, number, text) for number, text in blocks(journal))
    for path in fold_order([p for p in entry_files(root) if p.suffix == '.md'], landed_times(root)):
        by_day.setdefault(path.parent.name, []).extend(
            (root / path, number, text) for number, text in blocks(root / path))
    return by_day


def blocks(path):
    """The top-level blocks of a journal or an entry: (line number, text), where a block runs from its `- ` line to
    the next."""
    found = []
    for number, line in enumerate(path.read_text(encoding='utf-8').splitlines(), 1):
        if line.startswith('- ') or not found:
            found.append([number, line])
        else:
            found[-1][1] += '\n' + line
    return [(number, text.rstrip()) for number, text in found if text.strip()]
