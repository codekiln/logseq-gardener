#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that a live view plugin opens a page, or a page or block in the right sidebar, as Logseq's pushState and openInRightSidebar do"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check a plugin's `host.openPage`, `host.pushState`, `host.replaceState` and
`host.openInSidebar` in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirements `Opening a page from a plugin` and `Opening a page or block in
the sidebar from a plugin`: a page opens by its name in another letter case and tells the
view about the visit, Back returns, `replaceState` leaves no history entry, an anchor becomes
the block's fragment, an alias opens the page that lists it, a name no page has opens an empty
page whose blocks take typing, before the save, once Neovim holds the page's file, another route warns and goes
nowhere, and the sidebar shows a page, a block of another page by its uuid
and a block of the page shown by its name. Prints one JSON line of results.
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

UUID = '6512a0f4-0000-4000-8000-000000000009'
TEXT = '- a pear\n- b\n'


class Neovim(shared.Neovim):
    """The stand-in Neovim, announcing `window/showDocument`, so the server asks it to open
    the page the browser goes to."""

    def request(self, method, params):
        if method == 'initialize':
            params['capabilities']['window'] = {'showDocument': {'support': True}}
        return super().request(method, params)


SIDEBAR = '(text) => [...document.querySelectorAll(".lsg-right-sidebar")].some(side => side.textContent.includes(text))'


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-open-page-', dir=cache) as temp:
        garden = Path(temp)
        for folder in ('logseq', 'pages'):
            (garden / folder).mkdir()
        (garden / 'logseq' / 'config.edn').write_text(shared.CONFIG)
        (garden / 'pages' / 'Pear.md').write_text(TEXT)
        (garden / 'pages' / 'Apple.md').write_text(
            'alias:: Pomme\n\n- an apple\n'
            + ''.join(f'- filler {n}\n' for n in range(60))
            + f'- the core\n  id:: {UUID}\n')
        (garden / 'pages' / 'Fruit.md').write_text('- [[Pomme]]\n')
        neovim = Neovim(lsg, garden)
        uri = (garden / 'pages' / 'Pear.md').as_uri()
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={'width': 1200, 'height': 900})
        errors, warnings, visits = [], [], []
        page.on('pageerror', lambda error: errors.append(str(error)))
        page.on('console', lambda message: message.type == 'warning' and warnings.append(message.text))
        page.on('request', lambda request: request.url.endswith('/_lsg/live/visit')
                and visits.append(json.loads(request.post_data or '{}')))

        def host_module(route):
            body = route.fetch().text().replace('"on-demand"', '"after-load"')
            route.fulfill(body=body, content_type='text/javascript')
        page.route('**/lsg-host-*.mjs', host_module)
        page.route('**/plugins/page-maturity/page-maturity.mjs',
                   lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                               content_type='text/javascript'))
        page.route('**/plugins/sequence-header/sequence-header.mjs',
                   lambda route: route.fulfill(body=shared.LISTENER, content_type='text/javascript'))

        def start(url):
            page.goto(url, wait_until='load')
            page.wait_for_function('window.__host')
            page.wait_for_selector('li[data-lsg-line="1"]')

        def title():
            return page.text_content('main > h1')

        try:
            start(answer['result']['url'])
            pear = page.url

            # A name in another letter case opens the page, tells the view, and Back returns.
            with page.expect_navigation():
                opened = page.evaluate('() => window.__host.openPage("APPLE")')
            assert opened is True, opened
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Apple"')
            assert visits and visits[-1]['route'].lower() == page.evaluate('location.pathname').lower(), visits
            page.go_back(wait_until='load')
            assert page.url == pear, page.url
            results['open_page_by_name'] = True

            # replaceState takes the current entry's place: the history keeps its length, and Fruit
            # stands where Pear stood, before Apple.
            page.wait_for_function('window.__host')
            entries = page.evaluate('history.length')
            with page.expect_navigation():
                page.evaluate('() => window.__host.replaceState("page", { name: "fruit" })')
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Fruit"')
            assert page.evaluate('history.length') == entries, (entries, page.evaluate('history.length'))
            page.go_forward(wait_until='load')
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Apple"')
            page.go_back(wait_until='load')
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Fruit"')
            results['replace_state'] = True

            # An alias opens the page that lists it, at the anchor's block.
            page.wait_for_function('window.__host')
            with page.expect_navigation():
                page.evaluate(f'() => window.__host.pushState("page", {{ name: "pomme" }}, {{ anchor: "ls-block-{UUID}" }})')
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Apple"')
            assert page.evaluate('location.hash') == f'#block-{UUID}', page.url
            results['alias_and_anchor'] = True

            # A name no page has opens an empty page titled as given, as Logseq's page view
            # does, and Neovim opens the file a link to the page opens.
            start(pear)
            neovim.requests.clear()
            with page.expect_navigation():
                opened = page.evaluate('() => window.__host.openPage("Nothing names this")')
            assert opened is True, opened
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Nothing names this"')
            hint = page.evaluate('''() => getComputedStyle(
              document.querySelector("main li.lsg-empty-page"), "::after").content''')
            assert hint == '"Click here to edit..."', hint
            shared.wait_until(page, lambda: any(method == 'window/showDocument' for method, _ in neovim.requests),
                       'Neovim opening the empty page')
            shown = [params['uri'] for method, params in neovim.requests if method == 'window/showDocument']
            assert shown[-1].endswith('/pages/Nothing%20names%20this.md'), shown
            results['unknown_name_opens_an_empty_page'] = True

            # Once Neovim holds the file, typing in the empty block writes the buffer.
            neovim.open(shown[-1], '')
            page.wait_for_selector('li.lsg-empty-page[data-lsg-line="1"]')
            page.locator('li[data-lsg-line="1"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function('() => document.activeElement?.classList.contains("lsg-live-editor")')
            page.keyboard.type('ripe')
            page.keyboard.press('Escape')
            shared.wait_until(page, lambda: neovim.edits >= 1, 'the typed block in the buffer')
            assert neovim.text == '- ripe', neovim.text
            results['empty_page_takes_typing'] = True

            # The page draws the unsaved text, and its blocks keep taking edits before the save,
            # as Logseq lets a person keep typing on a new page.
            page.wait_for_function('''() => [...document.querySelectorAll('main li[data-lsg-line="1"]')]
              .some((item) => item.textContent.includes("ripe") && !item.classList.contains("lsg-empty-page"))''')
            page.locator('li[data-lsg-line="1"]').first.click(position={'x': 40, 'y': 10})
            page.wait_for_function('() => document.activeElement?.classList.contains("lsg-live-editor")')
            page.keyboard.press('End')
            page.keyboard.type(' quince')
            page.keyboard.press('Enter')
            neovim.wait_edits(page, 2)
            assert neovim.text == '- ripe quince\n-', neovim.text
            page.wait_for_function('() => document.activeElement?.classList.contains("lsg-live-editor")')
            page.keyboard.type('soft')
            page.keyboard.press('Escape')
            shared.wait_until(page, lambda: 'soft' in neovim.text, 'the second block in the buffer')
            assert neovim.text.startswith('- ripe quince\n- soft'), neovim.text
            page.wait_for_function('() => document.querySelector("main").textContent.includes("soft")')
            results['empty_page_keeps_typing'] = True

            # Another route warns under the plugin's id and goes nowhere.
            start(pear)
            before = len(warnings)
            assert page.evaluate('() => window.__host.pushState("all-pages")') is False
            assert page.url == pear, page.url
            assert len(warnings) == before + 1 and 'sequence-header' in warnings[-1], warnings
            results['other_route_warns'] = True

            # The sidebar: a page by its name, while the view stays on Pear.
            assert page.evaluate('() => window.__host.openInSidebar("apple")') is True
            page.wait_for_function(SIDEBAR, arg='an apple')
            assert page.url == pear, page.url
            results['sidebar_page'] = True

            # A block of another page by its uuid.
            assert page.evaluate(f'() => window.__host.openInSidebar("{UUID.upper()}")') is True
            page.wait_for_function(SIDEBAR, arg='the core')
            results['sidebar_block_by_uuid'] = True

            # A block of the page shown by the name host.block gives it, with no id::.
            assert page.evaluate('''() => window.__host.openInSidebar(
              window.__host.block(document.querySelector('li[data-lsg-line="2"]')))''') is True
            page.wait_for_function('() => [...document.querySelectorAll(".lsg-right-sidebar .lsg-card")].length === 3')
            results['sidebar_block_of_shown_page'] = True

            # A uuid no block has opens nothing.
            before = len(warnings)
            assert page.evaluate('() => window.__host.openInSidebar("6512a0f4-0000-4000-8000-000000000010")') is False
            assert len(warnings) == before + 1, warnings
            results['sidebar_unknown_warns'] = True
            assert not errors, errors
        finally:
            browser.close()
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
