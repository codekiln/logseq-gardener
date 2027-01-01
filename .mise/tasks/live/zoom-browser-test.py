#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that the live web view zooms into a block with Mod+. and out with Mod+, and stays zoomed as Neovim changes the page, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the live web view's zoom, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirement `Zoom into a block and out again in the live view`: the zoom key
keeps the editor open, the zoom follows its block as Neovim adds a block above it and changes
its child, the zoom-out key moves up a level and edits the block that was zoomed, select all
stays inside the zoom, Back returns to the earlier zooms, a bullet click and a breadcrumb
link zoom, a folded block shows its children when zoomed, and Enter on the zoomed
block adds its first child. It also follows the requirement
`Keep the live view and Neovim zoomed into the same block`: a zoom Neovim sends zooms the view,
after the block editor closes, and a zoom made in the view asks Neovim to zoom. Prints one JSON
line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import tempfile

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
Neovim, parity = shared.Neovim, shared.parity
from browser_waits import wait_until  # noqa: E402  (on the path that plugin-browser-test.py sets)

UUID = '65a1b2c3-0000-4000-8000-000000000001'
TEXT = '- a\n\t- b\n\t\t- c\n- d\n  collapsed:: true\n\t- e\n'

# The lines of the blocks of the page's own outline whose own row the browser shows: a block
# above the zoomed one shows only its children.
SHOWN = '''() => [...document.querySelectorAll('main ul.outline li[data-lsg-line]')]
  .filter(li => [...li.children, li.querySelector(':scope > details > summary')]
    .some(node => node && node.tagName !== 'UL' && node.tagName !== 'DETAILS' && node.checkVisibility()))
  .map(li => li.dataset.lsgLine).join(',')'''
CRUMB = '''() => [...document.querySelectorAll('main > .lsg-live-crumb a')].map(a => a.textContent).join(' > ')'''
EDITING = '''() => document.activeElement?.classList.contains('lsg-live-editor')
  && !document.activeElement.readOnly ? document.activeElement.closest('li').dataset.lsgLine : null'''


def wait_shown(page, shown, address):
    """Wait for the browser to show the blocks at `shown` with `address` after `#zoom/`."""
    want = '#live-zoom/' + address if address else ''
    try:
        page.wait_for_function(f'() => ({SHOWN})() === {json.dumps(shown)} && location.hash === {json.dumps(want)}',
                               timeout=10000)
    except Exception:
        raise AssertionError((shown, want, page.evaluate(SHOWN), page.evaluate('() => location.hash')))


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-zoom-', dir=cache) as temp:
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
            mac = page.evaluate('() => /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? "")')
            zoom_in, zoom_out = ('Meta+Period', 'Meta+Comma') if mac else ('Alt+ArrowRight', 'Alt+ArrowLeft')
            wait_shown(page, '1,2,3,4', '')

            # Neovim's window zooms into `b` and out again, and the view follows without asking
            # Neovim to zoom back.
            def zoom_from_neovim(line):
                neovim.request('workspace/executeCommand', {'command': 'lsg.liveZoom', 'arguments': [uri, line]})
            zoom_from_neovim(2)
            wait_shown(page, '2,3', '1.1')
            # The address keeps the page's own path: a zoom's address would otherwise resolve
            # against the page's `<base>`.
            assert page.evaluate('() => location.pathname') == '/Outline/', page.url
            zoom_from_neovim(None)
            wait_shown(page, '1,2,3,4', '')
            # While the block editor is open, the view zooms once it closes.
            page.locator('li[data-lsg-line="2"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function(f'() => ({EDITING})() === "2"')
            zoom_from_neovim(2)
            page.wait_for_timeout(300)  # fixed-wait: checks that the view stays still while editing, which no event marks
            wait_shown(page, '1,2,3,4', '')
            page.keyboard.press('Escape')
            wait_shown(page, '2,3', '1.1')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Escape')
            zoom_from_neovim(None)
            wait_shown(page, '1,2,3,4', '')
            assert not [r for r in neovim.requests if r[0] == 'lsg/zoom'], neovim.requests
            results['neovim_zooms_the_view'] = True

            # A bullet click asks Neovim to zoom into its block, and the breadcrumb's page link
            # to show the whole page.
            def asked_zooms(count):
                zooms = lambda: [params for method, params in neovim.requests if method == 'lsg/zoom']
                wait_until(page, lambda: len(zooms()) >= count, f'{count} lsg/zoom requests')
                return zooms()
            page.locator('li[data-lsg-line="2"] .bullet').first.click()
            wait_shown(page, '2,3', '1.1')
            assert asked_zooms(1)[0] == {'textDocument': {'uri': uri}, 'line': 2}, asked_zooms(1)
            page.locator('main > .lsg-live-crumb a').first.click()
            wait_shown(page, '1,2,3,4', '')
            assert asked_zooms(2)[1] == {'textDocument': {'uri': uri}}, asked_zooms(2)
            results['the_view_zooms_neovim'] = True

            # The zoom key zooms into the edited block, and the editor stays open where the
            # caret was.
            page.locator('li[data-lsg-line="2"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function(f'() => ({EDITING})() === "2"')
            page.evaluate('() => document.activeElement.setSelectionRange(1, 1)')
            page.keyboard.press(zoom_in)
            wait_shown(page, '2,3', '1.1')
            assert page.evaluate(CRUMB) == 'Outline > a', page.evaluate(CRUMB)
            assert page.evaluate(EDITING) == '2'
            assert page.evaluate('() => document.activeElement.selectionStart') == 1
            assert neovim.edits == 0 and neovim.text == TEXT, neovim.text
            results['zoom_in_keeps_editing'] = True

            # Neovim adds a block above and changes the zoomed block's child: the view stays on
            # `b`, shows the change, and names `b`'s new place without a history entry.
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Escape')
            length = page.evaluate('() => history.length')
            neovim.change({'start': {'line': 0, 'character': 0}, 'end': {'line': 0, 'character': 0}}, '- z\n')
            wait_shown(page, '3,4', '2.1')
            neovim.change({'start': {'line': 3, 'character': 5}, 'end': {'line': 3, 'character': 5}}, ' changed')
            page.wait_for_function('() => document.querySelector(\'li[data-lsg-line="4"]\')?.textContent.includes("c changed")')
            wait_shown(page, '3,4', '2.1')
            # Neovim can send both at once, and the redraw then removes `a` and adds it back
            # beside the new block; the zoom finds `b` again by its text and its parents'.
            neovim.change(None, '- y\n' + neovim.text.replace('c changed', 'c changed again'))
            page.wait_for_function('() => document.querySelector(\'li[data-lsg-line="5"]\')?.textContent.includes("again")')
            wait_shown(page, '4,5', '3.1')
            neovim.change(None, neovim.text[len('- y\n'):].replace('c changed again', 'c changed'))
            wait_shown(page, '3,4', '2.1')
            assert page.evaluate('() => history.length') == length
            results['zoom_follows_its_block'] = True

            # Select all selects only the blocks inside the zoom.
            page.locator('li[data-lsg-line="4"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function(f'() => ({EDITING})() === "4"')
            page.keyboard.press('ControlOrMeta+Shift+KeyA')
            page.wait_for_function('() => [...document.querySelectorAll("li.selected")].map(li => li.dataset.lsgLine).join() === "3,4"')
            results['select_all_stays_inside'] = True
            page.keyboard.press('Escape')

            # Zooming out from the child zooms into `a` and edits `b` at its end; again from `b`
            # shows the page and edits `a` at its end.
            page.locator('li[data-lsg-line="4"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function(f'() => ({EDITING})() === "4"')
            page.keyboard.press(zoom_out)
            wait_shown(page, '2,3,4', '2')
            page.wait_for_function(f'() => ({EDITING})() === "3"')
            at_end = '() => document.activeElement.selectionStart === document.activeElement.value.length'
            page.wait_for_function(at_end)
            page.keyboard.press(zoom_out)
            wait_shown(page, '1,2,3,4,5', '')
            page.wait_for_function(f'() => ({EDITING})() === "2"')
            page.wait_for_function(at_end)
            # Without a zoom, the key does nothing.
            page.keyboard.press(zoom_out)
            wait_shown(page, '1,2,3,4,5', '')
            assert neovim.text == '- z\n' + TEXT.replace('- c', '- c changed'), neovim.text
            results['zoom_out_edits_the_zoomed_block'] = True

            # Back returns to the earlier zooms, as after Logseq's route changes.
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Escape')
            page.go_back()
            wait_shown(page, '2,3,4', '2')
            page.go_back()
            wait_shown(page, '3,4', '2.1')
            results['back_returns_to_the_zoom'] = True

            # A breadcrumb link zooms out, a bullet click zooms in, and the page's link leaves.
            page.locator('main > .lsg-live-crumb a', has_text='a').click()
            wait_shown(page, '2,3,4', '2')
            page.locator('li[data-lsg-line="3"] .bullet').first.click()
            wait_shown(page, '3,4', '2.1')
            page.locator('main > .lsg-live-crumb a').first.click()
            wait_shown(page, '1,2,3,4,5', '')
            results['bullet_and_breadcrumb_zoom'] = True

            # A zoom into a folded block shows its children, and the file keeps its fold.
            page.locator('li[data-lsg-line="5"] .bullet').first.click()
            wait_shown(page, '5,7', '3')
            assert 'collapsed:: true' in neovim.text
            results['zoom_shows_a_folded_blocks_children'] = True

            # Leaving the zoom folds the block again, as the file has it.
            page.locator('main > .lsg-live-crumb a').first.click()
            wait_shown(page, '1,2,3,4,5', '')
            results['zoom_out_folds_again'] = True

            # A block with an `id::` zooms by its id, which a move keeps. Up on the zoomed
            # block's first row stays in the zoom, and moving the zoomed block keeps the zoom.
            neovim.change(None, neovim.text + '- f\n  id:: ' + UUID + '\n\t- g\n')
            wait_shown(page, '1,2,3,4,5,8,10', '')
            page.locator('li[data-lsg-line="8"] .bullet').first.click()
            wait_shown(page, '8,10', UUID)
            page.locator('li[data-lsg-line="10"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function(f'() => ({EDITING})() === "10"')
            page.keyboard.press('ArrowUp')
            page.wait_for_function(f'() => ({EDITING})() === "8"')
            page.keyboard.press('ArrowUp')
            page.wait_for_timeout(300)  # fixed-wait: checks that the key opens no hidden block, which no event marks
            assert page.evaluate(EDITING) == '8', page.evaluate(EDITING)
            page.keyboard.press('Meta+Shift+ArrowUp' if mac else 'Alt+Shift+ArrowUp')
            wait_shown(page, '5,7', UUID)
            assert neovim.text.startswith('- z\n- a\n\t- b\n\t\t- c changed\n- f\n'), neovim.text
            # The editor opens again on the moved block only after the page is redrawn, so
            # Escape waits for it.
            page.wait_for_function(f'() => ({EDITING})() === "5"')
            results['id_block_zoom_follows_a_move'] = True

            # Enter at the end of the zoomed block adds its first child, inside the zoom, even
            # when the block has no children, as Logseq does.
            page.keyboard.press('Escape')
            page.wait_for_selector('li.selected')
            page.keyboard.press('Escape')
            page.locator('li[data-lsg-line="7"] .bullet').first.click()
            wait_shown(page, '7', '3.1')
            page.locator('li[data-lsg-line="7"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function(f'() => ({EDITING})() === "7"')
            page.evaluate('() => document.activeElement.setSelectionRange(99, 99)')
            page.keyboard.press('Enter')
            wait_shown(page, '7,8', '3.1')
            page.wait_for_function(f'() => ({EDITING})() === "8"')
            assert neovim.text.endswith('\t- g\n\t\t-\n- d\n  collapsed:: true\n\t- e\n'), neovim.text
            results['enter_on_the_zoomed_block_adds_a_child'] = True
            page.keyboard.press('Escape')

            # A page opened at the site's zoom address opens zoomed, at the view's own address.
            page.goto(answer['result']['url'] + '#zoom/2', wait_until='load')
            wait_shown(page, '2,3,4', '2')
            results['opens_zoomed'] = True

            assert not errors, errors
            assert (garden / 'pages' / 'Outline.md').read_text() == TEXT, 'the file stays unsaved'
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
