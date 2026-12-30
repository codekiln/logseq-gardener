#!/usr/bin/env python3
#MISE description="Check that lsg lsp completion offers every page Logseq 0.10.15 has in a garden, from Logseq's own export of it"
#USAGE flag "--garden <path>" help="Garden to check, the folder that holds logseq/config.edn (default: tests/fixtures/parity-garden; with --full, logseq-encode-garden)"
#USAGE flag "--full" help="Check logseq-encode-garden, or a large --garden, in a systemd scope of its own with more memory than an agent's 1 GB budget and a Node heap to match"
#USAGE flag "--memory <size>" help="The memory limit of the --full run's scope (default: 8G); Node's heap is three quarters of it"
#USAGE flag "--export <path>" help="A folder holding Logseq's export of the garden, from an earlier run (default: build it, downloading Logseq 0.10.15 once)"
#USAGE flag "--check" help="Exit 1 when completion leaves out a page or offers one in another spelling"
#USAGE flag "-h --help" help="Show task help"
#USAGE flag "--lsg <path>" help="Ask this lsg binary instead of a release build of this checkout"
"""Check that `lsg lsp` offers every page Logseq 0.10.15 has in a garden.

The script builds Logseq's own export of the garden with `logseq-export.py`, or reads one
built before with `--export`, and takes Logseq's page list from it. It then starts `lsg lsp`
on the same garden and, for each page, types `[[` and the page's whole title into an unsaved
buffer and asks for completion. A page whose title is not among the first ten items, in the
order the server sorts them, is a miss. The misses are grouped by why Logseq has the page:
a property key, a task marker or priority, or another reason. A page that completion offers
in another letter case than Logseq's title, such as `Author` for Logseq's `author`, is listed
apart as offered in another spelling, since Logseq's `[[` menu shows the title as Logseq keeps
it.

Some pages are expected differences, which the script does not ask for, lists apart and does
not count as misses: a page named by a block id, which only a block reference `((uuid))` names
(only `[[…]]` references make pages, as Logseq/Concept/Logical-Page in codekiln's encode garden
describes; Logseq 0.10's export lists the ids only because of how it stores block references),
and a page for one of Logseq's flashcard properties, such as
`card-repeats`, which the Logseq app registers as built-in and makes no page for. Only the
export, which runs Logseq's parser without the app, makes those pages.

After it asks, the script also lists apart two kinds of page it does not count as misses: a
page completion offers past the first ten items, which Logseq's own menu also ranks there,
because `lsg` sorts the menu as Logseq does; and a page from a Markdown file outside `pages/`
and `journals/` that a fresh checkout of the garden would not hold, such as a git-ignored
file, which `lsg` leaves out on purpose.

By default the script checks the fixture garden, tests/fixtures/parity-garden, which keeps
the whole run within an agent's 1 GB memory budget. `--full` checks logseq-encode-garden, or
the --garden given, in a systemd scope of its own with more memory, as `logseq-export.py`
describes; Logseq's export of a large garden runs out of memory without it.

The script reads the garden and writes none of its files. The report goes to
.try/parity/<UTC time>/lsp-pages.md and .json.

Usage: pages.py [--lsg <binary>] [--garden <garden>] [--full [--memory <size>]] [--export <folder>] [--check]
"""
import argparse
import collections
import importlib.util
import json
import os
import re
import subprocess
import sys
import time
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import common  # noqa: E402
logseq_export = common.program('logseq-export')

# ../lsp/perf.py holds the JSON-RPC client; this folder has a perf.py of its own.
_spec = importlib.util.spec_from_file_location('lsp_perf', HERE.parent / 'lsp' / 'perf.py')
lsp_perf = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(lsp_perf)

TOP = 10
UUID = re.compile(r'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}')
MARKERS = {'todo', 'doing', 'done', 'later', 'now', 'wait', 'waiting', 'canceled', 'cancelled',
           'in-progress', 'a', 'b', 'c'}
PROPERTY_KEY = re.compile(r'^[ \t]*(?:- )?([^\s:`\[\]]+)::(?:[ \t]|$)', re.MULTILINE)
GROUPS = [
    ('property key', 'A property key, which Logseq makes a page for'),
    ('task marker or priority', 'A task marker or priority, one of the pages Logseq makes'),
    ('other', 'Another reason'),
]
LOGICAL_PAGE = 'https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md'
CARD_PROPERTIES = {'card-last-interval', 'card-repeats', 'card-ease-factor', 'card-next-schedule',
                   'card-last-reviewed', 'card-last-score'}
EXPECTED = [
    ('block id', 'A block id. Only `[[…]]` references make pages; block refs `((uuid))` don\'t. Logseq 0.10\'s '
                 'export lists these ids only because of how it stores block references. See '
                 f'[Logseq/Concept/Logical-Page]({LOGICAL_PAGE}).'),
    ('card property', "A flashcard property, such as `card-repeats`. The Logseq app registers these as "
                      "built-in and makes no page for them; only the export, which runs Logseq's parser "
                      "without the app, does."),
    ('past the first ten', "A page completion offers past the first ten items, in the order Logseq's `[[` "
                           "menu uses, such as `1/9/9`, which shorter names such as `19/9` come before. "
                           "Check one in the app with `mise run parity:menu`."),
    ('outside the checkout', "A page from a Markdown file outside `pages/` and `journals/` that a fresh "
                             "checkout of the garden's repository would not hold, because git ignores it or "
                             "it is in a repository nested in the garden. Logseq reads it; `lsg` leaves it "
                             "out, as [Issue #252](https://github.com/codekiln/logseq-gardener/issues/252) "
                             "decided."),
]


def expected_group(title):
    lower = title.lower()
    if UUID.fullmatch(lower):
        return 'block id'
    if lower in CARD_PROPERTIES:
        return 'card property'
    return None


def property_keys(garden):
    """The property keys the garden's pages and journals write, as Logseq names their pages."""
    keys = set()
    for relative in lsp_perf.garden_files(str(garden)):
        text = (garden / relative).read_text(encoding='utf-8', errors='replace')
        keys.update(match.group(1).lower().replace('_', '-') for match in PROPERTY_KEY.finditer(text))
    return keys


def group(title, keys):
    lower = title.lower()
    if lower in MARKERS:
        return 'task marker or priority'
    if lower in keys:
        return 'property key'
    return 'other'


def offered(server, uri, titles):
    """For each title whose page completion offers among the first items after `[[` and the
    title, the label completion gives the page, which may differ from the title in case; and
    the titles it offers only further down its list."""
    server.notify('textDocument/didOpen',
                  {'textDocument': {'uri': uri, 'languageId': 'markdown', 'version': 1, 'text': ''}})
    found, later = {}, set()
    for version, title in enumerate(titles, start=2):
        text = '- [[' + title
        server.notify('textDocument/didChange', {'textDocument': {'uri': uri, 'version': version},
                                                 'contentChanges': [{'text': text}]})
        answer = server.request('textDocument/completion', {
            'textDocument': {'uri': uri},
            'position': {'line': 0, 'character': len(text.encode())},
        }).get('result') or []
        items = answer.get('items', []) if isinstance(answer, dict) else answer
        ordered = sorted(items, key=lambda item: item.get('sortText') or item['label'])
        # Logseq's menu trims each name, so the page `MacOS ` shows as `MacOS`.
        key = title.strip().lower()
        places = [at for at, item in enumerate(ordered) if item['label'].strip().lower() == key]
        labels = [ordered[at]['label'] for at in places if at < TOP]
        if labels:
            found[title] = title if title.strip() in (label.strip() for label in labels) else labels[0]
        elif places:
            later.add(title)
    server.notify('textDocument/didClose', {'textDocument': {'uri': uri}})
    return found, later


def outside_checkout_names(garden):
    """The page names, by file name in lower case, that only Markdown files outside `pages/` and
    `journals/` give which a fresh checkout of the garden's repository would not hold: files git
    ignores, and files in a repository nested inside the garden."""
    listed = subprocess.run(['git', '-C', str(garden), 'ls-files', '-z', '--cached', '--others',
                             '--exclude-standard', '--', '*.md'], capture_output=True, text=True)
    if listed.returncode != 0:
        return set()
    # git lists names in NFC; macOS can store them decomposed.
    checkout = {unicodedata.normalize('NFC', Path(path).stem.lower())
                for path in listed.stdout.split('\0') if path}
    names = set()
    for folder, folders, files in os.walk(garden):
        folders[:] = [name for name in folders if not name.startswith('.') and name != 'node_modules'
                      and Path(folder, name) not in (garden / 'pages', garden / 'journals', garden / 'logseq')]
        names.update(unicodedata.normalize('NFC', Path(name).stem.lower())
                     for name in files if name.endswith('.md'))
    return names - checkout


def markdown(summary, misses, expected, respelled):
    lines = ['# lsg lsp and Logseq page comparison', '']
    lines += [f'- {key}: {value}' for key, value in summary.items()]
    lines += ['', '| Why Logseq has the page | Missed |', '| --- | ---: |']
    for key, label in GROUPS:
        lines.append(f'| {label} | {len(misses[key])} |')
    for key, label in GROUPS:
        if misses[key]:
            lines += ['', f'## {label}', '']
            lines += [f'- `{title}`' for title in sorted(misses[key], key=str.lower)]
    if respelled:
        lines += ['', '## Offered in another spelling', '',
                  "Completion offers these pages in another letter case than Logseq's title.", '',
                  '| Logseq | lsg |', '| --- | --- |']
        lines += [f'| `{title}` | `{label}` |' for title, label in sorted(respelled.items(), key=lambda item: item[0].lower())]
    for key, reason in EXPECTED:
        if expected.get(key):
            lines += ['', f'## Expected difference: {key}', '', reason, '']
            lines += [f'- `{title}`' for title in expected[key]]
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--lsg', type=Path, help='the lsg binary to ask (default: a release build of this checkout)')
    parser.add_argument('--garden', type=Path,
                        help='garden folder (default: the fixture garden; with --full, logseq-encode-garden)')
    parser.add_argument('--full', action='store_true',
                        help='check a large garden in a systemd scope of its own with more memory')
    parser.add_argument('--memory', default=common.FULL_MEMORY,
                        help=f"the --full scope's memory limit (default: {common.FULL_MEMORY})")
    parser.add_argument('--export', type=Path,
                        help="a folder holding Logseq's export of the garden, index.html first; built when left out")
    parser.add_argument('--check', action='store_true',
                        help='exit 1 when a page is missed or offered in another spelling')
    args = parser.parse_args()
    if args.garden is None:
        args.garden = common.encode_garden() if args.full else logseq_export.FIXTURE_GARDEN
    if args.full:
        common.run_in_own_scope(args.memory)
    if args.lsg is None:
        subprocess.run(['cargo', 'build', '--locked', '--release', '--bin', 'lsg'], cwd=common.REPO, check=True)
        args.lsg = common.lsg_binary()
    garden = args.garden.resolve()
    if not (garden / 'logseq' / 'config.edn').is_file():
        sys.exit(f'{garden} holds no logseq/config.edn')
    run_dir = common.new_run_dir()
    started = time.monotonic()
    status = logseq_export.garden_status(garden)

    export = args.export
    if export is None:
        print(f"Building Logseq {logseq_export.SOURCE['tag']}'s export of {garden}", flush=True)
        export = run_dir / 'logseq'
        logseq_export.build_logseq(logseq_export.logseq_source(), logseq_export.frontend_folder(None),
                                   garden, export, run_dir / 'logseq-export.log')
    pages = logseq_export.logseq_pages((export / 'index.html').read_text(encoding='utf-8'))
    titles = sorted({page.title or page.name for page in pages if '\n' not in (page.title or page.name)})
    expected = collections.defaultdict(list)
    for title in titles:
        if key := expected_group(title):
            expected[key].append(title)
    titles = [title for title in titles if expected_group(title) is None]
    total = len(titles) + sum(map(len, expected.values()))

    print(f'Asking {args.lsg} for {len(titles)} pages', flush=True)
    server = lsp_perf.Server(str(args.lsg.resolve()), lsp_perf.file_uri(str(garden)))
    server.request('lsg/status', None)
    found, later = offered(server, lsp_perf.file_uri(str(garden), 'pages/lsg-parity-pages-unsaved.md'), titles)
    server.stop()
    if logseq_export.garden_status(garden) != status:
        sys.exit(f'The garden {garden} changed during the run; see `git status`')

    respelled = {title: label for title, label in found.items() if label != title}
    keys = property_keys(garden)
    outside = outside_checkout_names(garden)
    misses = collections.defaultdict(list)
    for title in titles:
        if title in later:
            expected['past the first ten'].append(title)
        elif unicodedata.normalize('NFC', title.strip().lower()) in outside and title not in found:
            expected['outside the checkout'].append(title)
        elif title not in found:
            misses[group(title, keys)].append(title)
    missed = sum(map(len, misses.values()))
    commit = subprocess.run(['git', '-C', str(garden), 'rev-parse', '--short', 'HEAD'],
                            capture_output=True, text=True).stdout.strip()
    summary = {
        'Garden': f'{garden.name}' + (f' at {commit}' if commit else ''),
        'Logseq': f"{logseq_export.SOURCE['tag']} export" + (f' from {args.export}' if args.export else ''),
        'lsg': subprocess.run([str(args.lsg), 'version'], capture_output=True, text=True).stdout.strip(),
        "Logseq's pages": total,
        'Expected differences': sum(map(len, expected.values())),
        'Offered by completion': len(found),
        'Missed': missed,
        'Offered in another spelling': len(respelled),
        'Minutes': round((time.monotonic() - started) / 60, 1),
    }
    report = markdown(summary, misses, expected, respelled)
    (run_dir / 'lsp-pages.md').write_text(report, encoding='utf-8')
    (run_dir / 'lsp-pages.json').write_text(
        json.dumps({'summary': summary, 'misses': misses, 'respelled': respelled, 'expected': expected}, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    print(report)
    print(f"Report: {run_dir / 'lsp-pages.md'}")
    return 1 if args.check and (missed or respelled) else 0


if __name__ == '__main__':
    sys.exit(main())
