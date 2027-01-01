#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that the live view moves blocks dragged by their bullets"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check dragging a block by its bullet in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `live:plugin-browser-test`. It follows the
scenarios of the live-web-view requirement "Drag a block by its bullet within the page": a
block dropped near a block's left edge goes after it, one dropped on the top edge of a list's
first block goes before it, one dropped far to the right goes in as the first child, a dragged
selection moves together, and a drop inside the dragged block changes nothing. Each move is
one `workspace/applyEdit`. Prints one JSON line of results.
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

TEXT = '- a\n\t- a1\n- b\n- c\n'


def box(page, selector):
    """The bounding box of the first element `selector` finds."""
    found = page.locator(selector).first
    found.wait_for()
    return found.bounding_box()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, help='lsg binary to run (default: a debug build of this checkout)')
    args = parser.parse_args()
    lsg = args.binary or parity.debug_lsg()
    parity.install_chromium()
    results = {}
    with tempfile.TemporaryDirectory(prefix='lsg-live-drag-') as temp:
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

                def drag(line, onto, x, y):
                    """Drag the bullet of the block on `line` to `x` and `y` pixels from the top
                    left of the block on `onto`, and drop it there."""
                    bullet = box(page, f'main li[data-lsg-line="{line}"] > .bullet, '
                                       f'main li[data-lsg-line="{line}"] > details > summary > .bullet')
                    target = box(page, f'main li[data-lsg-line="{onto}"]')
                    page.mouse.move(bullet['x'] + bullet['width'] / 2, bullet['y'] + bullet['height'] / 2)
                    page.mouse.down()
                    page.mouse.move(target['x'] + x, target['y'] + y, steps=8)
                    page.mouse.move(target['x'] + x, target['y'] + y + 1, steps=2)
                    page.mouse.up()

                def moves(text):
                    """Wait until Neovim holds `text` and the page shows it, after one edit."""
                    for _ in range(100):
                        if neovim.text == text:
                            break
                        page.wait_for_timeout(50)
                    assert neovim.text == text, neovim.text
                    assert neovim.edits == edits + 1, neovim.edits - edits
                    page.wait_for_function('n => document.querySelectorAll("main li[data-lsg-line]").length === n',
                                           arg=text.count('- '))
                    page.wait_for_timeout(200)

                # c dropped near a's left edge, below its top, goes after a and its child.
                edits = neovim.edits
                drag(4, 1, 30, 28)
                moves('- a\n\t- a1\n- c\n- b\n')
                results['sibling'] = True

                # c dropped on the top edge of a, the first block, goes before it.
                edits = neovim.edits
                drag(3, 1, 30, 4)
                moves('- c\n- a\n\t- a1\n- b\n')
                results['top'] = True

                # b dropped far right on c goes in as c's first child.
                edits = neovim.edits
                drag(4, 1, 90, 22)
                moves('- c\n\t- b\n- a\n\t- a1\n')
                results['nested'] = True

                # a and a1 selected and dragged by a's bullet move together before c, and no
                # block stays selected.
                for line in (3, 4):
                    page.locator(f'main li[data-lsg-line="{line}"]').first.click(position={'x': 200, 'y': 8}, modifiers=['Shift'])
                page.wait_for_function('() => document.querySelectorAll("main li.selected").length === 2')
                edits = neovim.edits
                drag(3, 1, 30, 4)
                moves('- a\n\t- a1\n- c\n\t- b\n')
                assert page.evaluate('() => document.querySelectorAll("main li.selected").length') == 0
                results['selection'] = True

                # a dropped on its own child changes nothing.
                edits = neovim.edits
                drag(1, 2, 30, 8)
                page.wait_for_timeout(500)  # fixed-wait: checks that nothing is sent
                assert neovim.edits == edits and neovim.text == '- a\n\t- a1\n- c\n\t- b\n', neovim.text
                results['inside'] = True
                assert not errors, errors
                browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
