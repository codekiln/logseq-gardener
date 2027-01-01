#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that Mod+Shift+P opens the live web view's command palette and runs its commands, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the live web view's command palette, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirement `Find and run commands in a palette with Mod+Shift+P`: the palette
lists only the commands that act where it opened, in Logseq's order; typing finds a command by
part of its name with its key; Enter and a click run the command on the page, the edited block
or the selection; Escape returns to the editor with nothing sent; a click outside closes the palette and the editor; and `Mod+Shift+P` closes the
palette again. Prints one JSON line of results.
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

TEXT = '- a\n\t- b\n- buy milk\n- c\n- d\n'

NAMES = '() => [...document.querySelectorAll(".lsg-live-palette li")].map(li => li.querySelector(".lsg-live-palette-name").textContent)'
KEYS = '() => [...document.querySelectorAll(".lsg-live-palette li")].map(li => li.querySelector(".lsg-live-palette-key").textContent)'
EDITING = ('() => document.activeElement?.classList.contains("lsg-live-editor")'
           ' && !document.activeElement.readOnly && document.activeElement.closest("li").dataset.lsgLine')


def line_of(text, name):
    """The line, from 1, of the block of `text` that starts with `name`."""
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip().startswith('- ' + name):
            return number
    raise AssertionError((name, text))


def wait_edits(page, neovim, edits):
    """Wait until the stand-in Neovim has applied `edits` edits."""
    deadline = time.monotonic() + 10
    while neovim.edits < edits and time.monotonic() < deadline:
        page.wait_for_timeout(50)  # fixed-wait: polls the stand-in Neovim, which the page can't see
    assert neovim.edits == edits, (neovim.edits, edits, neovim.text)


def open_palette(page, query=''):
    page.keyboard.press('ControlOrMeta+Shift+P')
    page.wait_for_selector('.lsg-live-palette input')
    assert page.evaluate('() => document.activeElement?.classList.contains("lsg-live-palette-input")')
    if query:
        page.keyboard.type(query)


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-palette-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar :feature/enable-timetracking? false}\n')
        (garden / 'pages' / 'Palette.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Palette.md').as_uri()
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
            mac = page.evaluate('() => /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? "")')
            mod = 'Cmd' if mac else 'Ctrl'

            # With nothing edited or selected, the palette lists the page's commands in the
            # reverse order of their Logseq ids.
            open_palette(page)
            names = page.evaluate(NAMES)
            assert names == ['Undo', 'Toggle open blocks (collapse or expand all blocks)', 'Select all blocks', 'Redo', 'Expand', 'Collapse'], names
            results['page_lists_its_commands'] = True

            # Mod+Shift+P closes the palette again.
            page.keyboard.press('ControlOrMeta+Shift+P')
            page.wait_for_selector('.lsg-live-palette', state='detached')
            results['mod_shift_p_toggles'] = True

            # Enter runs the command the query finds first, and a click runs one too.
            open_palette(page, 'toggle')
            assert page.evaluate(NAMES)[0].startswith('Toggle open blocks'), page.evaluate(NAMES)
            assert page.evaluate(KEYS)[0] == 't o', page.evaluate(KEYS)
            page.keyboard.press('Enter')
            page.wait_for_selector('.lsg-live-palette', state='detached')
            wait_edits(page, neovim, 1)
            assert neovim.text == '- a\n  collapsed:: true\n\t- b\n- buy milk\n- c\n- d\n', neovim.text
            open_palette(page, 'toggle')
            page.locator('.lsg-live-palette li').first.click()
            wait_edits(page, neovim, 2)
            assert neovim.text == TEXT, neovim.text
            results['enter_and_click_run_on_the_page'] = True

            # In the block editor, typing finds a command with its key, and Enter runs it on the
            # block with the typed text, and the editor opens again on the block.
            line = line_of(neovim.text, 'buy milk')
            open_editor(page, line)
            page.keyboard.type(' now')
            open_palette(page, 'rotate')
            assert page.evaluate(NAMES)[0] == 'Rotate the TODO state', page.evaluate(NAMES)
            assert page.evaluate(KEYS)[0] == f'{mod}+Enter', page.evaluate(KEYS)
            page.keyboard.press('Enter')
            wait_edits(page, neovim, 3)
            assert '\n- LATER buy milk now\n' in neovim.text, neovim.text
            page.wait_for_function(f'() => ({EDITING})() === "{line}"')
            results['editor_runs_with_its_text'] = True

            # Escape closes the palette and gives the editor its focus, text and caret back.
            page.evaluate('() => document.activeElement.setSelectionRange(2, 2)')
            before = page.evaluate('() => document.activeElement.value')
            open_palette(page, 'col')
            page.keyboard.press('Escape')
            page.wait_for_selector('.lsg-live-palette', state='detached')
            where = page.evaluate('() => [document.activeElement.className, document.activeElement.value, document.activeElement.selectionStart]')
            assert where == ['lsg-live-editor', before, 2], where
            page.wait_for_timeout(300)  # fixed-wait: checks that Escape sends nothing, which no event marks
            assert neovim.edits == 3, neovim.edits
            results['escape_returns_to_the_editor'] = True

            # A click outside the palette closes it, and the editor saves its text and closes,
            # as the click would have done without the palette.
            page.evaluate('() => { const e = document.activeElement; e.setSelectionRange(e.value.length, e.value.length); }')
            page.keyboard.type('!')
            open_palette(page)
            page.mouse.click(780, 880)
            page.wait_for_selector('.lsg-live-palette', state='detached')
            wait_edits(page, neovim, 4)
            assert '\n- LATER buy milk now!\n' in neovim.text, neovim.text
            page.wait_for_selector('.lsg-live-editor', state='detached')
            results['click_outside_saves_and_closes'] = True

            # With blocks selected, the palette lists the selection's commands, and a command
            # runs on every selected block, which stay selected.
            open_editor(page, line)
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Shift+ArrowDown')
            page.wait_for_function('() => document.querySelectorAll("li.selected").length === 2')
            open_palette(page)
            names = page.evaluate(NAMES)
            assert 'Edit selected block' in names and 'HTML Link' not in names, names
            page.keyboard.type('indent')
            assert page.evaluate(NAMES) == ['Indent block'], page.evaluate(NAMES)
            page.keyboard.press('Enter')
            wait_edits(page, neovim, 5)
            assert neovim.text == '- a\n\t- b\n\t- LATER buy milk now!\n\t- c\n- d\n', neovim.text
            page.wait_for_function('() => document.querySelectorAll("li.selected").length === 2')
            results['selection_runs_and_stays'] = True

            assert not errors, errors
            assert (garden / 'pages' / 'Palette.md').read_text() == TEXT, 'the file stays unsaved'
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
