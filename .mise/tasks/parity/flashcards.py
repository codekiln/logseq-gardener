#!/usr/bin/env python3
#MISE description="Review flashcards in the Logseq 0.10.15 desktop app and in lsg's Neovim review, headless, on a throwaway garden, and check that each schedule either one writes is the one lsg's scheduler computes"
#USAGE flag "--app <path>" help="A Logseq 0.10.15 executable (default: Logseq.app, else the official Linux release, downloaded once)"
#USAGE flag "-h --help" help="Show task help"
"""Check that Logseq 0.10.15 and lsg's Neovim review schedule flashcards the same way.

On a throwaway synthetic garden under ~/.cache/logseq-gardener/flashcard-check/, with the
time zone America/New_York so that Forgotten's next midnight is known:

1. Logseq Desktop, driven headless by logseq-menu/flashcards.mjs, reviews two scheduled cards:
   Remembered, then Forgotten.
2. Neovim with lsg's plugin, headless, reviews a new card with `:Lsg cards`: Remembered.
3. That card's `card-next-schedule` is moved into the past, standing in for the days a reader
   waits, and Logseq Desktop reviews it again: Remembered. Logseq starts from the properties
   and the matrix file lsg wrote.

Each step records each card's properties before and after, the matrix file before and after,
and the next local midnight after each review, in .try/parity/<UTC time>/flashcards.json.
The test tests/flashcard_continuity.rs then checks every review against lsg's scheduler:
`LSG_FLASHCARD_REPORT=<report> cargo test --test flashcard_continuity -- --ignored`.
"""
import argparse
import datetime
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path
from zoneinfo import ZoneInfo

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import common  # noqa: E402
from menu import DRIVER, cache_root, install_driver, logseq_app  # noqa: E402

ZONE = 'America/New_York'
CARDS = 'pages/Cards.md'
LATER = 'pages/Later.md'
MATRIX = 'logseq/srs-of-matrix.edn'

FIRST = """- Card A front #card
  card-last-interval:: 4
  card-repeats:: 2
  card-ease-factor:: 2.7
  card-next-schedule:: 2020-01-01T00:00:00.000Z
  card-last-reviewed:: 2019-12-28T00:00:00.000Z
  card-last-score:: 5
\t- Card A back
- Card B front #card
  card-last-interval:: 4
  card-repeats:: 3
  card-ease-factor:: 2.36
  card-next-schedule:: 2020-01-02T00:00:00.000Z
  card-last-reviewed:: 2019-12-28T00:00:00.000Z
  card-last-score:: 3
\t- Card B back
"""

NEW_CARD = """- Card C front #card
  id:: 6763a000-0000-4000-8000-00000000000c
\t- Card C back
"""


def cards_of(text):
    """Each card's first line and its `card-*` properties."""
    found = {}
    current = None
    for line in text.splitlines():
        content = line.strip()
        if line.startswith('- '):
            current = content[2:]
            found[current] = {}
        elif current and content.startswith('card-') and '::' in content:
            key, value = content.split('::', 1)
            found[current][key.strip()] = value.strip()
    return found


def midnight_after(reviewed):
    """Unix milliseconds of the next local midnight in ZONE after an ISO UTC time."""
    moment = datetime.datetime.fromisoformat(reviewed.replace('Z', '+00:00')).astimezone(ZoneInfo(ZONE))
    tomorrow = moment.date() + datetime.timedelta(days=1)
    start = datetime.datetime.combine(tomorrow, datetime.time(), tzinfo=ZoneInfo(ZONE))
    return int(start.timestamp() * 1000)


class Garden:
    def __init__(self, root):
        self.root = root

    def read(self, relative):
        path = self.root / relative
        return path.read_text(encoding='utf-8') if path.exists() else ''

    def write(self, relative, text):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding='utf-8')

    def snapshot(self):
        return {'cards': {**cards_of(self.read(CARDS)), **cards_of(self.read(LATER))}, 'matrix': self.read(MATRIX)}


def step(name, garden, run, scores):
    before = garden.snapshot()
    shown = run()
    after = garden.snapshot()
    reviews = []
    for first_line, properties in after['cards'].items():
        if properties != before['cards'].get(first_line):
            reviewed = properties['card-last-reviewed']
            reviews.append({
                'card': first_line,
                'before': before['cards'].get(first_line, {}),
                'after': properties,
                'next_midnight_ms': midnight_after(reviewed),
            })
    reviews.sort(key=lambda review: review['after']['card-last-reviewed'])
    if [review['after']['card-last-score'] for review in reviews] != [
            {'f': '1', 't': '3', 'r': '5'}[score] for score in scores]:
        sys.exit(f'error: {name} gave {reviews}, expected scores {scores}')
    print(f'{name}: due {shown}, reviewed {[review["card"] for review in reviews]}', file=sys.stderr)
    return {'step': name, 'due': shown, 'matrix_before': before['matrix'],
            'matrix_after': after['matrix'], 'reviews': reviews}


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    parser.add_argument('--app', help='Logseq 0.10.15 executable (default: Logseq.app, else the pinned Linux release)')
    args = parser.parse_args()
    app = logseq_app(args.app)
    install_driver()
    subprocess.run(['cargo', 'build', '--locked', '--bin', 'lsg'], cwd=ROOT, check=True)
    lsg_dir = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'target')) / 'debug'

    work = cache_root() / 'flashcard-check'
    shutil.rmtree(work, ignore_errors=True)
    garden = Garden(work / 'garden')
    garden.write('logseq/config.edn', '{:meta/version 1}\n')
    garden.write(CARDS, FIRST)
    env = {**os.environ, 'TZ': ZONE}

    def logseq(*scores):
        def run():
            home = work / 'home'
            shutil.rmtree(home, ignore_errors=True)
            home.mkdir(parents=True)
            out = subprocess.run(['node', DRIVER / 'flashcards.mjs', app, home, garden.root, *scores],
                                 cwd=DRIVER, env=env, stdout=subprocess.PIPE, text=True, check=True)
            return json.loads(out.stdout)['due']
        return run

    def neovim(*scores):
        def run():
            init = work / 'init.lua'
            init.write_text('vim.opt.runtimepath:prepend(%s)\nvim.cmd.runtime("plugin/lsg.lua")\n'
                            'require("lsg").setup()\nvim.g.lsg_scores = %s\n'
                            % (json.dumps(str(ROOT)), json.dumps(''.join(scores))), encoding='utf-8')
            out = subprocess.run(
                ['nvim', '--headless', '--clean', '-u', init, CARDS, '-c',
                 f"lua local ok, err = pcall(dofile, {json.dumps(str(HERE / 'flashcards_nvim.lua'))}) "
                 "if not ok then io.stderr:write('error: ' .. tostring(err) .. '\\n') vim.cmd('cquit 1') end"],
                cwd=garden.root, env={**env, 'PATH': f'{lsg_dir}:{env["PATH"]}'},
                stdout=subprocess.PIPE, text=True, check=True, timeout=300)
            return int(out.stdout.split('due ')[1].split()[0])
        return run

    steps = [step('Logseq reviews scheduled cards', garden, logseq('r', 'f'), ['r', 'f'])]
    garden.write(LATER, NEW_CARD)
    steps.append(step('Neovim reviews a new card', garden, neovim('r'), ['r']))
    later = garden.read(LATER)
    scheduled = cards_of(later)['Card C front #card']['card-next-schedule']
    garden.write(LATER, later.replace(scheduled, '2020-01-03T00:00:00.000Z'))
    steps.append(step('Logseq reviews the card Neovim scheduled', garden, logseq('r'), ['r']))

    run = common.new_run_dir()
    report = run / 'flashcards.json'
    report.write_text(json.dumps({'zone': ZONE, 'app': str(app), 'steps': steps}, indent=2) + '\n', encoding='utf-8')
    print(f'Report: {report}', file=sys.stderr)
    subprocess.run(['cargo', 'test', '--locked', '--test', 'flashcard_continuity', '--', '--ignored'],
                   cwd=ROOT, env={**os.environ, 'LSG_FLASHCARD_REPORT': str(report)}, check=True)


if __name__ == '__main__':
    main()
