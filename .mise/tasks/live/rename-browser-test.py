#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that a click on the page's title in the live web view renames the page through Neovim, as Logseq's title does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check renaming a page from its title in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`, which here also
advertises the `rename` and `delete` file operations and applies a rename's whole workspace
edit to the garden, reopening the renamed page's buffer under its new name. The checks follow
the scenarios of the requirement `Rename a page by editing its title`: the same name closes
the input, an empty name warns and puts the old name back, Cancel and `Escape`, in the input
and in the dialog, change nothing,
Yes renames the page and its links and goes to the renamed page, a name another page has
merges into that page, and a journal's title opens no input. A plugin's `host.renamePage`,
checked against the requirement `Renaming a page from a plugin`, renames a page the browser
doesn't show and its links while the browser stays, renames the page shown and goes to it, and
shows Logseq's error for an empty name. Prints one JSON line of results.
"""
import argparse
import importlib.util
import json
from pathlib import Path
import tempfile
from urllib.parse import unquote, urlparse

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('plugin_browser_test', HERE / 'plugin-browser-test.py')
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
parity = shared.parity

TEXT = '- a\n- b\n'
# The question of the open dialog and the focused button.
DIALOG = '''() => [document.querySelector('.lsg-live-confirm h3')?.textContent, document.activeElement?.textContent]'''
INPUT = '''() => { const input = document.querySelector('main > h1 > input');
  return input ? [input.value, document.activeElement === input] : null; }'''


def path_of(uri):
    return Path(unquote(urlparse(uri).path))


def edited(text, edits):
    """`text` after the LSP text edits `edits`."""
    lines = text.split('\n')
    offset = lambda p: sum(len(line) + 1 for line in lines[:p['line']]) + p['character']
    for edit in sorted(edits, key=lambda e: offset(e['range']['start']), reverse=True):
        text = text[:offset(edit['range']['start'])] + edit['newText'] + text[offset(edit['range']['end']):]
    return text


class Neovim(shared.Neovim):
    """The stand-in Neovim, advertising file renames and deletes, and applying a rename's edit
    to the files as Neovim does: the buffer of a renamed file reopens under its new name, and
    the buffer of a deleted one closes."""

    def request(self, method, params):
        if method == 'initialize':
            params['capabilities']['workspace']['workspaceEdit']['resourceOperations'] = ['rename', 'delete']
        return super().request(method, params)

    def server_request(self, message):
        if message['method'] != 'workspace/applyEdit' or message['params'].get('label') != 'Rename page':
            super().server_request(message)
            return
        self.requests.append(('rename', message['params']['edit']))
        changed = []
        for change in message['params']['edit']['documentChanges']:
            kind = change.get('kind')
            if kind == 'rename':
                old, new = change['oldUri'], change['newUri']
                path_of(new).parent.mkdir(parents=True, exist_ok=True)
                path_of(old).rename(path_of(new))
                changed += [(old, 3), (new, 1)]
                if old == self.uri:
                    self.notify('textDocument/didClose', {'textDocument': {'uri': old}})
                    self.open(new, path_of(new).read_text())
            elif kind == 'delete':
                path_of(change['uri']).unlink()
                changed.append((change['uri'], 3))
                if change['uri'] == self.uri:
                    self.notify('textDocument/didClose', {'textDocument': {'uri': self.uri}})
                    self.uri = ''
            else:
                uri = change['textDocument']['uri']
                path = path_of(uri)
                path.write_text(edited(path.read_text(), change['edits']))
                changed.append((uri, 2))
        self.send({'jsonrpc': '2.0', 'id': message['id'], 'result': {'applied': True}})
        self.notify('workspace/didChangeWatchedFiles',
                    {'changes': [{'uri': uri, 'type': kind} for uri, kind in changed]})

    def renames(self):
        return [params for method, params in self.requests if method == 'rename']


def click_title(page):
    page.click('main > h1')
    page.wait_for_selector('main > h1 > input')


def plugin_renames(lsg, results, cache):
    """A plugin renames pages with host.renamePage, with no question, through Neovim."""
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-plugin-rename-', dir=cache) as temp:
        garden = Path(temp)
        for folder in ('logseq', 'pages'):
            (garden / folder).mkdir()
        (garden / 'logseq' / 'config.edn').write_text(shared.CONFIG)
        (garden / 'pages' / 'Pear.md').write_text(TEXT)
        (garden / 'pages' / 'Apple.md').write_text('- [[Fruit]] and [[Pear]]\n')
        (garden / 'pages' / 'Fruit.md').write_text('- fruit\n')
        neovim = Neovim(lsg, garden)
        uri = (garden / 'pages' / 'Pear.md').as_uri()
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        browser = playwright.chromium.launch()
        page = browser.new_page()
        errors = []
        page.on('pageerror', lambda error: errors.append(str(error)))

        def host_module(route):
            body = route.fetch().text().replace('"on-demand"', '"after-load"')
            route.fulfill(body=body, content_type='text/javascript')
        page.route('**/lsg-host-*.mjs', host_module)
        page.route('**/plugins/page-maturity/page-maturity.mjs',
                   lambda route: route.fulfill(body="export default { id: 'page-maturity', apiVersion: 1, setup() {} };",
                                               content_type='text/javascript'))
        page.route('**/plugins/sequence-header/sequence-header.mjs',
                   lambda route: route.fulfill(body=shared.LISTENER, content_type='text/javascript'))
        rename = '([old, name]) => window.__host.renamePage(old, name)'
        try:
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_function('window.__host')

            # A page the browser doesn't show: its file and its links change, and the browser stays.
            shown = page.url
            result = page.evaluate(rename, ['fruit', 'Fruits'])
            assert result == {'landed': True}, result
            assert not (garden / 'pages' / 'Fruit.md').exists()
            assert (garden / 'pages' / 'Fruits.md').read_text() == '- fruit\n'
            assert (garden / 'pages' / 'Apple.md').read_text() == '- [[Fruits]] and [[Pear]]\n'
            assert page.url == shown, page.url
            assert neovim.renames(), 'the rename went through Neovim'
            results['plugin_renames_another_page'] = True

            # An empty name shows Logseq's error and sends nothing.
            asked = len(neovim.renames())
            result = page.evaluate(rename, ['pear', ' '])
            assert result == {'landed': False, 'reason': 'refused'}, result
            page.wait_for_selector('.lsg-live-toast >> text=Please use a valid name, empty name is not allowed!')
            assert len(neovim.renames()) == asked
            results['plugin_empty_name_warns'] = True

            # The page shown: the browser goes to the renamed page.
            with page.expect_navigation():
                result = page.evaluate(rename, ['Pear', 'Pears'])
            assert result == {'landed': True}, result
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Pears"')
            assert (garden / 'pages' / 'Apple.md').read_text() == '- [[Fruits]] and [[Pears]]\n'
            results['plugin_renames_the_shown_page'] = True
            assert not errors, errors
        finally:
            browser.close()
            neovim.stop()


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-rename-', dir=cache) as temp:
        garden = Path(temp)
        for folder in ('logseq', 'pages', 'journals'):
            (garden / folder).mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Pear.md').write_text(TEXT)
        (garden / 'pages' / 'Apple.md').write_text('- [[Pear]]\n')
        (garden / 'pages' / 'Fruit.md').write_text('- fruit\n')
        (garden / 'journals' / '2026_12_30.md').write_text('- walked\n')
        neovim = Neovim(lsg, garden)
        uri = (garden / 'pages' / 'Pear.md').as_uri()
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={'width': 1200, 'height': 900})
        errors = []
        page.on('pageerror', lambda error: errors.append(str(error)))
        try:
            page.goto(answer['result']['url'], wait_until='load')
            page.wait_for_selector('li[data-lsg-line="1"]')
            page.wait_for_function('() => document.documentElement.hasAttribute("data-lsg-live-title")')

            # The same name closes the input and sends nothing.
            click_title(page)
            assert page.evaluate(INPUT) == ['Pear', True], page.evaluate(INPUT)
            page.keyboard.press('Enter')
            page.wait_for_function('() => !document.querySelector("main > h1 > input")')
            assert page.text_content('main > h1') == 'Pear'
            results['same_name_closes'] = True

            # An empty name warns and puts the old name back in the input.
            click_title(page)
            page.fill('main > h1 > input', '')
            page.keyboard.press('Enter')
            page.wait_for_selector('.lsg-live-toast >> text=Illegal page name!')
            assert page.evaluate(INPUT) == ['Pear', True], page.evaluate(INPUT)
            results['empty_name_warns'] = True

            # Escape puts the old name back and closes the input.
            page.fill('main > h1 > input', 'Pears')
            page.keyboard.press('Escape')
            page.wait_for_function('() => !document.querySelector("main > h1 > input")')
            assert page.text_content('main > h1') == 'Pear'
            results['escape_keeps_the_name'] = True

            # Cancel puts the old name back in the input, which keeps the focus.
            click_title(page)
            page.fill('main > h1 > input', 'Pears')
            page.keyboard.press('Enter')
            page.wait_for_selector('.lsg-live-confirm')
            assert page.evaluate(DIALOG) == ['Do you really want to change the page name to “Pears”?', 'Yes'], page.evaluate(DIALOG)
            page.click('.lsg-live-confirm button:text("Cancel")')
            page.wait_for_function('() => !document.querySelector(".lsg-live-confirm")')
            assert page.evaluate(INPUT) == ['Pear', True], page.evaluate(INPUT)
            # `Escape` in the dialog answers as Cancel does, and leaves the input open.
            page.fill('main > h1 > input', 'Pears')
            page.keyboard.press('Enter')
            page.wait_for_selector('.lsg-live-confirm')
            page.keyboard.press('Escape')
            page.wait_for_function('() => !document.querySelector(".lsg-live-confirm")')
            assert page.evaluate(INPUT) == ['Pear', True], page.evaluate(INPUT)
            page.keyboard.press('Escape')
            assert neovim.renames() == [], neovim.renames()
            results['cancel_changes_nothing'] = True

            # Yes renames the file and the links, and the browser goes to the renamed page.
            click_title(page)
            page.fill('main > h1 > input', 'Pears')
            page.keyboard.press('Enter')
            page.wait_for_selector('.lsg-live-confirm')
            with page.expect_navigation():
                page.keyboard.press('Enter')
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Pears"')
            assert '/Pears/' in page.url, page.url
            assert len(neovim.renames()) == 1, neovim.renames()
            assert not (garden / 'pages' / 'Pear.md').exists()
            assert (garden / 'pages' / 'Pears.md').read_text() == TEXT
            assert (garden / 'pages' / 'Apple.md').read_text() == '- [[Pears]]\n'
            results['yes_renames'] = True

            # A name another page has merges into that page, and the browser goes to it.
            page.wait_for_function('() => document.documentElement.hasAttribute("data-lsg-live-title")')
            page.wait_for_selector('li[data-lsg-line="1"]')
            click_title(page)
            page.fill('main > h1 > input', 'fruit')
            page.keyboard.press('Enter')
            page.wait_for_selector('.lsg-live-confirm')
            assert page.evaluate(DIALOG)[0] == 'Page “fruit” already exists, merge to it?', page.evaluate(DIALOG)
            with page.expect_navigation():
                page.click('.lsg-live-confirm button:text("Yes")')
            page.wait_for_function('() => document.querySelector("main > h1")?.textContent === "Fruit"')
            assert not (garden / 'pages' / 'Pears.md').exists()
            assert '- a' in (garden / 'pages' / 'Fruit.md').read_text()
            assert (garden / 'pages' / 'Apple.md').read_text() == '- [[Fruit]]\n'
            results['merges'] = True

            # A journal's title opens no input.
            journal = garden / 'journals' / '2026_12_30.md'
            neovim.open(journal.as_uri(), '- walked\n')
            page.goto(answer['result']['url'].split('_lsg/')[0] + f'_lsg/open?file={journal}', wait_until='load')
            page.wait_for_selector('text=walked')
            page.click('main > h1')
            page.wait_for_timeout(300)  # fixed-wait: checks that the click opens nothing, which no event marks
            assert page.query_selector('main > h1 > input') is None
            results['journal_keeps_its_title'] = True

            assert not errors, errors
        finally:
            browser.close()
            neovim.stop()
    plugin_renames(lsg, results, cache)
    print(json.dumps(results))


if __name__ == '__main__':
    main()
