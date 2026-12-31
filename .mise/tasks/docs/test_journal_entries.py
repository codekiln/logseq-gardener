"""Tests for journal entry files and the fold that appends them to their journals."""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import journal_entries  # noqa: E402
from journal_entries import ENTRIES, JOURNALS  # noqa: E402

# Inside the checkout, as every repository task writes its output.
TRY = Path(__file__).resolve().parents[3] / '.try' / 'journal-entries-test'
GIT_ENV = {**os.environ, 'GIT_AUTHOR_NAME': 'test', 'GIT_AUTHOR_EMAIL': 'test@example.com',
           'GIT_COMMITTER_NAME': 'test', 'GIT_COMMITTER_EMAIL': 'test@example.com'}


class Garden:
    def __init__(self):
        TRY.mkdir(parents=True, exist_ok=True)
        self.root = Path(tempfile.mkdtemp(dir=TRY))
        self.git('init', '--quiet', '--initial-branch=main')
        self.write(JOURNALS / '2026_12_29.md', '- Yesterday\n')
        self.commit('start', when=1000)

    def git(self, *args, env=None):
        return subprocess.run(['git', '-C', str(self.root), '-c', 'core.hooksPath=/dev/null', *args],
                              check=True, capture_output=True, text=True, env=env or GIT_ENV).stdout

    def write(self, path, text):
        (self.root / path).parent.mkdir(parents=True, exist_ok=True)
        (self.root / path).write_text(text, encoding='utf-8')

    def read(self, path):
        return (self.root / path).read_text(encoding='utf-8')

    def commit(self, message, when):
        env = {**GIT_ENV, 'GIT_AUTHOR_DATE': f'@{when} +0000', 'GIT_COMMITTER_DATE': f'@{when} +0000'}
        self.git('add', '-A', env=env)
        self.git('commit', '--quiet', '-m', message, env=env)

    def merge(self, branch, when):
        env = {**GIT_ENV, 'GIT_AUTHOR_DATE': f'@{when} +0000', 'GIT_COMMITTER_DATE': f'@{when} +0000'}
        self.git('merge', '--quiet', '--no-ff', '-m', f'Merge {branch}', branch, env=env)


class FoldTest(unittest.TestCase):
    def setUp(self):
        self.garden = Garden()
        self.addCleanup(shutil.rmtree, self.garden.root)

    def test_two_branches_that_each_add_an_entry_merge_without_conflict(self):
        g = self.garden
        g.git('checkout', '--quiet', '-b', 'ghi-1-first')
        g.write(ENTRIES / '2026_12_30' / 'ghi-1-first.md', '- First change\n')
        g.commit('first', when=2000)
        g.git('checkout', '--quiet', 'main')
        g.git('checkout', '--quiet', '-b', 'ghi-2-second')
        g.write(ENTRIES / '2026_12_30' / 'ghi-2-second.md', '- Second change\n\t- with a child\n')
        g.commit('second', when=1500)
        g.git('checkout', '--quiet', 'main')
        # The second branch's commit is older, but it lands on main later.
        g.merge('ghi-1-first', when=3000)
        g.merge('ghi-2-second', when=4000)

        changed = journal_entries.fold(g.root)

        self.assertEqual(changed, [g.root / JOURNALS / '2026_12_30.md'])
        self.assertEqual(g.read(JOURNALS / '2026_12_30.md'),
                         '- First change\n- Second change\n\t- with a child\n')
        self.assertFalse((g.root / ENTRIES).exists())

    def test_appends_after_the_journal_and_leaves_other_days(self):
        g = self.garden
        g.write(JOURNALS / '2026_12_30.md', '- Already here')
        g.commit('journal', when=2000)
        g.write(ENTRIES / '2026_12_30' / 'ghi-3-later.md', '- Later\n')
        g.commit('later', when=3000)
        g.write(ENTRIES / '2026_12_29' / 'ghi-4-yesterday.md', '- Also yesterday\n')

        journal_entries.fold(g.root)

        self.assertEqual(g.read(JOURNALS / '2026_12_30.md'), '- Already here\n- Later\n')
        self.assertEqual(g.read(JOURNALS / '2026_12_29.md'), '- Yesterday\n- Also yesterday\n')

    def test_an_uncommitted_entry_comes_after_the_committed_ones(self):
        g = self.garden
        g.write(ENTRIES / '2026_12_30' / 'b-committed.md', '- Committed\n')
        g.commit('committed', when=2000)
        g.write(ENTRIES / '2026_12_30' / 'a-uncommitted.md', '- Uncommitted\n')

        journal_entries.fold(g.root)

        self.assertEqual(g.read(JOURNALS / '2026_12_30.md'), '- Committed\n- Uncommitted\n')

    def test_nothing_to_fold(self):
        self.assertEqual(journal_entries.fold(self.garden.root), [])

    def test_an_entry_that_cannot_fold_stops_the_fold(self):
        g = self.garden
        g.write(ENTRIES / '2026_12_30' / 'good.md', '- Good\n')
        g.write(ENTRIES / '2026_12_30' / 'prose.md', 'Not a block\n')
        g.write(ENTRIES / '2026_13_01' / 'bad-day.md', '- Bad day\n')
        g.write(ENTRIES / 'loose.md', '- Loose\n')
        g.write(ENTRIES / '2026_12_30' / 'empty.md', '\n')

        errors = journal_entries.check_entries(g.root)

        self.assertEqual(len(errors), 4, errors)
        with self.assertRaises(ValueError):
            journal_entries.fold(g.root)
        self.assertTrue((g.root / ENTRIES / '2026_12_30' / 'good.md').exists())
        self.assertEqual(g.read(JOURNALS / '2026_12_29.md'), '- Yesterday\n')

    def test_days_puts_entries_after_the_journal(self):
        g = self.garden
        g.write(ENTRIES / '2026_12_29' / 'again.md', '- Yesterday\n')

        day = journal_entries.days(g.root)['2026_12_29']

        self.assertEqual([text for _, _, text in day], ['- Yesterday', '- Yesterday'])
        self.assertEqual(day[1][0], g.root / ENTRIES / '2026_12_29' / 'again.md')


if __name__ == '__main__':
    unittest.main()
