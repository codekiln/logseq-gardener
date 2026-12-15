#!/usr/bin/env python3
"""Run user journeys in headless Neovim against `lsg lsp` on a copy of a real garden.

A journey is a workflow a person does in Neovim, such as linking a page they already link to,
broken into steps. Each journey is a Lua script in tests/journeys/ that runs with the Neovim
configuration from lsg/How To/Edit a Garden in Neovim. The names a journey uses are sampled
from the garden's latest journals, a few of each kind (a page with a file, an alias, a
journal, a namespace parent only, a tag only, a link only), so the journeys meet the cases a
real garden holds rather than hand-picked ones. The garden is copied to a temporary folder
first, so the journeys can write to it.

Usage: journeys.py <garden> --lsg <binary> [--per-kind N] [--seed N] [--json PATH] [--markdown PATH] [--check]
"""
import argparse
import json
import os
import random
import shutil
import subprocess
import sys
import tempfile
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import replay  # noqa: E402
from perf import command_output, garden_files  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GUIDE = os.path.join(ROOT, "logseq-gardener-docs", "pages", "lsg___How To___Edit a Garden in Neovim.md")
JOURNEYS = os.path.join(ROOT, "tests", "journeys")
# Journeys in the order the report lists them: (script, title).
SCRIPTS = [("link_a_page.lua", "Link a page I already link to, then follow the link")]
# Steps that report how well the server ranks a name without failing `--check`: a person who
# does not see the page after a few characters types more.
REPORT_ONLY = {"the menu shows the page after its first characters"}
LINKED_KINDS = ["page with a file", "alias", "journal", "namespace parent only", "tag only", "link only"]


def lua_blocks(path):
    """The lua code blocks of a Logseq page, without the outline indentation."""
    lines = open(path, encoding="utf-8").read().split("\n")
    at = 0
    while True:
        start = next((i for i in range(at, len(lines)) if lines[i].strip() in ("- ```lua", "```lua")), None)
        if start is None:
            return
        end = next(i for i in range(start + 1, len(lines)) if lines[i].strip() == "```")
        indent = len(lines[end]) - len(lines[end].lstrip())
        yield "\n".join(line[indent:] for line in lines[start + 1 : end])
        at = end + 1


def init_lua(path):
    """The guide's configuration and its journal command, as a person would copy them."""
    blocks = list(lua_blocks(GUIDE))
    config = next(block for block in blocks if "vim.lsp.enable" in block)
    journal = next(block for block in blocks if "lsg.openJournal" in block)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(config + "\n" + journal + "\n")


def sample(garden, journals, garden_index, journal_regex, per_kind, seed, prefix):
    """A few names of each kind that the latest journals link, in a repeatable order."""
    by_kind = defaultdict(dict)
    for relative in journals:
        for place_kind, name, *_ in garden_index["occurrences"][relative]:
            if place_kind != "[[":
                continue
            kind = replay.classify(name, place_kind, garden_index, journal_regex)
            by_kind[kind].setdefault(replay.key(name), name)
    chooser = random.Random(seed)
    chosen = []
    for kind in LINKED_KINDS:
        names = sorted(by_kind[kind].values(), key=replay.key)
        for name in chooser.sample(names, min(per_kind, len(names))):
            chosen.append({
                "name": name,
                "kind": kind,
                "typed": replay.typed_start(name, prefix),
                "has_file": kind in ("page with a file", "alias"),
            })  # fmt: skip
    return chosen


def copy_garden(garden, target):
    for part in ("logseq", "pages", "journals"):
        source = os.path.join(garden, part)
        if os.path.isdir(source):
            shutil.copytree(source, os.path.join(target, part), ignore=shutil.ignore_patterns(".*"))


def markdown(facts, journeys):
    lines = ["# lsg lsp journeys", ""]
    lines += [f"- {label}: {value}" for label, value in facts.items()]
    for title, steps, results in journeys:
        lines += ["", f"## {title}", "", "| Step | Passed | Failed |", "| --- | ---: | ---: |"]
        for step in steps:
            rows = [row for row in results if row["step"] == step]
            passed = sum(row["passed"] for row in rows)
            label = f"{step} (reported, not checked)" if step in REPORT_ONLY else step
            lines.append(f"| {label} | {passed} | {len(rows) - passed} |")
        failures = [row for row in results if not row["passed"]]
        if failures:
            lines += ["", "Failures:", ""]
            lines += [f"- {row['step']}: `{row['name']}` ({row['kind']}): {row['detail']}" for row in failures]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("garden", help="garden root, the folder that holds logseq/config.edn")
    parser.add_argument("--lsg", required=True, help="the lsg binary to run")
    parser.add_argument("--journals", type=int, default=30, help="how many of the latest journals to sample names from")
    parser.add_argument("--per-kind", type=int, default=3, help="names to sample of each kind")
    parser.add_argument("--seed", type=int, default=1, help="seed for the sample, so a run can be repeated")
    parser.add_argument("--prefix", type=int, default=4, help="characters of a name's last part typed after [[")
    parser.add_argument("--json", help="also write every step's result as JSON")
    parser.add_argument("--markdown", help="also write the report to this file")
    parser.add_argument("--check", action="store_true", help="exit 1 when a step fails")
    args = parser.parse_args()

    garden = os.path.realpath(args.garden)
    if not os.path.isfile(os.path.join(garden, "logseq", "config.edn")):
        sys.exit(f"error: {garden} holds no logseq/config.edn")
    lsg = os.path.realpath(args.lsg)
    title_format = replay.config_value(garden, ":journal/page-title-format", "MMM do, yyyy")
    files = garden_files(garden)
    journals = sorted(
        (relative for relative in files if relative.startswith("journals") and replay.journal_date(relative)),
        key=replay.journal_date,
    )[-args.journals :]
    if not journals:
        sys.exit(f"error: {garden} has no journal to sample names from")
    garden_index = replay.index_garden(garden, files, title_format)
    names = sample(
        garden, journals, garden_index, replay.journal_pattern(title_format), args.per_kind, args.seed, args.prefix
    )

    journeys = []
    with tempfile.TemporaryDirectory(prefix="lsg-journeys-") as work:
        copy = os.path.join(work, "garden")
        copy_garden(garden, copy)
        init = os.path.join(work, "init.lua")
        init_lua(init)
        samples = os.path.join(work, "samples.json")
        with open(samples, "w", encoding="utf-8") as handle:
            json.dump(names, handle)
        env = dict(os.environ, PATH=os.path.dirname(lsg) + os.pathsep + os.environ["PATH"],
                   LSG_JOURNEY_SAMPLES=samples)  # fmt: skip
        for script, title in SCRIPTS:
            results_path = os.path.join(work, script + ".json")
            env["LSG_JOURNEY_RESULTS"] = results_path
            print(f"Journey: {title} ({len(names)} names)", file=sys.stderr)
            subprocess.run(
                ["nvim", "--headless", "-n", "-i", "NONE", "-u", init, journals[-1], "-c", f"luafile {os.path.join(JOURNEYS, script)}"],
                cwd=copy, env=env, timeout=900, check=False, stdout=subprocess.DEVNULL,
            )  # fmt: skip
            results = json.load(open(results_path, encoding="utf-8")) if os.path.exists(results_path) else []
            steps = list(dict.fromkeys(row["step"] for row in results))
            journeys.append((title, steps, results))

    facts = {
        "Garden": os.path.basename(garden),
        "Garden commit": command_output(["git", "rev-parse", "--short", "HEAD"], cwd=garden) or "no commit",
        "lsg": command_output([lsg, "version"]).removeprefix("lsg ") or "unknown",
        "Names": f"{len(names)}, up to {args.per_kind} of each kind from the latest {len(journals)} journals, seed {args.seed}",
    }
    report = markdown(facts, journeys)
    print(report)
    if args.markdown:
        open(args.markdown, "w", encoding="utf-8").write(report)
    if args.json:
        rows = [dict(row, journey=title) for title, _, results in journeys for row in results]
        json.dump({"facts": facts, "results": rows}, open(args.json, "w", encoding="utf-8"), indent=2, ensure_ascii=False)
    failed = any(
        not row["passed"] and row["step"] not in REPORT_ONLY for _, _, results in journeys for row in results
    )
    empty = any(not results for _, _, results in journeys)
    return 1 if args.check and (failed or empty) else 0


if __name__ == "__main__":
    sys.exit(main())
