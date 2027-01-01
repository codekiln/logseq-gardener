#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that the live view indents, moves, copies and cuts the selected blocks"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the keys that change the selected blocks in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `live:plugin-browser-test`. It follows the
scenarios of the live-web-view requirements "Indent and move the selected blocks" and "Copy and
cut the selected blocks": Tab and Shift+Tab indent and outdent the selection, the move key with
Up and Down moves it, each in one `workspace/applyEdit` that leaves the same blocks selected,
Mod+C copies the selection as a Markdown outline, and Mod+X copies it and removes it in one
edit. The move key is Command+Shift on macOS and Alt+Shift elsewhere, and Mod is Command on
macOS and Control elsewhere, as the live view follows Logseq 0.10.15. Prints one JSON line of
results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import time

from playwright.sync_api import sync_playwright

TASKS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TASKS / 'parity'))
import common as parity  # noqa: E402

spec = importlib.util.spec_from_file_location('plugin_browser_test', TASKS / 'live' / 'plugin-browser-test.py')
plugin_browser_test = importlib.util.module_from_spec(spec)
spec.loader.exec_module(plugin_browser_test)
Neovim = plugin_browser_test.Neovim
from browser_waits import TIMEOUT_SECONDS  # noqa: E402  (on the path that plugin-browser-test.py sets)

TEXT = '- a\n- b\n\t- b1\n- c\n- d\n'


def click_block(page, line, **options):
    """Click the first line of the block on `line`, right of its text and away from its bullet."""
    page.locator(f'main li[data-lsg-line="{line}"]').click(position={'x': 200, 'y': 8}, **options)


def clipboard(page, wanted):
    """Wait for the clipboard to hold `wanted`, and return what it holds then."""
    text = None
    deadline = time.monotonic() + TIMEOUT_SECONDS
    while time.monotonic() < deadline:
        text = page.evaluate('() => navigator.clipboard.readText()')
        if text == wanted:
            break
        page.wait_for_timeout(50)  # fixed-wait: the clipboard sends no event when it changes
    return text


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}
    with tempfile.TemporaryDirectory(prefix='lsg-live-selection-edits-') as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Fruit.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Fruit.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            with sync_playwright() as playwright:
                browser = playwright.chromium.launch()
                context = browser.new_context(permissions=['clipboard-read', 'clipboard-write'])
                page = context.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.goto(answer['result']['url'], wait_until='load')
                # Chromium in Playwright reports its platform, so the test presses the keys the
                # live view listens for there.
                mac = page.evaluate('() => /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? "")')
                move = 'Meta+Shift' if mac else 'Alt+Shift'
                selected = lambda: page.evaluate('''() => [...document.querySelectorAll('main li.selected')]
                  .map(li => Number(li.dataset.lsgLine))''')

                def press(key, text):
                    """Press `key` and wait until Neovim holds `text` and the page shows it."""
                    edits = neovim.edits
                    page.keyboard.press(key)
                    page.wait_for_function('() => !document.querySelector("textarea.lsg-live-editor")')
                    neovim.wait_edits(page, edits + 1)
                    assert neovim.text == text, (key, neovim.text)
                    page.wait_for_function('''lines => [...document.querySelectorAll('main li.selected')]
                      .map(li => li.dataset.lsgLine).join() === lines''', arg=wanted_lines[0])

                # Select b, b1 and c with Shift+click.
                click_block(page, 2, modifiers=['Shift'])
                click_block(page, 4, modifiers=['Shift'])
                assert len(selected()) == 3, selected()

                # Tab indents the run under a in one edit, and the same blocks stay selected.
                wanted_lines = ['2,3,4']
                press('Tab', '- a\n\t- b\n\t\t- b1\n\t- c\n- d\n')
                results['tab_indents'] = True

                # Shift+Tab outdents them again.
                press('Shift+Tab', TEXT)
                results['shift_tab_outdents'] = True

                # The move keys move the run above a, and back down below it.
                wanted_lines = ['1,2,3']
                press(f'{move}+ArrowUp', '- b\n\t- b1\n- c\n- a\n- d\n')
                wanted_lines = ['2,3,4']
                press(f'{move}+ArrowDown', TEXT)
                results['move_keys'] = True

                # Mod+C copies the selection as an outline and changes nothing.
                edits = neovim.edits
                page.keyboard.press('ControlOrMeta+c')
                copied = clipboard(page, '- b\n\t- b1\n- c')
                assert copied == '- b\n\t- b1\n- c', copied
                assert neovim.edits == edits and neovim.text == TEXT
                results['copy'] = True

                # Mod+X copies b with its child and removes it in one edit, then edits a.
                page.keyboard.press('Escape')
                click_block(page, 2, modifiers=['Shift'])
                page.evaluate('() => navigator.clipboard.writeText("")')
                page.keyboard.press('ControlOrMeta+x')
                editor = page.locator('textarea.lsg-live-editor')
                editor.wait_for()
                assert neovim.text == '- a\n- c\n- d\n', neovim.text
                assert neovim.edits == edits + 1, neovim.edits - edits
                assert page.evaluate('() => navigator.clipboard.readText()') == '- b\n\t- b1'
                assert editor.input_value() == 'a'
                results['cut'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
