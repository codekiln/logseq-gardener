#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that the live view selects blocks with Escape, Shift+arrows, Shift+click, Alt+arrows and Mod+Shift+A, and deletes them in one edit"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check block selection in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `live:plugin-browser-test`. It follows the
scenarios of the live-web-view requirements "Select blocks in the browser", "Select every block
on the page" and "Delete the selected blocks": Escape in the block editor saves the text and selects the block, Shift+Down and
Shift+Up grow and shrink the selection, the selection keeps its blocks when Neovim adds a block
above them, Shift+click selects a range, Backspace removes the selection in one
`workspace/applyEdit` and edits the block above at its end, Enter edits a selected block, and
Shift+click from an open editor saves its text and selects from that block. Mod+Shift+A selects
every shown block from a selection and from the editor, and leaves a collapsed block's children
unselected. Alt+Up selects the edited block from any row, and Alt+Up and Alt+Down grow and
shrink a selection.
Prints one JSON line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import sys
import tempfile

from playwright.sync_api import sync_playwright

TASKS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TASKS / 'parity'))
import common as parity  # noqa: E402

spec = importlib.util.spec_from_file_location('plugin_browser_test', TASKS / 'live' / 'plugin-browser-test.py')
plugin_browser_test = importlib.util.module_from_spec(spec)
spec.loader.exec_module(plugin_browser_test)
Neovim = plugin_browser_test.Neovim
from browser_waits import wait_until  # noqa: E402  (on the path that plugin-browser-test.py sets)

TEXT = '- a\n- b\n\t- b1\n- c\n- d\n'


def click_block(page, line, **options):
    """Click the first line of the block on `line`, right of its text and away from its bullet."""
    page.locator(f'main li[data-lsg-line="{line}"]').click(position={'x': 200, 'y': 8}, **options)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}
    with tempfile.TemporaryDirectory(prefix='lsg-live-select-') as temp:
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
                page = browser.new_page()
                errors = []
                page.on('pageerror', lambda error: errors.append(str(error)))
                page.goto(answer['result']['url'], wait_until='load')
                lines = lambda: page.evaluate('''() => [...document.querySelectorAll('main li.selected')]
                  .map(li => Number(li.dataset.lsgLine))''')

                # Shift+Up below the first row of the text selects text, not the block.
                click_block(page, 1)
                editor = page.locator('textarea.lsg-live-editor')
                editor.press('End')
                editor.press('Shift+Enter')
                editor.type('x')
                editor.press('Shift+ArrowUp')
                assert editor.count() == 1 and lines() == [], lines()
                # Shift+Up selected the line break and `x`, which Backspace takes back out.
                editor.press('Backspace')
                assert editor.input_value() == 'a', editor.input_value()
                results['shift_up_inside_text'] = True

                # Escape saves the text and selects the block.
                editor.press('End')
                editor.type('!')
                editor.press('Escape')
                page.wait_for_function('() => document.querySelector("main li.selected")')
                assert neovim.text == '- a!\n- b\n\t- b1\n- c\n- d\n', neovim.text
                assert lines() == [1], lines()
                results['escape_selects'] = True

                # Shift+Down grows the selection through the child; Shift+Up drops the block added last.
                page.keyboard.press('Shift+ArrowDown')
                page.keyboard.press('Shift+ArrowDown')
                assert lines() == [1, 2, 3], lines()
                page.keyboard.press('Shift+ArrowUp')
                assert lines() == [1, 2], lines()
                results['shift_arrows'] = True

                # A block Neovim adds above keeps the selection on its blocks.
                neovim.change({'start': {'line': 0, 'character': 0}, 'end': {'line': 0, 'character': 0}}, '- new\n')
                page.wait_for_function('() => document.querySelector("main").textContent.includes("new")')
                page.wait_for_function('() => [...document.querySelectorAll("main li.selected")].map(li => li.dataset.lsgLine).join() === "2,3"')
                results['follows_redraw'] = True

                # Mod+Shift+A selects every block, children included.
                page.keyboard.press('ControlOrMeta+Shift+A')
                assert lines() == [1, 2, 3, 4, 5, 6], lines()
                results['select_all'] = True

                # Escape clears; Shift+click selects one block and then a range.
                page.keyboard.press('Escape')
                assert lines() == [], lines()
                click_block(page, 3, modifiers=['Shift'])
                click_block(page, 5, modifiers=['Shift'])
                assert lines() == [3, 4, 5], lines()
                assert page.locator('textarea.lsg-live-editor').count() == 0
                results['shift_click'] = True

                # Backspace removes the selection in one edit, then edits the block above at its end.
                edits = neovim.edits
                page.keyboard.press('Backspace')
                page.wait_for_function('() => !document.querySelector("main").textContent.includes("b1")')
                assert neovim.text == '- new\n- a!\n- d\n', neovim.text
                assert neovim.edits == edits + 1, neovim.edits - edits
                editor.wait_for()
                assert editor.input_value() == 'a!'
                assert page.evaluate('() => document.activeElement.selectionStart') == 2
                assert lines() == []
                results['delete_in_one_edit'] = True

                # Enter edits the selected block at its end.
                editor.press('Escape')
                page.wait_for_function('() => document.querySelector("main li.selected")')
                page.keyboard.press('Shift+ArrowDown')
                page.keyboard.press('Enter')
                editor.wait_for()
                assert editor.input_value() == 'd'
                assert page.evaluate('() => document.activeElement.selectionStart') == 1
                results['enter_edits'] = True

                # Shift+click with the editor open selects from the edited block.
                editor.type('?')
                click_block(page, 2, modifiers=['Shift'])
                page.wait_for_function('() => document.querySelectorAll("main li.selected").length === 2')
                assert lines() == [2, 3], lines()
                wait_until(page, lambda: neovim.text == '- new\n- a!\n- d?\n', f'the saved text, in {neovim.text!r}')
                neovim.wait_drawn(page)
                results['shift_click_from_editor'] = True

                # Mod+Shift+A in the editor saves its text and selects every block.
                click_block(page, 1)
                page.wait_for_function('() => document.activeElement?.closest("li")?.dataset.lsgLine === "1"'
                                       ' && !document.activeElement.readOnly')
                editor.press('End')
                editor.type('!')
                editor.press('ControlOrMeta+Shift+A')
                wait_until(page, lambda: neovim.text == '- new!\n- a!\n- d?\n', f'the saved text, in {neovim.text!r}')
                neovim.wait_drawn(page)
                page.wait_for_function('() => document.querySelectorAll("main li.selected").length === 3')
                assert editor.count() == 0
                assert lines() == [1, 2, 3], lines()
                results['select_all_from_editor'] = True

                # A collapsed block is selected and the child it hides is not; with nothing
                # selected, the key still selects.
                neovim.change({'start': {'line': 0, 'character': 0}, 'end': {'line': 3, 'character': 0}},
                              '- a\n- b\n  collapsed:: true\n\t- b1\n- c\n')
                page.wait_for_function('() => document.querySelector("main").textContent.includes("b1")')
                page.keyboard.press('Escape')
                assert lines() == [], lines()
                page.keyboard.press('ControlOrMeta+Shift+A')
                assert lines() == [1, 2, 5], lines()
                results['select_all_skips_hidden'] = True

                # Backspace then removes the whole outline in one edit.
                edits = neovim.edits
                page.keyboard.press('Backspace')
                neovim.wait_edits(page, edits + 1)
                assert neovim.text == '', neovim.text
                results['select_all_then_delete'] = True

                # Alt+Up in the editor sends the text and selects the block from any row, as
                # Logseq's `select-block-up-down` does, where Shift+Up would select text.
                neovim.change({'start': {'line': 0, 'character': 0}, 'end': {'line': 0, 'character': 0}},
                              '- a\n- b\n  collapsed:: true\n\t- b1\n- c\n- d\n')
                page.wait_for_function('() => document.querySelector("main").textContent.includes("b1")')
                click_block(page, 1)
                editor.press('End')
                editor.press('Shift+Enter')
                editor.type('y')
                editor.press('Alt+ArrowUp')
                page.wait_for_function('() => document.querySelector("main li.selected")')
                assert editor.count() == 0
                assert neovim.text.startswith('- a\n  y\n- b\n'), neovim.text
                assert lines() == [1], lines()
                results['alt_up_selects_from_editor'] = True

                # Alt+Down grows the selection past the folded block's child, and Alt+Up drops
                # the block added last, as Shift+Down and Shift+Up do.
                page.keyboard.press('Alt+ArrowDown')
                page.keyboard.press('Alt+ArrowDown')
                assert lines() == [1, 3, 6], lines()
                page.keyboard.press('Alt+ArrowUp')
                assert lines() == [1, 3], lines()
                results['alt_arrows_extend'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
