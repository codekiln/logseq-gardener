#!/usr/bin/env python3
"""Run user journeys through headless Neovim on a copy of a garden.

Each journey is a Lua script in `tests/journeys/`. For every journey this script samples
the names it needs from the garden's latest journals, by the kind of name, copies the
garden to a temporary folder, writes the Neovim configuration from the documentation to an
`init.lua`, and runs the journey in `nvim --headless`. The journey writes a result for each
step; this script reports them as pass, fail or untested and, with `--check`, exits 1 when a
step fails. The source garden is left unchanged, because the journeys run on the copy.

The names come from the garden, not from the test, so a journey cannot sidestep a hard case
by hand-picking: the sampler reuses `index_garden` and `classify` from `replay.py`.

Usage: journeys.py --lsg <binary> [--journals N] [--sample N] [--markdown <file>]
                   [--check] [--list] <garden>
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from perf import command_output, garden_files  # noqa: E402
from replay import (  # noqa: E402
    classify,
    config_value,
    index_garden,
    journal_date,
    journal_pattern,
    typed_start,
)

# The documentation page whose first Lua block enables the server, the configuration a
# reader of the docs runs. The journeys drive exactly that configuration.
DOC_PAGE = "logseq-gardener-docs/pages/lsg___How To___Edit a Garden in Neovim.md"

# A page name the sampler will not try, because the file it would open needs characters that
# the garden's file-name format escapes, so the journey cannot name the file to expect.
SAFE_NAME = re.compile(r"^[\w /.'&()+-]+$")


def enable_config(root):
    """The first Lua code block of the docs page, the block that enables the server."""
    path = os.path.join(root, DOC_PAGE)
    lines = open(path, encoding="utf-8").read().split("\n")
    start = next((i for i, line in enumerate(lines) if line.strip() in ("- ```lua", "```lua")), None)
    if start is None:
        sys.exit(f"error: {path} has no lua code block")
    end = next(i for i in range(start + 1, len(lines)) if lines[i].strip() == "```")
    # A code block inside a bullet carries the bullet's indentation; the closing fence shows it.
    indent = len(lines[end]) - len(lines[end].lstrip())
    code = [line[indent:] for line in lines[start + 1 : end]]
    if "vim.lsp.enable" not in "\n".join(code):
        sys.exit(f"error: the first lua code block of {path} does not enable a server")
    return "\n".join(code) + "\n"


def file_path(name):
    """The page file Logseq's `:triple-lowbar` format gives a name, under `pages/`."""
    return "pages/" + name.replace("/", "___") + ".md"


def sample_link_only(garden_index, journals, journal_regex, prefix, count):
    """The link-only page names the latest journals link, most-linked first, up to `count`.

    A link-only name is one a `[[link]]` writes that no file holds; it is the case Issue
    #1003 broke. Only `[[ ]]` links count, because the journey types `[[`.
    """
    counter = Counter()
    for relative in journals:
        for place_kind, name, *_ in garden_index["occurrences"][relative]:
            if place_kind != "[[" or not SAFE_NAME.match(name):
                continue
            if classify(name, place_kind, garden_index, journal_regex) == "link only":
                counter[name] += 1
    ordered = sorted(counter, key=lambda name: (-counter[name], name))
    return [
        {"name": name, "typed": typed_start(name, prefix), "file": file_path(name)}
        for name in ordered[:count]
    ]


# Each journey: the Lua script that runs it, the page it opens so the server attaches, and
# the function that samples the names it needs into the plan.
JOURNEYS = [
    {
        "name": "link a page I already link to",
        "script": "tests/journeys/link_existing_page.lua",
        "start": "pages/Garden.md",
        "sample": lambda index, journals, regex, prefix, count: {
            "link_only": sample_link_only(index, journals, regex, prefix, count)
        },
        # The steps the Lua script reports, in order, for the table and the --list output.
        "steps": [
            "completion offers the page",
            "the item says linked, no file yet",
            "accepting writes the link",
            "definition opens the page's file",
        ],
    },
]


def run_journey(journey, lsg, source, start_file, plan, root):
    """Copy the garden, write init.lua and the plan, run the journey, return its results."""
    # The plan fixes exactly which names the journey must report; `assemble_results` holds the run
    # to them, so a run that reports fewer (or for other names) cannot read as a clean pass.
    expected = [item["name"] for items in plan.values() for item in items]
    work = tempfile.mkdtemp(prefix="lsg-journeys-")
    try:
        garden = os.path.join(work, "garden")
        # A real garden carries a .git the journeys never read; skip it so the copy is quick.
        shutil.copytree(source, garden, ignore=shutil.ignore_patterns(".git"))
        with open(os.path.join(work, "init.lua"), "w", encoding="utf-8") as handle:
            handle.write(enable_config(root))
        plan = {**plan, "garden": garden, "start": start_file}
        plan_path = os.path.join(work, "plan.json")
        with open(plan_path, "w", encoding="utf-8") as handle:
            json.dump(plan, handle)
        result_path = os.path.join(work, "result.jsonl")
        open(result_path, "w").close()
        # The documented config runs a bare `lsg`; on an unhelped PATH that is whatever is
        # installed globally, not the binary we were asked to test with `--lsg`. Put the built
        # binary's own folder first on PATH so the documented `cmd = { "lsg", "lsp" }` runs
        # exactly it — the same trick the repo's mise.toml uses to run a checkout's build as a
        # bare `lsg`. The config stays byte for byte the one a reader of the docs runs.
        path = os.pathsep.join([os.path.dirname(lsg), os.environ.get("PATH", "")])
        inherited = shutil.which("lsg") or "nothing"
        chosen = shutil.which("lsg", path=path)
        print(f"`lsg` on the inherited PATH is {inherited}; the journeys run {chosen}", file=sys.stderr)
        # A missing, stale or globally installed `lsg` must not pass itself off as the binary
        # under test: the report prints the --lsg version, so an unpinned run would read clean.
        if not chosen or os.path.realpath(chosen) != lsg:
            sys.exit(f"error: the config's `lsg` resolves to {chosen}, not the --lsg binary {lsg}")
        environment = {
            **os.environ,
            "PATH": path,
            "LSG_JOURNEY_PLAN": plan_path,
            "LSG_JOURNEY_RESULT": result_path,
        }
        ran = {"journey": journey["name"], "name": "", "step": "journey ran", "ok": False}
        try:
            process = subprocess.run(
                [
                    "nvim", "--headless", "--clean",
                    "-u", os.path.join(work, "init.lua"),
                    start_file,
                    "-c", "luafile " + os.path.join(root, journey["script"]),
                ],  # fmt: skip
                cwd=garden,
                env=environment,
                capture_output=True,
                text=True,
                timeout=180,
            )
        except subprocess.TimeoutExpired as expired:
            said = (expired.stderr or "").strip() if isinstance(expired.stderr, str) else "nothing"
            return [{**ran, "detail": f"nvim did not finish in {expired.timeout}s; it said: {said or 'nothing'}"}]
        with open(result_path, encoding="utf-8") as handle:
            raw_lines = handle.readlines()
        return assemble_results(journey, expected, raw_lines, process.returncode, process.stderr)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def assemble_results(journey, expected, raw_lines, returncode, stderr):
    """Turn a journey's raw result lines and nvim's exit code into the result rows, adding the
    fail rows that keep a valid-but-short, duplicated, or non-zero-exit run from reading as green.

    A journey writes one JSON line per (name, step) it reaches; `expected` is every name the plan
    sampled. The journey owes exactly one result for each (name, step), so a line that is missing,
    repeated, or for a name the plan never sampled is a failure, not something to pass over.
    """
    ran = {"journey": journey["name"], "name": "", "step": "journey ran", "ok": False}
    results = []
    for number, line in enumerate(raw_lines, 1):
        line = line.strip()
        if not line:
            continue
        try:
            results.append(json.loads(line))
        except json.JSONDecodeError as error:
            # A half-written line means nvim died mid-report; that is a failure, not a result to
            # skip, so a truncated file cannot read as a clean pass.
            results.append({**ran, "step": "journey wrote a whole result",
                            "detail": f"result line {number} is not JSON ({error}): {line!r}"})
    # Whether the journey reported any step at all, before the fail rows below are appended.
    reported_steps = any(row.get("step") in journey["steps"] for row in results)
    if not results:
        results.append({**ran, "detail": "the journey wrote no result; nvim said: "
                        + (stderr.strip() or "nothing")})
    # nvim's own exit code: a non-zero exit means the run did not finish cleanly, even when it
    # wrote a full-looking set of results first, so it cannot read as a pass.
    if returncode != 0:
        results.append({**ran, "step": "nvim exited cleanly", "ok": False,
                        "detail": f"nvim exited {returncode}; it said: {stderr.strip() or 'nothing'}"})
    # Once the journey reported any step, hold it to the whole plan: a valid JSONL that stops
    # early (a missing record), repeats a record, or names a page the plan never sampled must
    # fail, so a short or padded file cannot pass itself off as green. A journey that reported no
    # step at all already has an explicit fail row above, so this skips the per-record noise.
    if reported_steps:
        results += missing_or_extra(journey, expected, results)
    return results


def missing_or_extra(journey, expected, results):
    """Fail rows for the evidence the plan requires but the run did not produce exactly once: a
    (name, step) with no result, one with more than one result, or a result for an unsampled name.
    The plan names the pages and the journey names the steps, so exactly one result is due each."""
    steps = journey["steps"]
    seen = Counter((row.get("name", ""), row.get("step", "")) for row in results
                   if row.get("step") in steps)
    base = {"journey": journey["name"], "ok": False}
    rows = []
    for name in expected:
        for step in steps:
            count = seen.get((name, step), 0)
            if count == 0:
                rows.append({**base, "name": name, "step": step,
                             "detail": f"the journey wrote no result for '{name}' at this step"})
            elif count > 1:
                rows.append({**base, "name": name, "step": step,
                             "detail": f"the journey wrote {count} results for '{name}' at this step, expected one"})
    due = {(name, step) for name in expected for step in steps}
    for (name, step), _ in seen.items():
        if (name, step) not in due:
            rows.append({**base, "name": name, "step": step,
                         "detail": f"the journey reported '{name}', which the plan never sampled"})
    return rows


def no_names_result(journey, journals):
    """The fail a journey gets when the garden offered none of the names it needs. A journey with
    nothing to try proves nothing, so it fails rather than reading as a clean pass with every
    step untested (the `--sample 0` case, and a garden whose journals lack the kinds it needs)."""
    return {
        "journey": journey["name"], "name": "", "step": "the garden offered a name to try",
        "ok": False,
        "detail": f"the last {journals} journals name none of the kinds this journey needs",
    }


def tally(journey, results):
    """Each step's verdict: pass when every sampled name passed it, fail when one did not,
    untested when no name reached it. Returns rows and the names that failed each step."""
    rows = []
    for step in journey["steps"]:
        for_step = [row for row in results if row["step"] == step]
        failed = [row for row in for_step if not row["ok"]]
        if not for_step:
            verdict = "untested"
        elif failed:
            verdict = "fail"
        else:
            verdict = "pass"
        rows.append({
            "step": step, "verdict": verdict, "tried": len(for_step),
            "failed": [row["name"] for row in failed],
            "detail": next((row["detail"] for row in failed if row.get("detail")), ""),
        })
    # A journey that never started reports one row outside the step list.
    for row in results:
        if row["step"] not in journey["steps"]:
            rows.insert(0, {
                "step": row["step"], "verdict": "pass" if row["ok"] else "fail",
                "tried": 1, "failed": [] if row["ok"] else [row.get("name", "")],
                "detail": row.get("detail", ""),
            })
    return rows


def report(facts, outcomes):
    lines = [
        "# lsg lsp user journeys",
        "",
        f"Garden {facts['garden']} at {facts['garden_commit']}, lsg {facts['lsg']}, the last "
        f"{facts['journals']} journals, through headless Neovim with the configuration from "
        "[[lsg/How To/Edit a Garden in Neovim]].",
        "",
        "Each journey runs on a copy of the garden with names sampled from its journals, not "
        "hand-picked. A step passes when every sampled name passes it.",
    ]
    for journey, rows, names in outcomes:
        lines += ["", f"## {journey['name']}", ""]
        sampled = ", ".join(f"`{item['name']}`" for item in names) or "no names sampled"
        lines.append(f"Names sampled: {sampled}.")
        lines += ["", "| Step | Result | Names tried |", "| --- | --- | --- |"]
        marks = {"pass": "pass", "fail": "**fail**", "untested": "untested"}
        for row in rows:
            note = ""
            if row["verdict"] == "fail" and row["failed"]:
                note = " — missed " + ", ".join(f"`{name}`" for name in row["failed"])
            lines.append(f"| {row['step']} | {marks[row['verdict']]}{note} | {row['tried']} |")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("garden", help="garden root, the folder that holds logseq/config.edn")
    parser.add_argument("--lsg", required=True, help="the lsg binary the configuration runs")
    parser.add_argument("--journals", type=int, default=30, help="how many of the latest journals to sample")
    parser.add_argument("--prefix", type=int, default=4, help="characters of a page name typed before completion")
    parser.add_argument("--sample", type=int, default=5, help="how many names of a kind to try per journey")
    parser.add_argument("--markdown", help="also write the report to this file")
    parser.add_argument("--check", action="store_true", help="exit 1 when a step fails")
    parser.add_argument("--list", action="store_true", help="print the sampled names and exit, without Neovim")
    args = parser.parse_args()

    garden = os.path.realpath(args.garden)
    if not os.path.isfile(os.path.join(garden, "logseq", "config.edn")):
        sys.exit(f"error: {garden} holds no logseq/config.edn")
    root = command_output(["git", "rev-parse", "--show-toplevel"]) or os.getcwd()
    lsg = os.path.realpath(args.lsg)

    title_format = config_value(garden, ":journal/page-title-format", "MMM do, yyyy")
    files = garden_files(garden)
    journals = sorted(
        (relative for relative in files if relative.startswith("journals") and journal_date(relative)),
        key=lambda relative: journal_date(relative),
    )[-args.journals :]
    if not journals:
        sys.exit(f"error: {garden} has no journal to sample")
    garden_index = index_garden(garden, files, title_format)
    journal_regex = journal_pattern(title_format)

    plans = [
        journey["sample"](garden_index, journals, journal_regex, args.prefix, args.sample)
        for journey in JOURNEYS
    ]

    if args.list:
        for journey, plan in zip(JOURNEYS, plans):
            print(f"{journey['name']}:")
            for kind, items in plan.items():
                names = ", ".join(item["name"] for item in items) or "(none)"
                print(f"  {kind}: {names}")
        return

    outcomes = []
    for journey, plan in zip(JOURNEYS, plans):
        names = [item for items in plan.values() for item in items]
        print(f"Running journey '{journey['name']}' on {garden}", file=sys.stderr)
        if not names:
            results = [no_names_result(journey, len(journals))]
        else:
            results = run_journey(journey, lsg, garden, journey["start"], plan, root)
        rows = tally(journey, results)
        for row in rows:
            if row["verdict"] == "fail" and row["detail"]:
                print(f"  {row['step']}: {row['detail']}", file=sys.stderr)
        outcomes.append((journey, rows, names))

    facts = {
        "garden": os.path.basename(garden),
        "garden_commit": command_output(["git", "rev-parse", "--short", "HEAD"], cwd=garden) or "no commit",
        "lsg": command_output([lsg, "version"]).removeprefix("lsg ") or "unknown",
        "journals": len(journals),
    }
    text = report(facts, outcomes)
    print(text, end="")
    if args.markdown:
        with open(args.markdown, "w", encoding="utf-8") as handle:
            handle.write(text)

    failed = any(row["verdict"] == "fail" for _, rows, _ in outcomes for row in rows)
    if args.check and failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
