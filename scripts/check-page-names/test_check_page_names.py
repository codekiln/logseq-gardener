"""Tests for .mise/tasks/logseq/check-page-names, run against throwaway Git repositories."""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TASK = ROOT / ".mise" / "tasks" / "logseq" / "check-page-names"
SCRATCH = ROOT / ".try" / "check-page-names-test"


class CheckPageNames(unittest.TestCase):
    def setUp(self):
        SCRATCH.mkdir(parents=True, exist_ok=True)
        self.repo = Path(tempfile.mkdtemp(dir=SCRATCH))
        self.addCleanup(shutil.rmtree, self.repo)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.com")
        self.write("garden/logseq/config.edn", "{}\n")
        self.write("garden/pages/Old Page.md", "- old\n")
        self.commit("start")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, check=True, capture_output=True, text=True).stdout

    def write(self, rel, text="- note\n"):
        path = self.repo / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def commit(self, message):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)

    def run_task(self, *args):
        env = {k: v for k, v in os.environ.items() if k != "MISE_ORIGINAL_CWD"}
        return subprocess.run([sys.executable, str(TASK), *args], cwd=self.repo, capture_output=True, text=True, env=env)

    def test_staged_page_with_space_fails_with_suggestion(self):
        self.write("garden/pages/Weekly Review.md")
        self.git("add", "-A")
        result = self.run_task()
        self.assertEqual(result.returncode, 1)
        self.assertIn("garden/pages/Weekly Review.md", result.stdout)
        self.assertIn("try Weekly-Review.md", result.stdout)

    def test_percent_escape_fails_and_journal_is_judged(self):
        self.write("garden/pages/Q%3A A.md")
        self.write("garden/journals/2026 12 29.md")
        self.git("add", "-A")
        result = self.run_task()
        self.assertEqual(result.returncode, 1)
        self.assertIn("try Q-A.md", result.stdout)
        self.assertIn("try 2026-12-29.md", result.stdout)

    def test_namespace_keeps_case(self):
        self.write("garden/pages/My___Big Idea.md")
        self.git("add", "-A")
        self.assertIn("try My___Big-Idea.md", self.run_task().stdout)

    def test_good_names_edits_and_files_outside_a_garden_pass(self):
        self.write("garden/pages/Weekly-Review.md")
        self.write("garden/pages/Old Page.md", "- edited\n")
        self.write("docs/pages/Read Me.md")
        self.git("add", "-A")
        result = self.run_task()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_base_judges_only_the_branch_additions(self):
        self.git("switch", "-q", "-c", "topic")
        self.write("garden/pages/Topic Page.md")
        self.commit("topic")
        self.git("switch", "-q", "main")
        self.write("garden/pages/Main Page.md")
        self.commit("main adds a page")
        self.git("switch", "-q", "topic")
        result = self.run_task("--base", "main")
        self.assertEqual(result.returncode, 1)
        self.assertIn("Topic Page.md", result.stdout)
        self.assertNotIn("Main Page.md", result.stdout)

    def test_base_passes_a_clean_branch(self):
        self.git("switch", "-q", "-c", "topic")
        self.write("garden/pages/Good-Page.md")
        self.commit("topic")
        self.assertEqual(self.run_task("--base", "main").returncode, 0)

    def test_merge_of_main_passes(self):
        self.git("switch", "-q", "-c", "topic")
        self.write("garden/pages/Good-Page.md")
        self.commit("topic")
        self.git("switch", "-q", "main")
        self.write("garden/pages/Main Page.md")
        self.commit("main adds a page")
        self.git("switch", "-q", "topic")
        self.git("merge", "-q", "--no-commit", "--no-ff", "main")
        result = self.run_task()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_report_lists_every_page_and_exits_zero(self):
        self.write("garden/pages/My___Big Idea.md")
        self.commit("more")
        result = self.run_task("--report")
        self.assertEqual(result.returncode, 0)
        self.assertIn("(top level) (1)\n  Old Page", result.stdout)
        self.assertIn("My (1)\n  My/Big Idea", result.stdout)
        self.assertIn("2 pages break the rule", result.stdout)


if __name__ == "__main__":
    unittest.main()
