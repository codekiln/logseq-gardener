#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that More and a right-click on the title in the live web view show Logseq's page items and that each one acts on the page through Neovim"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check Logseq's page items in the live web view's More, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`, which here also
announces `window/showDocument`, answers `lsg/favorite` as lsg's plugin does by running
`lsg.toggleFavorite`, and writes an edit of another file to disk. The checks follow
the requirements of `live-web-view` for the page items: More shows them in Logseq's order and
labels, Make public writes `public:: true` through the buffer, Add to favorites writes
`:favorites` and turns into Unfavorite, Copy page URL copies Logseq's address, Delete page asks
Logseq's question, keeps the page on Cancel and on Yes moves its file to `logseq/.recycle/`, Open with
default app and Open in directory ask the editor to open the file and its folder, a right-click
on the page's title opens the same items at the pointer, even over a selection, and a zoomed view
shows only the site's items and keeps the browser's menu on the title. Prints one JSON line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import tempfile
import threading
import time
from urllib.parse import unquote, urlparse

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
parity = shared.parity

TEXT = '- a\n\t- b\n- c\n'

# The labels of the items More shows, in order.
SHOWN = '''() => [...document.querySelectorAll('#lsg-more-menu [role="menuitem"]')]
  .filter(item => item.getClientRects().length).map(item => item.textContent)'''


class Neovim(shared.Neovim):
    """The stand-in Neovim, announcing `window/showDocument` and applying an edit of a file it
    has not opened, such as `logseq/config.edn`, to that file."""

    def __init__(self, lsg, garden):
        self.garden = garden
        super().__init__(lsg, garden)

    def request(self, method, params):
        if method == 'initialize':
            params['capabilities']['window'] = {'showDocument': {'support': True}}
        return super().request(method, params)

    def server_request(self, message):
        if message['method'] == 'lsg/favorite':
            # lsg's plugin runs `lsg.toggleFavorite` on the page, as `\F` does.
            self.send({'jsonrpc': '2.0', 'id': message['id'], 'result': {}})
            arguments = [message['params']]
            threading.Thread(target=lambda: self.request('workspace/executeCommand', {
                'command': 'lsg.toggleFavorite', 'arguments': arguments}), daemon=True).start()
            return
        if message['method'] == 'lsg/deletePage':
            # lsg's plugin runs `lsg.deletePage` on the page, as `\D` does after its question.
            self.send({'jsonrpc': '2.0', 'id': message['id'], 'result': {}})
            self.requests.append(('delete', message['params']))
            arguments = [message['params']]
            threading.Thread(target=lambda: self.request('workspace/executeCommand', {
                'command': 'lsg.deletePage', 'arguments': arguments}), daemon=True).start()
            return
        if message['method'] == 'workspace/applyEdit':
            change = message['params']['edit']['documentChanges'][0]
            uri = change['textDocument']['uri']
            if uri != self.uri:
                path = Path(unquote(urlparse(uri).path))
                text = path.read_text()
                lines = text.split('\n')
                for edit in reversed(change['edits']):
                    offset = lambda p: sum(len(line) + 1 for line in lines[:p['line']]) + p['character']
                    text = text[:offset(edit['range']['start'])] + edit['newText'] + text[offset(edit['range']['end']):]
                path.write_text(text)
                self.send({'jsonrpc': '2.0', 'id': message['id'], 'result': {'applied': True}})
                self.notify('workspace/didChangeWatchedFiles', {'changes': [{'uri': uri, 'type': 2}]})
                self.requests.append(('config', uri))
                return
        super().server_request(message)


# The labels of the menu a right-click on the title opens.
TITLE_MENU = '''() => [...document.querySelectorAll('.lsg-live-block-menu[aria-label="Page"] [role=menuitem] .lsg-live-menu-label')]
  .map(label => label.textContent)'''
# The question and the focused button of the Delete page dialog.
CONFIRM = '''() => [document.querySelector('.lsg-live-confirm h3')?.textContent, document.activeElement?.textContent]'''
SELECTED = '''() => document.querySelectorAll('main li.selected').length'''


def open_title_menu(page):
    """Right-click the page's title and return the labels of the menu it opens."""
    page.click('main > h1', button='right')
    page.wait_for_selector('.lsg-live-block-menu[aria-label="Page"]')
    return page.evaluate(TITLE_MENU)


def open_more(page):
    """Open More and wait for the page items, or for the site's items alone when zoomed."""
    page.click('[data-lsg-more]')
    page.wait_for_selector('#lsg-more-menu:not([hidden])')
    page.wait_for_timeout(200)  # fixed-wait: the items relabel on the server's answer, which no event marks


def wait_for(check, what):
    deadline = time.monotonic() + 10
    while not check() and time.monotonic() < deadline:
        time.sleep(0.05)
    assert check(), what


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-page-menu-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        config = garden / 'logseq' / 'config.edn'
        config.write_text('{:file/name-format :triple-lowbar\n :favorites []}\n')
        (garden / 'pages' / 'Big Pear.md').write_text(TEXT)
        uri = (garden / 'pages' / 'Big Pear.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            browser = playwright.chromium.launch()
            context = browser.new_context(viewport={'width': 1000, 'height': 900})
            context.grant_permissions(['clipboard-read', 'clipboard-write'])
            page = context.new_page()
            errors = []
            page.on('pageerror', lambda error: errors.append(str(error)))
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_selector('li[data-lsg-line="1"]')

            open_more(page)
            shown = page.evaluate(SHOWN)
            assert shown[:7] == ['Add to favorites', 'Copy page URL', 'Delete page', 'View as slides',
                                 'Open in directory', 'Open with default app', 'Make public'], shown
            assert 'Toggle theme' in shown, shown
            results['items_in_logseq_order'] = True
            page.keyboard.press('Escape')

            # A right-click on the title opens the same page items at the pointer, without the
            # site's theme items, and `Escape` closes it.
            shown = open_title_menu(page)
            assert shown == ['Add to favorites', 'Copy page URL', 'Delete page', 'View as slides',
                             'Open in directory', 'Open with default app', 'Make public'], shown
            page.keyboard.press('Escape')
            page.wait_for_selector('.lsg-live-block-menu', state='detached')
            # It opens over a selection too, where another right-click opens the selection menu.
            page.locator('li[data-lsg-line="1"] .bullet').first.click(button='right')
            page.wait_for_selector('.lsg-live-block-menu[aria-label="Block"]')
            page.keyboard.press('Escape')
            assert page.evaluate(SELECTED) == 1
            assert open_title_menu(page)[0] == 'Add to favorites'
            page.keyboard.press('Escape')
            page.keyboard.press('Escape')
            page.wait_for_function(f'() => ({SELECTED})() === 0')
            results['title_menu'] = True

            # Delete page asks Logseq's question with the focus on Yes, and Cancel, or Escape,
            # keeps the page and asks Neovim nothing.
            for close in ['Cancel', 'Escape']:
                open_more(page)
                page.click('[data-lsg-live-page="delete"]')
                page.wait_for_selector('.lsg-live-confirm')
                question = page.evaluate(CONFIRM)
                assert question == ['Are you sure you want to delete this page and its file?', 'Yes'], question
                if close == 'Cancel':
                    page.click('.lsg-live-confirm button:has-text("Cancel")')
                else:
                    page.keyboard.press('Escape')
                page.wait_for_selector('.lsg-live-confirm', state='detached')
            page.wait_for_timeout(200)  # fixed-wait: a request to Neovim would follow the click
            assert not any(method == 'delete' for method, _ in neovim.requests), neovim.requests
            assert (garden / 'pages' / 'Big Pear.md').exists()
            results['delete_cancel'] = True

            # Make public writes `public:: true` above the outline, in one edit.
            open_more(page)
            page.click('[data-lsg-live-page="public"]')
            wait_for(lambda: neovim.edits == 1, neovim.edits)
            assert neovim.text == 'public:: true\n' + TEXT, neovim.text
            # A change to the page's properties shows once the page is saved, as the view says.
            page.wait_for_function('() => document.getElementById("lsg-live-notice")?.textContent.includes("save")')
            neovim.save(garden / 'pages' / 'Big Pear.md')
            page.wait_for_selector('li[data-lsg-line="2"] >> text=a')
            results['make_public'] = True

            # Add to favorites writes `:favorites`, and More then shows Unfavorite and Make private.
            open_more(page)
            page.click('[data-lsg-live-page="favorite"]')
            wait_for(lambda: '"Big Pear"' in config.read_text(), config.read_text())
            open_more(page)
            page.wait_for_function('() => document.querySelector(\'[data-lsg-live-page="favorite"]\').textContent === "Unfavorite"')
            page.wait_for_function('() => document.querySelector(\'[data-lsg-live-page="public"]\').textContent === "Make private"')
            results['favorite_and_labels'] = True

            # Copy page URL copies Logseq's address of the page.
            page.click('[data-lsg-live-page="copy-url"]')
            page.wait_for_timeout(200)  # fixed-wait: the clipboard write has no event the page can see
            copied = page.evaluate('() => navigator.clipboard.readText()')
            assert copied == f'logseq://graph/{garden.name}?page=Big%20Pear', copied
            results['copy_page_url'] = True

            # An item of the title's menu does what More's does: Unfavorite takes the page out.
            assert open_title_menu(page)[0] == 'Unfavorite'
            page.click('.lsg-live-block-menu[aria-label="Page"] [role=menuitem]:has-text("Unfavorite")')
            wait_for(lambda: '"Big Pear"' not in config.read_text(), config.read_text())
            page.wait_for_selector('.lsg-live-block-menu', state='detached')
            page.wait_for_timeout(200)  # fixed-wait: the plugin's config save has no event the page can see
            assert open_title_menu(page)[0] == 'Add to favorites'
            page.keyboard.press('Escape')
            results['title_menu_runs_item'] = True

            # The two opening items ask the editor to open the file and its folder.
            for item, target in [('open-file', uri), ('open-folder', (garden / 'pages').as_uri())]:
                neovim.requests.clear()
                open_more(page)
                page.click(f'[data-lsg-live-page="{item}"]')
                wait_for(lambda: any(method == 'window/showDocument' for method, _ in neovim.requests), neovim.requests)
                params = next(params for method, params in neovim.requests if method == 'window/showDocument')
                assert unquote(params['uri']).rstrip('/') == unquote(target).rstrip('/'), (params, target)
                assert params['external'] is True, params
            results['open_file_and_folder'] = True

            # Zoomed into a block, More shows only the site's items.
            page.keyboard.press('Escape')
            line = next(number for number, text in enumerate(neovim.text.splitlines(), 1) if text == '- a')
            page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
            try:
                page.wait_for_function('() => document.activeElement?.classList.contains("lsg-live-editor")', timeout=5000)
            except Exception:
                raise AssertionError(page.evaluate('() => [document.activeElement?.outerHTML?.slice(0, 200), document.querySelector("main ul.outline")?.outerHTML?.slice(0, 1500), document.getElementById("lsg-live-notice")?.textContent]'))
            mac = page.evaluate('() => /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? "")')
            page.keyboard.press('Meta+Period' if mac else 'Alt+ArrowRight')
            try:
                page.wait_for_function('() => location.hash.startsWith("#live-zoom/")', timeout=10000)
            except Exception:
                raise AssertionError(page.evaluate('() => [location.href, document.activeElement?.outerHTML?.slice(0, 200)]'))
            page.keyboard.press('Escape')
            open_more(page)
            shown = page.evaluate(SHOWN)
            assert not any(label in shown for label in ['Unfavorite', 'Copy page URL', 'Make private']), shown
            results['zoomed_shows_site_items'] = True
            page.keyboard.press('Escape')
            # Zoomed, a right-click on the title keeps the browser's menu.
            kept = page.evaluate('''() => {
              const title = document.querySelector('main > h1');
              const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true, view: window });
              return title.dispatchEvent(event);
            }''')
            page.wait_for_timeout(200)  # fixed-wait: the menu would open after the state request
            assert kept and page.locator('.lsg-live-block-menu').count() == 0
            results['zoomed_keeps_browser_menu'] = True

            # Back on the whole page, Delete page and Yes ask Neovim to delete it, and the file
            # moves to `logseq/.recycle/`.
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_selector('li[data-lsg-line]')
            open_more(page)
            page.click('[data-lsg-live-page="delete"]')
            page.wait_for_selector('.lsg-live-confirm')
            page.keyboard.press('Enter')
            wait_for(lambda: (garden / 'logseq' / '.recycle' / 'pages_Big Pear.md').exists(), neovim.requests)
            assert not (garden / 'pages' / 'Big Pear.md').exists()
            assert ('delete', {'textDocument': {'uri': uri}}) in neovim.requests, neovim.requests
            results['delete_yes'] = True

            assert not errors, errors
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
