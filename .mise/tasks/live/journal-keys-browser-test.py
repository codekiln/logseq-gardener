#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that g n, g p and g t open the next, previous and tomorrow's journal in the live web view, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the live web view's journal keys, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`, which here also
announces `window/showDocument`. The checks follow the scenarios of the requirement `Go to the
next, previous or tomorrow's journal with Logseq's keys`: the palette and the site search list
the keys, `g n` on a journal opens the next day's journal with no file as an empty page and asks
Neovim to show it, `g p` returns, `g t` opens tomorrow's journal, typing `gn` in the block
editor opens nothing, and a garden with journals off has no keys. Prints one JSON line of results.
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
parity = shared.parity

TEXT = '- a\n- b\n'
PALETTE = '() => [...document.querySelectorAll(".lsg-live-palette li")].map(li => li.querySelector(".lsg-live-palette-name").textContent)'


class Neovim(shared.Neovim):
    """The stand-in Neovim, announcing `window/showDocument`."""

    def request(self, method, params):
        if method == 'initialize':
            params['capabilities']['window'] = {'showDocument': {'support': True}}
        return super().request(method, params)

    def shown(self):
        """The journals the server asked to show; a click on a block shows its page too."""
        return [Path(params['uri']).name for method, params in self.requests
                if method == 'window/showDocument' and '/journals/' in params['uri']]


def garden_at(temp, config):
    garden = Path(temp)
    for folder in ('logseq', 'pages', 'journals'):
        (garden / folder).mkdir()
    (garden / 'logseq' / 'config.edn').write_text(config)
    (garden / 'pages' / 'Outline.md').write_text(TEXT)
    (garden / 'journals' / '2026_12_30.md').write_text('- walked\n')
    return garden


def start(playwright, lsg, garden):
    uri = (garden / 'pages' / 'Outline.md').as_uri()
    neovim = Neovim(lsg, garden)
    neovim.open(uri, TEXT)
    answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
    browser = playwright.chromium.launch()
    page = browser.new_page(viewport={'width': 1200, 'height': 900})
    errors = []
    page.on('pageerror', lambda error: errors.append(str(error)))
    url = answer['result']['url']
    page.goto(url, wait_until='load')
    page.wait_for_selector('li[data-lsg-line="1"]')
    return neovim, browser, page, url, errors


def press(page, keys):
    for key in keys:
        page.keyboard.press(key)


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
    with sync_playwright() as playwright:
        with tempfile.TemporaryDirectory(prefix='lsg-live-journal-', dir=cache) as temp:
            garden = garden_at(temp, '{:file/name-format :triple-lowbar}\n')
            neovim, browser, page, url, errors = start(playwright, lsg, garden)
            try:
                # The palette and the site search list the keys.
                page.keyboard.press('ControlOrMeta+Shift+P')
                page.wait_for_selector('.lsg-live-palette input')
                page.keyboard.type('journal')
                names = page.evaluate(PALETTE)
                assert 'Go to next journal' in names and 'Go to previous journal' in names, names
                page.keyboard.press('Escape')
                # The search starter loads after the page's first paint and shows the search
                # button once it listens for Mod+K. A key pressed before then does nothing, so
                # on a busy machine, such as just after a build, the test waited for a dialog
                # that never opened (issue #2588).
                page.wait_for_selector('[data-lsg-search]', state='visible')
                page.keyboard.press('ControlOrMeta+k')
                page.wait_for_selector('#lsg-search-input')
                page.keyboard.type('tomorrow')
                page.wait_for_function('() => document.querySelector("#lsg-search-results")?.textContent.includes("Go to tomorrow")')
                page.evaluate('() => document.querySelector("#lsg-search-dialog").close()')
                results['keys_are_listed'] = True

                # Typing in the block editor opens no journal.
                page.locator('li[data-lsg-line="1"]').first.click(position={'x': 40, 'y': 10})
                page.wait_for_function('() => document.activeElement?.classList.contains("lsg-live-editor")')
                page.keyboard.type('gn')
                page.wait_for_timeout(300)  # fixed-wait: checks that the keys open nothing, which no event marks
                assert page.evaluate('() => document.activeElement.value') == 'agn'
                assert neovim.shown() == [], neovim.shown()
                page.keyboard.press('Escape')
                page.keyboard.press('Escape')
                results['editor_keeps_the_keys'] = True

                # `g n` on a journal opens the next day, which has no file, as an empty page.
                journal = garden / 'journals' / '2026_12_30.md'
                page.goto(url.split('_lsg/')[0] + f'_lsg/open?file={journal}', wait_until='load')
                page.wait_for_selector('text=walked')
                with page.expect_navigation():
                    press(page, ['g', 'n'])
                page.wait_for_function('() => document.querySelector("main h1")?.textContent.includes("Dec 31st, 2026")')
                empty = page.evaluate('location.pathname')
                assert not (garden / 'journals' / '2026_12_31.md').exists()
                results['next_opens_an_empty_journal'] = True

                # `g p` returns to the day before, and Back works.
                with page.expect_navigation():
                    press(page, ['g', 'p'])
                page.wait_for_selector('text=walked')
                page.go_back(wait_until='load')
                assert page.evaluate('location.pathname') == empty
                results['previous_returns'] = True

                # `g t` opens tomorrow's journal.
                with page.expect_navigation():
                    press(page, ['g', 't'])
                page.wait_for_selector('main h1')
                results['tomorrow_opens'] = True

                shown = neovim.shown()
                assert shown[:2] == ['2026_12_31.md', '2026_12_30.md'], shown
                assert len(shown) == 3, shown
                assert not errors, errors
            finally:
                browser.close()
                neovim.stop()

        # With journals off, the keys are neither listed nor bound.
        with tempfile.TemporaryDirectory(prefix='lsg-live-journal-off-', dir=cache) as temp:
            garden = garden_at(temp, '{:file/name-format :triple-lowbar :feature/enable-journals? false}\n')
            neovim, browser, page, url, errors = start(playwright, lsg, garden)
            try:
                page.keyboard.press('ControlOrMeta+Shift+P')
                page.wait_for_selector('.lsg-live-palette input')
                names = page.evaluate(PALETTE)
                assert not [name for name in names if 'journal' in name or 'tomorrow' in name], names
                page.keyboard.press('Escape')
                press(page, ['g', 'n'])
                page.wait_for_timeout(300)  # fixed-wait: checks that the keys open nothing, which no event marks
                assert '/Outline/' in page.url, page.url
                assert neovim.shown() == [], neovim.shown()
                assert not errors, errors
                results['journals_off_has_no_keys'] = True
            finally:
                browser.close()
                neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
