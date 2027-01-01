#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that Mod+Up, Mod+Down, Mod+; and t o fold and unfold blocks in the live web view, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the live web view's fold keys, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirement `Fold and unfold blocks with Logseq's keys`: with nothing selected
each press closes or opens one level, `t o` closes and opens every block, the block editor sends
its typed text with the fold and stays open, a block without children sends nothing, and the
selection's blocks fold and stay selected. `Mod+;` folds or opens the edited block, and on a
selection follows the first block's fold. Each press is one edit. Prints one JSON line of
results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import tempfile
import time

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
Neovim, parity = shared.Neovim, shared.parity

TEXT = '- a\n\t- b\n\t\t- c\n- d\n\t- e\n'

# The first words of the closed blocks of the page's own outline.
CLOSED = '''() => [...document.querySelectorAll('main ul.outline li[data-lsg-line]')]
  .filter(li => li.classList.contains('folded') || li.querySelector(':scope > details')?.open === false)
  .map(li => li.dataset.lsgLine)'''


def folded(text):
    """The first words of the blocks of `text` that hold `collapsed:: true`."""
    names, last = [], None
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith('- '):
            last = stripped[2:].split(' ')[0]
        elif stripped == 'collapsed:: true':
            names.append(last)
    return names


def line_of(text, name):
    """The line, from 1, of the block of `text` that starts with `name`."""
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip().startswith('- ' + name):
            return number
    raise AssertionError((name, text))


def wait_edits(page, neovim, edits, closed):
    """Wait for `edits` edits in all, and for the page to draw `closed` blocks closed. While
    the editor is open, its block's fold sits inside the editor's hidden copy, so `closed` is
    `None` and only the edits count."""
    deadline = time.monotonic() + 10
    while neovim.edits < edits and time.monotonic() < deadline:
        page.wait_for_timeout(50)  # fixed-wait: polls the stand-in Neovim, which the page can't see
    assert neovim.edits == edits, (neovim.edits, edits, neovim.text)
    if closed is not None:
        page.wait_for_function(f'() => ({CLOSED})().length === {closed}')
    assert neovim.edits == edits, (neovim.edits, edits)


def open_editor(page, line):
    """Click the block at `line` and put the editor's caret at the end."""
    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')
    page.evaluate('() => { const e = document.activeElement; e.setSelectionRange(e.value.length, e.value.length); }')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}

    # Under ~/.cache, not the RAM-backed temporary folder.
    cache = Path.home() / '.cache' / 'lsg-tests'
    cache.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-fold-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Outline.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Outline.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            browser = playwright.chromium.launch()
            page = browser.new_page(viewport={'width': 800, 'height': 900})
            errors = []
            page.on('pageerror', lambda error: errors.append(str(error)))
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_selector('li[data-lsg-line="1"]')

            # With nothing selected, Mod+Up closes the deepest open level, one press at a time,
            # and Mod+Down opens the shallowest closed level.
            page.keyboard.press('ControlOrMeta+ArrowUp')
            wait_edits(page, neovim, 1, 1)
            assert folded(neovim.text) == ['b'], neovim.text
            page.keyboard.press('ControlOrMeta+ArrowUp')
            wait_edits(page, neovim, 2, 3)
            assert folded(neovim.text) == ['a', 'b', 'd'], neovim.text
            page.keyboard.press('ControlOrMeta+ArrowDown')
            wait_edits(page, neovim, 3, 1)
            assert folded(neovim.text) == ['b'], neovim.text
            page.keyboard.press('ControlOrMeta+ArrowDown')
            wait_edits(page, neovim, 4, 0)
            assert neovim.text == TEXT, neovim.text
            results['one_level_per_press'] = True

            # t o closes every block with children in one edit, and opens them again.
            page.keyboard.press('t')
            page.keyboard.press('o')
            wait_edits(page, neovim, 5, 3)
            assert folded(neovim.text) == ['a', 'b', 'd'], neovim.text
            page.keyboard.press('t')
            page.keyboard.press('o')
            wait_edits(page, neovim, 6, 0)
            assert neovim.text == TEXT, neovim.text
            results['t_o_toggles_every_block'] = True

            # `t t` is the site's theme key, so an `o` after it folds nothing.
            for key in ['t', 't', 'o']:
                page.keyboard.press(key)
            page.wait_for_timeout(300)  # fixed-wait: checks that the key sends nothing, which no event marks
            assert neovim.edits == 6, neovim.edits
            results['t_t_o_folds_nothing'] = True

            # In the block editor, the typed text and the fold land as one edit, and the editor
            # opens again on the block.
            open_editor(page, 1)
            page.keyboard.type(' one')
            page.keyboard.press('ControlOrMeta+ArrowUp')
            wait_edits(page, neovim, 7, None)
            # The editor opens again once the page shows the edit, so after Neovim applied it.
            reopened = ('() => document.activeElement?.classList.contains("lsg-live-editor")'
                        ' && !document.activeElement.readOnly'
                        ' && document.activeElement.value.includes("collapsed:: true") === COLLAPSED'
                        ' && document.activeElement.closest("li").dataset.lsgLine === "1"')
            page.wait_for_function(reopened.replace('COLLAPSED', 'true'))
            assert neovim.text.startswith('- a one\n  collapsed:: true\n'), neovim.text
            page.keyboard.press('ControlOrMeta+ArrowDown')
            wait_edits(page, neovim, 8, None)
            page.wait_for_function(reopened.replace('COLLAPSED', 'false'))
            assert neovim.text.startswith('- a one\n\t- b\n'), neovim.text
            results['editor_sends_text_with_fold'] = True

            # A block without children sends nothing, and the editor stays open.
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Escape')
            open_editor(page, line_of(neovim.text, 'c'))
            page.keyboard.press('ControlOrMeta+ArrowUp')
            page.wait_for_timeout(300)  # fixed-wait: checks that the key sends nothing, which no event marks
            assert neovim.edits == 8, neovim.edits
            assert page.evaluate('() => document.activeElement?.classList.contains("lsg-live-editor")')
            results['leaf_sends_nothing'] = True

            # Selected blocks fold and stay selected.
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Escape')
            open_editor(page, line_of(neovim.text, 'd'))
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('ControlOrMeta+ArrowUp')
            wait_edits(page, neovim, 9, 1)
            assert folded(neovim.text) == ['d'], neovim.text
            selected = page.evaluate('() => [...document.querySelectorAll("li.selected")].map(li => li.dataset.lsgLine)')
            assert selected == [str(line_of(neovim.text, 'd'))], selected
            page.keyboard.press('ControlOrMeta+ArrowDown')
            wait_edits(page, neovim, 10, 0)
            assert folded(neovim.text) == [], neovim.text
            results['selection_folds_and_stays'] = True

            # Mod+; in the editor folds an open block and opens a folded one, with the typed text.
            page.keyboard.press('Escape')
            open_editor(page, 1)
            page.keyboard.type(' two')
            page.keyboard.press('ControlOrMeta+Semicolon')
            wait_edits(page, neovim, 11, None)
            page.wait_for_function(reopened.replace('COLLAPSED', 'true'))
            assert neovim.text.startswith('- a one two\n  collapsed:: true\n'), neovim.text
            page.keyboard.press('ControlOrMeta+Semicolon')
            wait_edits(page, neovim, 12, None)
            page.wait_for_function(reopened.replace('COLLAPSED', 'false'))
            assert folded(neovim.text) == [], neovim.text
            results['editor_toggles'] = True

            # On a selection, the first block's fold decides: `a` folds, then with `a` folded
            # and open `d` selected, both open, and the blocks stay selected.
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('ControlOrMeta+Semicolon')
            wait_edits(page, neovim, 13, 1)
            assert folded(neovim.text) == ['a'], neovim.text
            page.keyboard.press('Shift+ArrowDown')
            page.wait_for_function('() => document.querySelectorAll("li.selected").length === 2')
            page.keyboard.press('ControlOrMeta+Semicolon')
            wait_edits(page, neovim, 14, 0)
            assert folded(neovim.text) == [], neovim.text
            page.wait_for_function('() => document.querySelectorAll("li.selected").length === 2')
            results['selection_toggles_from_first'] = True

            # With nothing edited or selected, Mod+; does nothing, as in Logseq.
            page.keyboard.press('Escape')
            page.keyboard.press('ControlOrMeta+Semicolon')
            page.wait_for_timeout(300)  # fixed-wait: checks that the key sends nothing, which no event marks
            assert neovim.edits == 14, neovim.edits
            results['page_toggle_does_nothing'] = True

            assert not errors, errors
            assert (garden / 'pages' / 'Outline.md').read_text() == TEXT, 'the file stays unsaved'
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
