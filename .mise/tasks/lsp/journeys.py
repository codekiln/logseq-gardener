#!/usr/bin/env python3
#MISE description="Run user journeys in headless Neovim with the documented configuration against lsg lsp on a copy of a garden, with names sampled from its latest journals"
#USAGE arg "<garden>" help="Garden to copy and sample names from, the folder that holds logseq/config.edn"
#USAGE flag "--per-kind <count>" help="Names to sample of each kind (default: 3)"
#USAGE flag "--seed <number>" help="Seed for the sample, so a run can be repeated (default: 1)"
#USAGE flag "--json <path>" help="Also write every step's result as JSON"
#USAGE flag "--markdown <path>" help="Also write the report to this file"
#USAGE flag "--check" help="Exit 1 when a checked step fails"
#USAGE flag "--lsg <path>" help="Run this lsg binary instead of a release build of this checkout"
#USAGE flag "--journals <count>" help="How many of the latest journals to sample names from (default: 30)"
#USAGE flag "--prefix <count>" help="Characters of a name's last part typed after [[ (default: 4)"
#USAGE flag "-h --help" help="Show task help"
"""Run user journeys in headless Neovim against `lsg lsp` on a copy of a real garden.

A journey is a workflow a person does in Neovim, such as linking a page they already link to,
broken into steps. Each journey is a Lua script in tests/journeys/ that runs with lsg's Neovim
plugin from this checkout and its defaults. The names a journey uses are sampled
from the garden's latest journals, a few of each kind (a page with a file, an alias, a
journal, a namespace parent only, a tag only, a link only), so the journeys meet the cases a
real garden holds rather than hand-picked ones. The garden is copied to a temporary folder
first, so the journeys can write to it.

Usage: journeys.py <garden> [--lsg <binary>] [--per-kind N] [--seed N] [--json PATH] [--markdown PATH] [--check]
"""

import argparse
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import replay  # noqa: E402
from perf import ROOT, command_output, garden_files, lsg_binary  # noqa: E402

JOURNEYS = os.path.join(ROOT, "tests", "journeys")
# Journeys in the order the report lists them: (script, title).
SCRIPTS = [
    ("link_a_page.lua", "Link a page I already link to, then follow the link"),
    ("namespace_hierarchy.lua", "See the pages under a namespace, then go to one"),
    ("write_a_task.lua", "Write a task in today's journal, then finish it"),
    ("rename_a_page.lua", "Rename a page from a link, and see its links follow"),
    ("tag_a_block.lua", "Tag a block with a tag the garden uses, then follow the tag"),
    ("reference_a_block.lua", "Reference a block with ((, then follow the reference"),
]
# A page renamed in the rename journey is linked at most this often in the garden, so one
# rename rewrites a bounded number of files.
RENAME_MAX_LINKS = 50
RENAME_SUFFIX = " Renamed"
# The task text when the latest journals write no task.
DEFAULT_TASK = "Write the journey notes"
TASK_LINE = re.compile(r"^\s*- (?:LATER|NOW|TODO|DOING|DONE|WAITING|CANCELED|CANCELLED) (\S.*?)\s*$")
# How many pages under a namespace the hover lists before it says how many more there are.
HOVER_HIERARCHY_ROWS = 20
# Steps that report how well the server ranks a name without failing `--check`: a person who
# does not see the page after a few characters types more.
REPORT_ONLY = {"the menu shows the page after its first characters", "the menu shows the block after its first three words"}
LINKED_KINDS = ["page with a file", "alias", "journal", "namespace parent only", "tag only", "link only"]


def init_lua(path):
    """lsg's Neovim plugin from the checkout with its defaults, as a person who installs it gets it."""
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(
            f"vim.opt.runtimepath:prepend({json.dumps(ROOT)})\n"
            'vim.cmd.runtime("plugin/lsg.lua")\n'
            'require("lsg").setup()\n'
        )


def sample_tasks(garden, journals, count, seed):
    """Task texts the latest journals write, without their markers, in a repeatable order, or
    one stand-in text when they write none, with the garden's workflow and time tracking."""
    texts = set()
    for relative in journals:
        with open(os.path.join(garden, relative), encoding="utf-8") as handle:
            for line in handle:
                match = TASK_LINE.match(line)
                # A slash in the text could open the slash menu before the `/todo` typed after it.
                if match and "/" not in match.group(1):
                    texts.add(match.group(1))
    chosen = random.Random(seed).sample(sorted(texts), min(count, len(texts))) if texts else [DEFAULT_TASK]
    workflow = replay.config_value(garden, ":preferred-workflow", ":now")
    tracking = replay.config_value(garden, ":feature/enable-timetracking?", "true")
    return {
        "samples": chosen,
        "first_marker": "TODO" if "todo" in workflow.lower() else "LATER",
        "time_tracking": tracking != "false",
        "workflow": workflow,
    }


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


def under(name, garden_index):
    """The names under the namespace `name` in the order the hover lists them: every page
    title and linked name below it, with their namespace parents, sorted segment by segment."""
    prefix = replay.key(name) + "/"
    rows = set()
    for known in garden_index["titles"] | garden_index["linked"] | garden_index["parents"]:
        if known.startswith(prefix):
            parts = known.split("/")
            depth = len(prefix.split("/")) - 1
            rows.update("/".join(parts[:end]) for end in range(depth + 1, len(parts) + 1))
    return sorted(rows, key=lambda row: row.split("/"))


def sample_tags(garden_index, journal_regex, count, seed):
    """Names the garden writes as a tag, after `#` or in a `tags::` value, in any file, in a
    repeatable order: the latest journals write few tags, so the sample reads the whole garden."""
    names = {}
    for occurrences in garden_index["occurrences"].values():
        for place_kind, name, *_ in occurrences:
            if place_kind not in ("#", "#[[", "tags::") or not name or name[0].isspace():
                continue
            kind = replay.classify(name, place_kind, garden_index, journal_regex)
            if kind != "journal":
                names.setdefault(replay.key(name), (name, kind))
    chosen = random.Random(seed).sample(sorted(names), min(count, len(names)))
    return [{"name": names[k][0], "kind": names[k][1], "has_file": names[k][1] in ("page with a file", "alias")}
            for k in chosen]  # fmt: skip


def garden_blocks(garden, files):
    """Each block of the garden's files: (path, line, first-line text, its id or None)."""
    blocks = []
    for relative in files:
        lines = replay.read(garden, relative).split("\n")
        for number, line in enumerate(lines):
            bullet = replay.BULLET.match(line)
            if not bullet or not line.lstrip().startswith("-"):
                continue
            indent = len(bullet.group(1).expandtabs(2))
            block_id = None
            for below in lines[number + 1 :]:
                if replay.BULLET.match(below) and below.lstrip().startswith("-"):
                    break
                found = replay.ID_PROPERTY.match(below)
                if found and len(found.group(1).expandtabs(2)) > indent:
                    block_id = found.group(2).lower()
            blocks.append((relative, number, bullet.group(2).strip(), block_id))
    return blocks


def typable_block(text):
    """Whether a person would find a block by its first words: plain text of at least three
    words, not a property, a code fence, a quote, a table, a macro or another reference."""
    if re.match(r"^(\S+::|```|>|\||\{\{)", text) or "((" in text or "::" in text:
        return False
    return len(replay.block_words(text, 99).split()) >= 3


def sample_blocks(garden, files, journals, garden_index, count, seed):
    """Blocks to reference: blocks with an id that the garden references and that no other block
    shares, and blocks of the latest journals that have no id, in a repeatable order."""
    blocks = garden_blocks(garden, files)
    by_id = defaultdict(list)
    for block in blocks:
        if block[3]:
            by_id[block[3]].append(block)
    referenced = {name for found in garden_index["occurrences"].values() for kind, name, *_ in found if kind == "(("}
    with_id = sorted(
        by_id[name][0] for name in referenced if len(by_id.get(name, [])) == 1 and typable_block(by_id[name][0][2])
    )
    recent = set(journals)
    without_id = sorted(block for block in blocks if block[0] in recent and not block[3] and typable_block(block[2]))
    rng = random.Random(seed)
    chosen = [(block, "block with an id") for block in rng.sample(with_id, min(count, len(with_id)))]
    chosen += [(block, "block without an id") for block in rng.sample(without_id, min(count, len(without_id)))]
    return [
        {"name": replay.block_words(text, 8), "kind": kind, "path": path, "line": line,
         # The server collapses runs of spaces in the text it offers, so the sample does too.
         "text": " ".join(text.split()),
         "words": replay.block_words(text, 99).split(), "id": block_id}
        for (path, line, text, block_id), kind in chosen
    ]  # fmt: skip


def sample_renames(journals, garden_index, journal_regex, count, seed):
    """Pages with a file that the latest journals link and that the garden links at most
    RENAME_MAX_LINKS times, in a repeatable order, each with the name to rename it to."""
    linked = Counter()
    for occurrences in garden_index["occurrences"].values():
        for _, name, *_ in occurrences:
            linked[replay.key(name)] += 1
    names = {}
    for relative in journals:
        for place_kind, name, *_ in garden_index["occurrences"][relative]:
            if place_kind == "[[" and replay.classify(name, place_kind, garden_index, journal_regex) == "page with a file":
                if linked[replay.key(name)] <= RENAME_MAX_LINKS:
                    names.setdefault(replay.key(name), name)
    # A page under another sampled page would move with that page's rename, so the sample
    # leaves out names on the same namespace path as one it took.
    chosen = []
    for name in random.Random(seed).sample(sorted(names.values(), key=replay.key), len(names)):
        if len(chosen) == count:
            break
        if not any(replay.key(name + "/").startswith(replay.key(taken + "/"))
                   or replay.key(taken + "/").startswith(replay.key(name + "/")) for taken in chosen):  # fmt: skip
            chosen.append(name)
    return [{"name": name, "new_name": name + RENAME_SUFFIX} for name in chosen]


def sample_namespaces(journals, garden_index, count, seed, with_files=False):
    """Namespaces the latest journals link, or whose pages they link, that have pages under them, in a repeatable order,
    each with the first page under it and, when one is in the hover's rows, a page that only
    links name. With `with_files`, the garden sets `:lsg/hierarchy-rows :with-files`: the hover
    lists only the pages with a file, each labelled by its path below the namespace, so the
    journey expects the first of those and no page that only links name."""
    found = {}
    for relative in journals:
        for place_kind, name, *_ in garden_index["occurrences"][relative]:
            if place_kind != "[[":
                continue
            # A link names its namespace parents too: `[[Fruit/Apple]]` leads to `Fruit`.
            parts = name.split("/")
            for end in range(len(parts), 0, -1):
                namespace = "/".join(parts[:end])
                if replay.key(namespace) not in found:
                    rows = under(namespace, garden_index)
                    if with_files and not any(row in garden_index["titles"] for row in rows):
                        continue
                    if rows:
                        found[replay.key(namespace)] = (namespace, rows)
    chooser = random.Random(seed)
    chosen = []
    for key in chooser.sample(sorted(found), min(count, len(found))):
        name, rows = found[key]
        first = rows[0]
        if with_files:
            # Completion lists every page under the namespace whatever the setting; only the
            # hover's rows follow it.
            listed = next(row for row in rows if row in garden_index["titles"])
            label, link_only = listed[len(replay.key(name)) + 1 :], None
        else:
            shown = rows[:HOVER_HIERARCHY_ROWS]
            link_only = next(
                (row for row in shown if row in garden_index["linked"] and row not in garden_index["titles"]
                 and row not in garden_index["aliases"]), None,
            )  # fmt: skip
            label = first.rsplit("/", 1)[-1]
        chosen.append({
            "name": name,
            "kind": "namespace",
            "first_name": first,
            "first": label,
            "link_only": link_only.rsplit("/", 1)[-1] if link_only else None,
            "has_file": replay.key(name) in garden_index["titles"],
            # With :with-files the rows are the pages with a file: titles, and aliases, whose
            # page is the file that declares them.
            "rows": sum(row in garden_index["titles"] or row in garden_index["aliases"] for row in rows)
            if with_files else len(rows),
        })  # fmt: skip
    return chosen


def run_script(path):
    """An Ex command that runs a journey script and quits Neovim with an error status when the
    script raises, because a Lua error in `-c` leaves headless Neovim waiting."""
    return (
        f"lua local ok, err = pcall(dofile, {json.dumps(path)}) "
        "if not ok then io.stderr:write(tostring(err) .. '\\n') vim.cmd('cquit 1') end"
    )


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
    parser.add_argument("--lsg", help="the lsg binary to run (default: a release build of this checkout)")
    parser.add_argument("--journals", type=int, default=30, help="how many of the latest journals to sample names from")
    parser.add_argument("--per-kind", type=int, default=3, help="names to sample of each kind")
    parser.add_argument("--seed", type=int, default=1, help="seed for the sample, so a run can be repeated")
    parser.add_argument("--prefix", type=int, default=4, help="characters of a name's last part typed after [[")
    parser.add_argument("--json", help="also write every step's result as JSON")
    parser.add_argument("--markdown", help="also write the report to this file")
    parser.add_argument("--check", action="store_true", help="exit 1 when a step fails")
    args = parser.parse_args()
    # The checks name today's journal and then have lsg or Neovim open it, so keep the whole run on
    # one date: noon-time-zone says why.
    noon = os.path.join(ROOT, ".mise", "tasks", "nvim", "noon-time-zone")
    os.environ["TZ"] = subprocess.run([noon], capture_output=True, text=True, check=True).stdout.strip()
    time.tzset()

    garden = os.path.realpath(args.garden)
    if not os.path.isfile(os.path.join(garden, "logseq", "config.edn")):
        sys.exit(f"error: {garden} holds no logseq/config.edn")
    lsg = lsg_binary(args.lsg)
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
    hierarchy_rows = replay.config_value(garden, ":lsg/hierarchy-rows", ":logseq")
    tags = sample_tags(garden_index, replay.journal_pattern(title_format), args.per_kind, args.seed)
    renames = sample_renames(journals, garden_index, replay.journal_pattern(title_format), args.per_kind, args.seed)
    tasks = sample_tasks(garden, journals, args.per_kind, args.seed)
    namespaces = sample_namespaces(journals, garden_index, 2 * args.per_kind, args.seed, hierarchy_rows == ":with-files")
    blocks = sample_blocks(garden, files, journals, garden_index, args.per_kind, args.seed)

    journeys = []
    with tempfile.TemporaryDirectory(prefix="lsg-journeys-") as work:
        init = os.path.join(work, "init.lua")
        init_lua(init)
        samples = os.path.join(work, "samples.json")
        with open(samples, "w", encoding="utf-8") as handle:
            json.dump(names, handle)
        namespace_samples = os.path.join(work, "namespaces.json")
        with open(namespace_samples, "w", encoding="utf-8") as handle:
            json.dump(namespaces, handle)
        tag_samples = os.path.join(work, "tags.json")
        with open(tag_samples, "w", encoding="utf-8") as handle:
            json.dump(tags, handle)
        rename_samples = os.path.join(work, "renames.json")
        with open(rename_samples, "w", encoding="utf-8") as handle:
            json.dump(renames, handle)
        task_samples = os.path.join(work, "tasks.json")
        with open(task_samples, "w", encoding="utf-8") as handle:
            json.dump(tasks, handle)
        block_samples = os.path.join(work, "blocks.json")
        with open(block_samples, "w", encoding="utf-8") as handle:
            json.dump(blocks, handle)
        env = dict(os.environ, PATH=os.path.dirname(lsg) + os.pathsep + os.environ["PATH"],
                   LSG_JOURNEY_SAMPLES=samples, LSG_JOURNEY_NAMESPACES=namespace_samples,
                   LSG_JOURNEY_TASKS=task_samples, LSG_JOURNEY_RENAMES=rename_samples,
                   LSG_JOURNEY_TAGS=tag_samples, LSG_JOURNEY_BLOCKS=block_samples)  # fmt: skip
        for script, title in SCRIPTS:
            results_path = os.path.join(work, script + ".json")
            env["LSG_JOURNEY_RESULTS"] = results_path
            print(f"Journey: {title}", file=sys.stderr)
            # Each journey types into a fresh copy, so one journey's edits, such as a rename,
            # do not change the names another journey looks for.
            copy = os.path.join(work, "garden-" + script.removesuffix(".lua"))
            copy_garden(garden, copy)
            subprocess.run(
                ["nvim", "--headless", "-n", "-i", "NONE", "-u", init, journals[-1], "-c", run_script(os.path.join(JOURNEYS, script))],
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
        "Namespaces": f"{len(namespaces)} with pages under them that the same journals link, or whose pages they link",
        "Hierarchy rows": hierarchy_rows,
        "Tags": f"{len(tags)} names the garden writes as a tag, after # or in a tags:: value",
        "Renames": f"{len(renames)} pages with a file that the same journals link and the garden links at most "
        f"{RENAME_MAX_LINKS} times, each to its name and `{RENAME_SUFFIX.strip()}`",
        "Tasks": f"{len(tasks['samples'])} from the same journals, workflow {tasks['workflow']}, "
        f"time tracking {'on' if tasks['time_tracking'] else 'off'}",
        "Blocks": f"{sum(b['kind'] == 'block with an id' for b in blocks)} with an id that the garden references, "
        f"{sum(b['kind'] == 'block without an id' for b in blocks)} without an id from the same journals",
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
