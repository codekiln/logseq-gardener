#!/usr/bin/env python3
#MISE description="Type into an unsaved page of a garden one character at a time after [[, #[[, #, tags:: and ((, and into a new, empty page from its first character, with a release build of lsg lsp, and fail when a completion request or a keystroke in the new page is over its time budget. Reads the garden and changes none of its files"
#USAGE arg "<garden>" help="Garden root, the folder that holds logseq/config.edn"
#USAGE flag "--repeats <count>" help="Times to type each text (default: 5)"
#USAGE flag "--json <path>" help="Also write the results as JSON"
#USAGE flag "--lsg <path>" help="Run this lsg binary instead of a release build of this checkout"
#USAGE flag "-h --help" help="Show task help"
"""Type into an unsaved page of a garden one character at a time, as a person does in an
editor, and time the completion request `lsg lsp` answers after each keystroke.

Each case types its text after `- `, with the closing brackets an editor's auto-pairing adds
after the cursor. After each keystroke the script sends the change, waits until the server has
applied it, and then times one completion request at the cursor. It fails when the slowest
request, or the 95th percentile of all of them, is over its budget, both when it types every case
and when it types them all again to confirm the miss (.mise/tasks/parity/speed.py). It also reports each
keystroke's whole time, the change and the request together.

The first case starts from a new, empty page and types its first character too, as a person
does who opens a page that has no file yet. Its first keystroke gives the page its title, and
the script also fails when a keystroke of that case takes longer than its own budget. The
script writes no file.

Usage: typing.py [--lsg <binary>] [--repeats N] [--json <path>] <garden>
"""

import argparse
import json
import os
import statistics
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from perf import PARITY, Server, file_uri, lsg_binary, percentile_95  # noqa: E402

# Appended, so that this folder's perf module comes before .mise/tasks/parity/perf.py.
sys.path.append(PARITY)
import speed  # noqa: E402

# Budgets in milliseconds for one completion request after a keystroke, as the 95th
# percentile and the slowest request, for page names and for blocks. design.md of the
# logseq-page-search change records the measurements they come from.
BUDGETS = {"page": (20.0, 50.0), "block": (50.0, 100.0)}

# The budget in milliseconds for each keystroke's whole time in a new, empty page: the change
# and the completion request together. The first keystroke gives the page its title.
EMPTY_PAGE_KEYSTROKE = 50.0

# The case typed into a new, empty page from its first character, with the brackets an
# editor's auto-pairing adds after the cursor as each `[` is typed.
EMPTY_PAGE = ("empty page, [[ page", "page", "- [[mise file task")

# The completion contexts, each with what it completes, the text typed and the text an editor
# adds after it.
CASES = [
    ("[[ page", "page", "- [[mise file task", "]]"),
    ("[[ page", "page", "- [[logseq query", "]]"),
    ("[[ page", "page", "- [[the", ""),
    ("[[ page", "page", "- ### [[AI/Sov", "]]"),
    ("#[[ tag", "page", "- #[[mise file task", "]]"),
    ("# tag", "page", "- #logseq", ""),
    ("key:: value", "page", "- item\n  tags:: mise file task", ""),
    ("(( block", "block", "- ((how to", "))"),
]


def type_case(server, uri, typed, after, version, start=None):
    """Type `typed` one character at a time after its first `start` characters, by default
    after `- ` or `:: `, and return the completion times and the keystroke times in
    milliseconds. `after` is the text after the cursor, or a function of the typed text that
    returns it."""
    requests, keystrokes = [], []
    if start is None:
        start = typed.index("- ") + 2 if "\n" not in typed else typed.rindex(":: ") + 3
    for end in range(start + 1, len(typed) + 1):
        text = typed[:end]
        closing = after(text) if callable(after) else after
        line = text.count("\n")
        character = len(text.encode()) - (text.rfind("\n") + 1 if line else 0)
        version += 1
        began = time.perf_counter()
        server.notify(
            "textDocument/didChange",
            {
                "textDocument": {"uri": uri, "version": version},
                "contentChanges": [{"text": text + closing}],
            },
        )
        # A request at the start of the page, which the server answers at once, shows that
        # the change has been applied.
        server.request(
            "textDocument/completion",
            {"textDocument": {"uri": uri}, "position": {"line": 0, "character": 0}},
        )
        elapsed, answer = server.timed(
            "textDocument/completion",
            {"textDocument": {"uri": uri}, "position": {"line": line, "character": character}},
        )
        keystrokes.append((time.perf_counter() - began) * 1000)
        if "error" in answer:
            sys.exit(f"error: completion after {text!r} failed: {answer['error']['message']}")
        requests.append(elapsed)
    return requests, keystrokes, version


def open_page(server, uri, text):
    """Open a page and wait until the server has read it."""
    server.notify(
        "textDocument/didOpen",
        {"textDocument": {"uri": uri, "languageId": "markdown", "version": 1, "text": text}},
    )
    server.request(
        "textDocument/completion",
        {"textDocument": {"uri": uri}, "position": {"line": 0, "character": 0}},
    )


def type_empty_pages(server, garden, repeats, first):
    """Type EMPTY_PAGE into a new, empty page once per repeat, each time in a page of its
    own numbered from `first`, and return the completion times and the keystroke times in
    milliseconds."""
    requests, keystrokes = [], []
    for repeat in range(first, first + repeats):
        uri = file_uri(garden, f"pages/lsg typing check new page {repeat}.md")
        open_page(server, uri, "")
        times, whole, _ = type_case(
            server, uri, EMPTY_PAGE[2], lambda text: "]" * min(text.count("["), 2), 1, start=0
        )
        requests += times
        keystrokes += whole
        server.notify("textDocument/didClose", {"textDocument": {"uri": uri}})
    return requests, keystrokes


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("garden", help="garden root, the folder that holds logseq/config.edn")
    parser.add_argument("--lsg", help="the lsg binary to measure (default: a release build of this checkout)")
    parser.add_argument("--repeats", type=int, default=5, help="times to type each case")
    parser.add_argument("--json", help="write the results to this JSON file")
    arguments = parser.parse_args()

    garden = os.path.abspath(arguments.garden)
    server = Server(lsg_binary(arguments.lsg), file_uri(garden))
    # A page with a block, as a person types in.
    uri = file_uri(garden, "pages/lsg typing check.md")
    open_page(server, uri, "- item")
    state = {"version": 1, "new_pages": 0}

    def measure(_):
        results, every_request = [], {kind: [] for kind in BUDGETS}
        context, kind, typed = EMPTY_PAGE
        requests, keystrokes = type_empty_pages(server, garden, arguments.repeats, state["new_pages"])
        state["new_pages"] += arguments.repeats
        every_request[kind] += requests
        empty_slowest = max(keystrokes)
        results.append(
            {
                "context": context,
                "completes": kind,
                "typed": typed + "|]]",
                "request_p95": percentile_95(requests),
                "request_slowest": max(requests),
                "request_median": statistics.median(requests),
                "keystroke_slowest": empty_slowest,
            }
        )
        for context, kind, typed, after in CASES:
            requests, keystrokes = [], []
            for _ in range(arguments.repeats):
                times, whole, state["version"] = type_case(server, uri, typed, after, state["version"])
                requests += times
                keystrokes += whole
            every_request[kind] += requests
            results.append(
                {
                    "context": context,
                    "completes": kind,
                    "typed": typed + "|" + after,
                    "request_p95": percentile_95(requests),
                    "request_slowest": max(requests),
                    "request_median": statistics.median(requests),
                    "keystroke_slowest": max(keystrokes),
                }
            )
        return results, every_request, empty_slowest

    def judge(measurement):
        failures = {}
        for kind, (budget_p95, budget_slowest) in BUDGETS.items():
            requests = measurement[1][kind]
            p95, slowest = percentile_95(requests), max(requests)
            if p95 > budget_p95 or slowest > budget_slowest:
                failures[kind] = (
                    f"completing {kind}s: 95th percentile {p95:.1f} ms, slowest {slowest:.1f} ms, "
                    f"over its budget of {budget_p95:.0f} ms and {budget_slowest:.0f} ms"
                )
        if measurement[2] > EMPTY_PAGE_KEYSTROKE:
            failures["empty page"] = (
                f"typing into a new, empty page: slowest keystroke {measurement[2]:.1f} ms, "
                f"over its budget of {EMPTY_PAGE_KEYSTROKE:.0f} ms"
            )
        return failures

    # Standard output holds the report; the confirmation's lines go to standard error.
    (results, every_request, empty_slowest), failures = speed.confirm(
        measure, judge, log=lambda line: print(line, file=sys.stderr)
    )
    server.stop()

    print("| Context | Typed | Median | 95th percentile | Slowest | Slowest keystroke |")
    print("| --- | --- | --- | --- | --- | --- |")
    for row in results:
        print(
            f"| {row['context']} | `{row['typed']!r}` | {row['request_median']:.1f} ms | "
            f"{row['request_p95']:.1f} ms | {row['request_slowest']:.1f} ms | "
            f"{row['keystroke_slowest']:.1f} ms |"
        )
    totals = {}
    print()
    for kind, (budget_p95, budget_slowest) in BUDGETS.items():
        p95, slowest = percentile_95(every_request[kind]), max(every_request[kind])
        totals[kind] = {"p95": p95, "slowest": slowest, "budget_p95": budget_p95, "budget_slowest": budget_slowest}
        print(
            f"Completing {kind}s: 95th percentile {p95:.1f} ms (budget {budget_p95:.0f} ms), "
            f"slowest {slowest:.1f} ms (budget {budget_slowest:.0f} ms)."
        )
    totals["empty_page_keystroke"] = {"slowest": empty_slowest, "budget": EMPTY_PAGE_KEYSTROKE}
    print(
        f"Typing into a new, empty page: slowest keystroke {empty_slowest:.1f} ms "
        f"(budget {EMPTY_PAGE_KEYSTROKE:.0f} ms)."
    )
    for failure in failures.values():
        print(f"error: {failure}", file=sys.stderr)
    if arguments.json:
        with open(arguments.json, "w") as out:
            json.dump({"cases": results, "totals": totals}, out, indent=2)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
