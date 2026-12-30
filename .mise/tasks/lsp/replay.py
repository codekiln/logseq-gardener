#!/usr/bin/env python3
#MISE description="Replay a garden's latest journals against lsg lsp with a release build: completion, definition and hover for each page link, tag, tags:: value and block reference, with the misses by kind of name. Reads the garden and changes none of its files"
#USAGE arg "<garden>" help="Garden root, the folder that holds logseq/config.edn"
#USAGE flag "--journals <count>" help="How many of the latest journals to replay (default: 30)"
#USAGE flag "--prefix <count>" help="Characters of a page name's last part typed before completion (default: 4)"
#USAGE flag "--json <path>" help="Also write every name and its results as JSON"
#USAGE flag "--markdown <path>" help="Also write the report as Markdown"
#USAGE flag "--check" help="Exit 1 when anything is missed"
#USAGE flag "--logseq-menu" help="Read the Logseq 0.10.15 desktop app's [[ menu for each completion miss, as parity:menu does, and leave out the misses Logseq shares"
#USAGE flag "--lsg <path>" help="Run this lsg binary instead of a release build of this checkout"
#USAGE flag "--words <count>" help="Words of a block typed after (( (default: 3)"
#USAGE flag "--top <count>" help="How many completion items count as found (default: 10)"
#USAGE flag "-h --help" help="Show task help"
"""Replay a garden's recent journals against `lsg lsp` and report what it misses.

For every page link, tag, `tags::` value and block reference in the garden's last journals,
the script types the start of the name into an unsaved buffer and asks for completion, then
asks for definition and hover at the place in the journal. A name the author wrote exists,
so each empty answer, and each completion that leaves the name out of the first items, is a
miss. The misses are grouped by the kind of name: a page with a file, an alias, a journal, a
namespace parent with no file, a name only tags write, a name only links write, and blocks.

The script reads the garden and writes none of its files.

Usage: replay.py [--lsg <binary>] [--journals N] [--prefix N] [--top N] [--json <file>]
                 [--markdown <file>] [--check] <garden>
"""

import argparse
import datetime
import json
import os
import re
import sys
import urllib.parse
from collections import Counter, defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from perf import PARITY, Server, command_output, file_uri, garden_files, lsg_binary  # noqa: E402

PAGE_LINK = re.compile(r"(#?)\[\[([^\[\]\n]+)\]\]")
TAG = re.compile(r"(?:^|(?<=\s))#([^\s#\[\],;()\"'`]+)")
BLOCK_REFERENCE = re.compile(r"\(\(([0-9a-fA-F]{8}-[0-9a-fA-F-]{27})\)\)")
TAGS_PROPERTY = re.compile(r"^([ \t]*(?:- )?)tags::[ \t]*(.*)$", re.IGNORECASE)
ALIAS_PROPERTY = re.compile(r"^[ \t]*(?:- )?alias(?:es)?::[ \t]*(.*)$", re.IGNORECASE)
TITLE_PROPERTY = re.compile(r"^[ \t]*(?:- )?title::[ \t]*(.+)$", re.IGNORECASE)
ID_PROPERTY = re.compile(r"^([ \t]*)id::[ \t]*([0-9a-fA-F]{8}-[0-9a-fA-F-]{27})[ \t]*$")
INLINE_CODE = re.compile(r"`[^`\n]*`")
# A Markdown link's label, where the parser reads no tag.
LINK_LABEL = re.compile(r"\[([^\[\]\n]*)\]\((?!\()[^)\n]*\)")
BULLET = re.compile(r"^([ \t]*)- ?(.*)$")

# The kinds of name, in the order the report lists them. A name takes the first kind that fits.
KINDS = ["journal", "page with a file", "alias", "namespace parent only", "tag only", "link only", "block"]
CAPABILITIES = ["completion", "completion, full name", "definition", "hover"]
SEVERITY = {"completion": 1, "completion, full name": 3, "definition": 3, "hover": 2}

MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August",
          "September", "October", "November", "December"]  # fmt: skip
DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]


def key(name):
    return " ".join(name.split()).lower()


def ordinal(day):
    suffix = "th" if 11 <= day % 100 <= 13 else {1: "st", 2: "nd", 3: "rd"}.get(day % 10, "th")
    return f"{day}{suffix}"


DATE_TOKEN = re.compile(r"yyyy|MMMM|MMM|MM|M|do|dd|d|EEEE|EEE|E")


def journal_title(date, pattern):
    """A journal's title in Logseq's `:journal/page-title-format`, for the common tokens."""
    values = {
        "yyyy": f"{date.year:04}", "MMMM": MONTHS[date.month - 1], "MMM": MONTHS[date.month - 1][:3],
        "MM": f"{date.month:02}", "M": str(date.month), "do": ordinal(date.day),
        "dd": f"{date.day:02}", "d": str(date.day), "EEEE": DAYS[date.weekday()],
        "EEE": DAYS[date.weekday()][:3], "E": DAYS[date.weekday()][:3],
    }  # fmt: skip
    return DATE_TOKEN.sub(lambda match: values[match.group(0)], pattern)


def journal_pattern(pattern):
    """A regular expression that matches any title the format writes."""
    shapes = {
        "yyyy": r"\d{4}", "MMMM": "[A-Za-z]+", "MMM": "[A-Za-z]{3}", "MM": r"\d{2}", "M": r"\d{1,2}",
        "do": r"\d{1,2}(?:st|nd|rd|th)", "dd": r"\d{2}", "d": r"\d{1,2}", "EEEE": "[A-Za-z]+",
        "EEE": "[A-Za-z]{3}", "E": "[A-Za-z]{3}",
    }  # fmt: skip
    parts, last = [], 0
    for match in DATE_TOKEN.finditer(pattern):
        parts.append(re.escape(pattern[last : match.start()]) + shapes[match.group(0)])
        last = match.end()
    parts.append(re.escape(pattern[last:]))
    return re.compile("^" + "".join(parts) + "$", re.IGNORECASE)


def config_value(garden, name, default):
    with open(os.path.join(garden, "logseq", "config.edn"), encoding="utf-8") as handle:
        for line in handle:
            stripped = line.split(";", 1)[0]
            match = re.search(re.escape(name) + r'\s+("([^"]*)"|:?[\w-]+)', stripped)
            if match:
                return match.group(2) if match.group(2) is not None else match.group(1)
    return default


def file_title(relative):
    """The title Logseq gives a page file by its name, in either file name format."""
    stem = os.path.basename(relative)[: -len(".md")]
    return urllib.parse.unquote(stem.replace("___", "/"))


def journal_date(relative):
    digits = re.sub(r"\D", "", os.path.basename(relative))
    try:
        return datetime.date(int(digits[:4]), int(digits[4:6]), int(digits[6:8]))
    except ValueError:
        return None


def lines_outside_code(text):
    """Each line number and line of the text outside fenced code, with inline code blanked."""
    fenced = False
    for number, line in enumerate(text.split("\n")):
        bare = line.lstrip()
        if bare.startswith("- "):
            bare = bare[2:].lstrip()
        if bare.startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, INLINE_CODE.sub(lambda match: " " * len(match.group(0)), line)


def split_values(value):
    """The page names of a property value: links, and bare names between commas."""
    names = [match.group(2) for match in PAGE_LINK.finditer(value)]
    rest = PAGE_LINK.sub("", value)
    names += [part.strip().lstrip("#") for part in rest.split(",") if part.strip().lstrip("#")]
    return names


def occurrences(relative, text):
    """The names a file writes: (kind of place, name, line, byte column, line text)."""
    found = []
    for number, line in lines_outside_code(text):

        def column(index, line=line):
            return len(line[:index].encode())

        match = TAGS_PROPERTY.match(line)
        if match:
            start = match.end(1) + len("tags::")
            value_start = start + len(line[start:]) - len(line[start:].lstrip())
            for name in split_values(match.group(2)):
                index = line.find(name, value_start)
                found.append(("tags::", name.strip(), number, column(max(index, value_start)), line))
            continue
        for match in PAGE_LINK.finditer(line):
            kind = "#[[" if match.group(1) else "[["
            found.append((kind, match.group(2).strip(), number, column(match.start(2)), line))
        untagged = LINK_LABEL.sub(lambda match: " " * len(match.group(0)), line)
        for match in TAG.finditer(untagged):
            name = match.group(1).rstrip(".:!?")
            if name and not name.startswith("+"):
                found.append(("#", name, number, column(match.start(1)), line))
        for match in BLOCK_REFERENCE.finditer(line):
            found.append(("((", match.group(1).lower(), number, column(match.start(1)), line))
    return found


def read(garden, relative):
    with open(os.path.join(garden, relative), encoding="utf-8", errors="replace") as handle:
        return handle.read()


def index_garden(garden, files, title_format):
    """What the garden holds: titles of files, aliases, linked names and block texts."""
    titles, aliases, linked, journals, blocks = set(), set(), set(), set(), {}
    every = {}
    for relative in files:
        text = read(garden, relative)
        if relative.startswith("journals"):
            date = journal_date(relative)
            if date:
                journals.add(key(journal_title(date, title_format)))
        else:
            title = file_title(relative)
            head = text.split("\n- ", 1)[0] if not text.startswith("- ") else text.split("\n", 1)[0]
            for line in head.split("\n")[:20]:
                match = TITLE_PROPERTY.match(line)
                if match:
                    title = match.group(1).strip()
                match = ALIAS_PROPERTY.match(line)
                if match:
                    aliases.update(key(name) for name in split_values(match.group(1)))
            titles.add(key(title))
        lines = text.split("\n")
        for number, line in enumerate(lines):
            match = ID_PROPERTY.match(line)
            if match:
                indent = len(match.group(1).expandtabs(2))
                for above in range(number - 1, -1, -1):
                    bullet = BULLET.match(lines[above])
                    if bullet and len(bullet.group(1).expandtabs(2)) < indent:
                        blocks[match.group(2).lower()] = bullet.group(2)
                        break
        found = occurrences(relative, text)
        every[relative] = found
        linked.update(key(name) for kind, name, *_ in found if kind == "[[")
    parents = set()
    for title in titles:
        parts = title.split("/")
        parents.update("/".join(parts[:end]) for end in range(1, len(parts)))
    return {
        "titles": titles, "aliases": aliases, "linked": linked, "journals": journals,
        "parents": parents, "blocks": blocks, "occurrences": every,
    }  # fmt: skip


def classify(name, place_kind, garden_index, journal_regex):
    if place_kind == "((":
        return "block"
    name = key(name)
    if name in garden_index["journals"] or journal_regex.match(name):
        return "journal"
    if name in garden_index["titles"]:
        return "page with a file"
    if name in garden_index["aliases"]:
        return "alias"
    if name in garden_index["parents"]:
        return "namespace parent only"
    if name not in garden_index["linked"]:
        return "tag only"
    return "link only"


def block_words(text, count):
    """The first words of a block's text, as a person types them after `((`."""
    text = re.sub(r"^(TODO|DOING|DONE|LATER|NOW|WAITING|CANCELED|CANCELLED)\s+", "", text)
    # Where one bracketed group meets the next, as in `[CTRL][2]`, a person types two words.
    text = text.replace("][", "] [")
    text = re.sub(r"[\[\]#*_~^=`]", "", text)
    return " ".join(text.split()[:count])


def typed_start(name, count):
    """What a person types before looking at the menu: the namespace of a name and the first
    characters of its last part, so `[[GitP/A/Templ` for `GitP/A/Template`."""
    parent, slash, last = name.rpartition("/")
    return parent + slash + last[:count]


def typed_text(place_kind, name, count):
    """The buffer text, with the cursor at its end, for typing `count` characters of the name."""
    typed = name[:count] if count else name
    return {
        "[[": f"- [[{typed}",
        "#[[": f"- #[[{typed}",
        "#": f"- #{typed}",
        "tags::": f"- item\n  tags:: {typed}",
        "((": f"- (({typed}",
    }[place_kind]


def found_in(items, place_kind, name, top):
    ordered = sorted(enumerate(items), key=lambda pair: (pair[1].get("sortText") or pair[1]["label"], pair[0]))
    first = [item for _, item in ordered[:top]]
    if place_kind == "((":
        for item in first:
            edit = item.get("textEdit") or {}
            if name in (edit.get("newText") or item.get("insertText") or "").lower():
                return True
        return False
    wanted = key(name)
    return any(key(item["label"]).lstrip("#") == wanted for item in first)


class Replay:
    def __init__(self, server, garden, top, prefix):
        self.server, self.garden, self.top, self.prefix = server, garden, top, prefix
        self.unsaved = file_uri(garden, "pages/lsg-replay-unsaved.md")
        self.version = 1
        self.cache = {}
        server.notify(
            "textDocument/didOpen",
            {"textDocument": {"uri": self.unsaved, "languageId": "markdown", "version": 1, "text": ""}},
        )

    def complete(self, place_kind, name, typed):
        cache_key = (place_kind, key(name), typed)
        if cache_key in self.cache:
            return self.cache[cache_key]
        text = typed_text(place_kind, typed, 0)
        lines = text.split("\n")
        self.version += 1
        self.server.notify(
            "textDocument/didChange",
            {"textDocument": {"uri": self.unsaved, "version": self.version}, "contentChanges": [{"text": text}]},
        )
        answer = self.server.request(
            "textDocument/completion",
            {
                "textDocument": {"uri": self.unsaved},
                "position": {"line": len(lines) - 1, "character": len(lines[-1].encode())},
            },
        )
        result = answer.get("result") or []
        items = result.get("items", []) if isinstance(result, dict) else result
        found = found_in(items, place_kind, name, self.top)
        self.cache[cache_key] = found
        return found

    def ask(self, method, relative, number, column):
        answer = self.server.request(
            method,
            {"textDocument": {"uri": file_uri(self.garden, relative)}, "position": {"line": number, "character": column}},
        )
        return bool(answer.get("result"))


def replay(server, garden, journals, garden_index, journal_regex, top, prefix, words):
    run = Replay(server, garden, top, prefix)
    rows = []
    for relative in journals:
        for place_kind, name, number, column, _ in garden_index["occurrences"][relative]:
            kind = classify(name, place_kind, garden_index, journal_regex)
            if place_kind == "((":
                text = garden_index["blocks"].get(name)
                # Nobody types a block's id, so its first words are the only completion asked.
                short, full = (block_words(text, words) if text else ""), ""
            else:
                short, full = typed_start(name, prefix), name
            results = {}
            if short:
                results["completion"] = run.complete(place_kind, name, short)
            if full:
                results["completion, full name"] = run.complete(place_kind, name, full)
            results["definition"] = run.ask("textDocument/definition", relative, number, column + 1)
            results["hover"] = run.ask("textDocument/hover", relative, number, column + 1)
            rows.append(
                {"journal": relative, "line": number, "place": place_kind, "name": name, "kind": kind, "typed": short,
                 "results": results}
            )
    server.notify("textDocument/didClose", {"textDocument": {"uri": run.unsaved}})
    return rows


# The places where Logseq offers its `[[` page menu, which `--logseq-menu` reads.
MENU_PLACES = ("[[", "#[[")


def shared_with_logseq(row, capability, top):
    """Whether a completion miss is one Logseq's own `[[` menu shares: `--logseq-menu` found
    the name past the first `top` items of Logseq's menu for the same typed text, or not at all."""
    if capability != "completion" or "logseq_rank" not in row:
        return False
    return row["logseq_rank"] is None or row["logseq_rank"] > top


def ask_logseq(garden, rows, top):
    """Read Logseq's `[[` menu for the typed text of each completion miss in a `[[` place and
    record where the name is in it as the row's `logseq_rank`, None when it is not there."""
    sys.path.append(PARITY)
    import menu as logseq_menu

    missed = [row for row in rows if row["place"] in MENU_PLACES and row["results"].get("completion") is False]
    queries = sorted({row["typed"] for row in missed})
    if not queries:
        return 0
    print(f"Asking Logseq's [[ menu for {len(queries)} typed names", file=sys.stderr)
    menus = logseq_menu.read_menus(garden, queries)["menus"]
    for row in missed:
        names = [key(item["name"]) for item in menus.get(row["typed"]) or []]
        row["logseq_rank"] = names.index(key(row["name"])) + 1 if key(row["name"]) in names else None
    return len(queries)


def tally(rows, top=None):
    counts = {kind: {capability: [0, 0] for capability in CAPABILITIES} for kind in KINDS}
    misses = defaultdict(Counter)
    shared = []
    for row in rows:
        for capability, found in row["results"].items():
            cell = counts[row["kind"]][capability]
            cell[1] += 1
            if not found and top is not None and shared_with_logseq(row, capability, top):
                shared.append(row)
                continue
            if not found:
                cell[0] += 1
                misses[(row["kind"], capability)][row["name"]] += 1
    return counts, misses, shared


def ranked_groups(misses):
    """Groups of misses, worst first: occurrences missed times the capability's weight."""
    groups = [
        {"kind": kind, "capability": capability, "missed": sum(names.values()),
         "score": sum(names.values()) * SEVERITY[capability], "names": names.most_common(5)}
        for (kind, capability), names in misses.items()
    ]  # fmt: skip
    return sorted(groups, key=lambda group: -group["score"])


def report(facts, rows, counts, misses, shared=()):
    lines = [
        "# lsg lsp journal replay",
        "",
        f"Garden {facts['garden']} at {facts['garden_commit']}, lsg {facts['lsg']}, the last {facts['journals']} journals "
        f"({facts['first']} to {facts['last']}): {len(rows)} names written.",
        "",
        f"A cell is misses / names asked. Completion types a page name's namespace and `{facts['prefix']}` characters of its last part, or "
        f"{facts['words']} words of a block, and looks for the name among the first {facts['top']} items; "
        "the full-name column types a page's whole name.",
        "",
        "| Kind | " + " | ".join(CAPABILITIES) + " |",
        "| --- |" + " ---: |" * len(CAPABILITIES),
    ]
    for kind in KINDS:
        cells = counts[kind]
        if not any(total for _, total in cells.values()):
            continue
        lines.append(f"| {kind} | " + " | ".join(f"{missed} / {total}" for missed, total in cells.values()) + " |")
    if facts.get("logseq_menu"):
        lines += ["", f"Logseq's own `[[` menu was read for the text typed for each completion miss. "
                  f"{len(shared)} misses are names Logseq also leaves out of its first {facts['top']} items; "
                  "they are listed below and not counted."]  # fmt: skip
    groups = ranked_groups(misses)
    lines += ["", "## Worst groups of misses", ""]
    if not groups:
        lines.append("No misses.")
    for group in groups[:10]:
        names = ", ".join(f"`{name}` ({count})" for name, count in group["names"])
        lines.append(f"- {group['capability']} of {group['kind']}: {group['missed']} missed. {names}")
    if facts.get("logseq_menu"):
        lines += ["", "## Completion misses Logseq shares", ""]
        if not shared:
            lines.append("None.")
        for row in sorted(shared, key=lambda row: (row["typed"], key(row["name"]))):
            where = f"item {row['logseq_rank']}" if row["logseq_rank"] else "not listed"
            lines.append(f"- `{row['name']}` after `[[{row['typed']}`: Logseq's menu, {where}")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("garden", help="garden root, the folder that holds logseq/config.edn")
    parser.add_argument("--lsg", help="the lsg binary to ask (default: a release build of this checkout)")
    parser.add_argument("--journals", type=int, default=30, help="how many of the latest journals to replay")
    parser.add_argument("--prefix", type=int, default=4, help="characters of a page name typed before completion")
    parser.add_argument("--words", type=int, default=3, help="words of a block typed after ((")
    parser.add_argument("--top", type=int, default=10, help="how many completion items count as found")
    parser.add_argument("--json", help="also write every name and its results as JSON")
    parser.add_argument("--markdown", help="also write the report to this file")
    parser.add_argument("--check", action="store_true", help="exit 1 when anything is missed")
    parser.add_argument(
        "--logseq-menu", action="store_true",
        help="read the Logseq 0.10.15 desktop app's [[ menu for each completion miss and leave out the misses it shares",
    )  # fmt: skip
    args = parser.parse_args()

    garden = os.path.realpath(args.garden)
    if not os.path.isfile(os.path.join(garden, "logseq", "config.edn")):
        sys.exit(f"error: {garden} holds no logseq/config.edn")
    lsg = lsg_binary(args.lsg)
    state = command_output(["git", "status", "--porcelain"], cwd=garden)

    title_format = config_value(garden, ":journal/page-title-format", "MMM do, yyyy")
    files = garden_files(garden)
    journals = sorted(
        (relative for relative in files if relative.startswith("journals") and journal_date(relative)),
        key=lambda relative: journal_date(relative),
    )[-args.journals :]
    if not journals:
        sys.exit(f"error: {garden} has no journal to replay")
    garden_index = index_garden(garden, files, title_format)
    print(f"Replaying {len(journals)} journals of {garden} against {lsg}", file=sys.stderr)

    server = Server(lsg, file_uri(garden))
    server.request("lsg/status", None)
    rows = replay(
        server, garden, journals, garden_index, journal_pattern(title_format), args.top, args.prefix, args.words
    )
    server.stop()
    if args.logseq_menu:
        ask_logseq(garden, rows, args.top)

    facts = {
        "garden": os.path.basename(garden),
        "garden_commit": command_output(["git", "rev-parse", "--short", "HEAD"], cwd=garden) or "no commit",
        "lsg": command_output([lsg, "version"]).removeprefix("lsg ") or "unknown",
        "journals": len(journals),
        "first": os.path.basename(journals[0])[:-3],
        "last": os.path.basename(journals[-1])[:-3],
        "prefix": args.prefix,
        "words": args.words,
        "top": args.top,
        "logseq_menu": args.logseq_menu,
    }
    counts, misses, shared = tally(rows, args.top if args.logseq_menu else None)
    text = report(facts, rows, counts, misses, shared)
    print(text, end="")

    if command_output(["git", "status", "--porcelain"], cwd=garden) != state:
        sys.exit(f"error: git status of {garden} changed during the run")
    if args.markdown:
        with open(args.markdown, "w", encoding="utf-8") as handle:
            handle.write(text)
    if args.json:
        with open(args.json, "w", encoding="utf-8") as handle:
            json.dump(
                {"facts": facts, "counts": counts, "groups": ranked_groups(misses), "names": rows}, handle, indent=2
            )
    if args.check and misses:
        sys.exit(1)


if __name__ == "__main__":
    main()
