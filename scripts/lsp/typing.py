#!/usr/bin/env python3
"""Type into an unsaved page of a garden one character at a time, as a person does in an
editor, and time the completion request `lsg lsp` answers after each keystroke.

Each case types its text after `- `, with the closing brackets an editor's auto-pairing adds
after the cursor. After each keystroke the script sends the change, waits until the server has
applied it, and then times one completion request at the cursor. It fails when the slowest
request, or the 95th percentile of all of them, is over its budget, both when it types every case
and when it types them all again to confirm the miss (scripts/parity/speed.py). It also reports each
keystroke's whole time, the change and the request together. The script writes no file.

Usage: typing.py --lsg <binary> [--repeats N] [--json <path>] <garden>
"""

import argparse
import json
import os
import statistics
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from perf import Server, file_uri, percentile_95  # noqa: E402

# Appended, so that this folder's perf module comes before scripts/parity/perf.py.
sys.path.append(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "parity"))
import speed  # noqa: E402

# Budgets in milliseconds for one completion request after a keystroke, as the 95th
# percentile and the slowest request, for page names and for blocks. design.md of the
# logseq-page-search change records the measurements they come from.
BUDGETS = {"page": (20.0, 50.0), "block": (50.0, 100.0)}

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


def type_case(server, uri, typed, after, version):
    """Type `typed` one character at a time after its first two, and return the completion
    times and the keystroke times in milliseconds."""
    requests, keystrokes = [], []
    start = typed.index("- ") + 2 if "\n" not in typed else typed.rindex(":: ") + 3
    for end in range(start + 1, len(typed) + 1):
        text = typed[:end]
        line = text.count("\n")
        character = len(text.encode()) - (text.rfind("\n") + 1 if line else 0)
        version += 1
        began = time.perf_counter()
        server.notify(
            "textDocument/didChange",
            {
                "textDocument": {"uri": uri, "version": version},
                "contentChanges": [{"text": text + after}],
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


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("garden", help="garden root, the folder that holds logseq/config.edn")
    parser.add_argument("--lsg", required=True, help="the lsg binary to measure")
    parser.add_argument("--repeats", type=int, default=5, help="times to type each case")
    parser.add_argument("--json", help="write the results to this JSON file")
    arguments = parser.parse_args()

    garden = os.path.abspath(arguments.garden)
    server = Server(arguments.lsg, file_uri(garden))
    uri = file_uri(garden, "pages/lsg typing check.md")
    # A page with a block, as a person types in. The first keystroke in an empty page makes it
    # a page and rebuilds the name index, which the script does not time.
    server.notify(
        "textDocument/didOpen",
        {"textDocument": {"uri": uri, "languageId": "markdown", "version": 1, "text": "- item"}},
    )
    server.request(
        "textDocument/completion",
        {"textDocument": {"uri": uri}, "position": {"line": 0, "character": 0}},
    )
    state = {"version": 1}

    def measure(_):
        results, every_request = [], {kind: [] for kind in BUDGETS}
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
        return results, every_request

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
        return failures

    # Standard output holds the report; the confirmation's lines go to standard error.
    (results, every_request), failures = speed.confirm(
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
    for failure in failures.values():
        print(f"error: {failure}", file=sys.stderr)
    if arguments.json:
        with open(arguments.json, "w") as out:
            json.dump({"cases": results, "totals": totals}, out, indent=2)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
