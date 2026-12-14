#!/usr/bin/env python3
"""Negative checks for the journey orchestrator's `--check` verdict.

These guard the holes a clean-looking run can hide behind: a valid JSONL that stops early, a
non-zero Neovim exit under a full-looking set of results, a repeated or unsampled record, and a
plan with no name to try. Each asserts that `--check` *fails* — the orchestrator turns the
journey's raw lines into result rows, and `tally` must report at least one failing step. The
green case is here too, so the strictness cannot turn an honest pass into a fail.
"""

import json
import unittest

from journeys import assemble_results, no_names_result, tally

# A journey with two names and two steps, so the expected evidence is four (name, step) results.
JOURNEY = {"name": "demo journey", "steps": ["step one", "step two"]}
EXPECTED = ["Alpha", "Beta"]


def row(name, step, ok=True, detail=""):
    return {"journey": JOURNEY["name"], "name": name, "step": step, "ok": ok, "detail": detail}


def lines(rows):
    """The raw result lines a journey writes: one JSON object per line."""
    return [json.dumps(item) + "\n" for item in rows]


def complete_rows():
    """One passing result for every (name, step) the plan requires — a whole, honest run."""
    return [row(name, step) for name in EXPECTED for step in JOURNEY["steps"]]


def check_fails(results):
    """True when `--check` would exit 1: at least one step tallies as a fail."""
    return any(verdict["verdict"] == "fail" for verdict in tally(JOURNEY, results))


class CheckVerdict(unittest.TestCase):
    def test_complete_run_passes(self):
        # A whole run with a clean exit must not be dragged to a fail by the strictness below.
        results = assemble_results(JOURNEY, EXPECTED, lines(complete_rows()), 0, "")
        self.assertFalse(check_fails(results))

    def test_valid_but_incomplete_fails(self):
        # Valid JSONL that stops early: every line parses and passes, but one (name, step) is
        # simply absent. A short file must not read as green.
        short = [item for item in complete_rows() if not (item["name"] == "Beta" and item["step"] == "step two")]
        results = assemble_results(JOURNEY, EXPECTED, lines(short), 0, "")
        self.assertTrue(check_fails(results))
        self.assertTrue(any(not r["ok"] and r["name"] == "Beta" and r["step"] == "step two" for r in results))

    def test_nonzero_exit_fails_even_with_results(self):
        # A full set of passing results cannot excuse a non-zero Neovim exit.
        results = assemble_results(JOURNEY, EXPECTED, lines(complete_rows()), 1, "nvim died late")
        self.assertTrue(check_fails(results))
        self.assertTrue(any(r["step"] == "nvim exited cleanly" and not r["ok"] for r in results))

    def test_duplicate_record_fails(self):
        # Exactly one result is due per (name, step); a repeated one means the run and the plan
        # disagree, so it must fail rather than pad the table.
        padded = complete_rows() + [row("Alpha", "step one")]
        results = assemble_results(JOURNEY, EXPECTED, lines(padded), 0, "")
        self.assertTrue(check_fails(results))

    def test_unsampled_name_fails(self):
        # A result for a page the plan never sampled is extra evidence the plan did not ask for.
        extra = complete_rows() + [row("Gamma", "step one")]
        results = assemble_results(JOURNEY, EXPECTED, lines(extra), 0, "")
        self.assertTrue(check_fails(results))

    def test_truncated_line_fails(self):
        # A half-written final line (nvim died mid-report) is a failure, not a line to skip.
        raw = lines(complete_rows())
        raw[-1] = raw[-1].rstrip("\n")[:-5]
        results = assemble_results(JOURNEY, EXPECTED, raw, 0, "")
        self.assertTrue(check_fails(results))

    def test_empty_result_file_fails(self):
        # Neovim wrote nothing: an explicit fail, with no per-record noise to wade through.
        results = assemble_results(JOURNEY, EXPECTED, [], 1, "startup error")
        self.assertTrue(check_fails(results))

    def test_no_names_sampled_fails(self):
        # The `--sample 0` case (and a garden lacking the kinds a journey needs): nothing to try
        # proves nothing, so the journey fails rather than reading green with every step untested.
        no_names = no_names_result(JOURNEY, journals=0)
        self.assertFalse(no_names["ok"])
        self.assertTrue(check_fails([no_names]))


if __name__ == "__main__":
    unittest.main()
