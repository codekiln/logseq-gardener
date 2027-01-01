#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that the renderer macro slots a site plugin fills follow the page in the live web view"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check `host.onMacroRendererSlotted` in the live web view, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`, and serves a probe in
place of the sequence-header plugin that draws a list into each `:kanban` slot. The checks
follow the scenarios of the requirement `Renderer slots follow the open page`: every slot is
filled once when the page opens, a change to a slot's block fills its new slot and ends the old
one's signal, a change to another block calls nothing, removing a block ends its slots' signals,
a list item the plugin drew keeps its block, and a click on it leaves the block editor closed. A second page turns on a
probe written for API version 1, so each change replaces <main>, and checks that each slot is
filled exactly once per change. Prints one JSON line of results.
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

TEXT = ('- one {{renderer :kanban, todo}}\n- two\n- three {{renderer :other}}\n'
        '\t- child {{renderer :kanban, child}}\n')
CONFIG = '{:file/name-format :triple-lowbar :lsg/plugins [:page-maturity :sequence-header]}\n'

# Stands in for sequence-header: keeps every slot call and draws a list with a clickable item,
# not a button, which the editor ignores anyway, into :kanban slots.
SLOTS = '''export default { id: 'sequence-header', apiVersion: 1, setup(host) {
  window.__host = host;
  window.__calls = [];
  host.onMacroRendererSlotted(({ element, arguments: args, block, signal }) => {
    window.__calls.push({ element, args, line: block?.line ?? null, signal });
    if (args[0] !== ':kanban') return;
    const list = document.createElement('ul');
    const view = document.createElement('li');
    view.className = 'kanban';
    view.textContent = args[1];
    view.addEventListener('click', () => { window.__clicked = (window.__clicked ?? 0) + 1; });
    list.append(view);
    element.append(list);
  });
} };
'''
# Stands in for page-maturity: either does nothing, or listens only for adoption, as a plugin
# written for API version 1 does, which makes each change replace <main>.
QUIET = "export default { id: 'page-maturity', apiVersion: 1, setup() {} };\n"
VERSION_1 = '''export default { id: 'page-maturity', apiVersion: 1, setup(host) {
  window.__adoptions = 0;
  host.onPageAdopted(() => { window.__adoptions++; });
} };
'''
CALLS = '() => window.__calls.map(({ args, line, signal }) => ({ args, line, aborted: signal.aborted }))'


def open_view(playwright, lsg, garden, maturity):
    """Start `lsg lsp` on the page, open its live view with the probes, and wait for the slots."""
    uri = (garden / 'pages' / 'Board.md').as_uri()
    neovim = Neovim(lsg, garden)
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
               lambda route: route.fulfill(body=maturity, content_type='text/javascript'))
    page.route('**/plugins/sequence-header/sequence-header.mjs',
               lambda route: route.fulfill(body=SLOTS, content_type='text/javascript'))
    page.goto(answer['result']['url'], wait_until='load')
    page.wait_for_function('window.__calls?.length === 3')
    return neovim, browser, page, errors


def shown(page, text):
    page.wait_for_function('(text) => document.querySelector("main").textContent.includes(text)', arg=text)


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-renderer-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text(CONFIG)
        (garden / 'pages' / 'Board.md').write_text(TEXT)

        neovim, browser, page, errors = open_view(playwright, lsg, garden, QUIET)
        try:
            # Each slot is filled once, with its arguments and its own block's line.
            calls = page.evaluate(CALLS)
            assert calls == [
                {'args': [':kanban', 'todo'], 'line': 1, 'aborted': False},
                {'args': [':other'], 'line': 3, 'aborted': False},
                {'args': [':kanban', 'child'], 'line': 4, 'aborted': False},
            ], calls
            results['slots_filled_on_open'] = True

            # A list item the plugin drew keeps the browser's list styles, not the outline's, and
            # belongs to the block that holds the slot.
            drawn = page.evaluate('''() => { const item = document.querySelector('main .kanban');
              return { position: getComputedStyle(item).position, line: window.__host.block(item)?.line }; }''')
            assert drawn == {'position': 'static', 'line': 1}, drawn
            results['plugin_list_items_keep_their_block'] = True

            # A change to the slot's block fills the new slot and ends the old one's signal.
            neovim.change(None, neovim.text.replace(':kanban, todo', ':kanban, done'))
            page.wait_for_function('window.__calls.length === 4')
            calls = page.evaluate(CALLS)
            assert calls[3] == {'args': [':kanban', 'done'], 'line': 1, 'aborted': False}, calls
            assert [call['aborted'] for call in calls[:3]] == [True, False, False], calls
            assert page.locator('main .kanban').all_text_contents() == ['done', 'child']
            results['changed_block_refilled'] = True

            # A change to a block without a slot calls nothing and ends no signal.
            neovim.change(None, neovim.text.replace('- two', '- two, typed'))
            shown(page, 'two, typed')
            calls = page.evaluate(CALLS)
            assert len(calls) == 4 and not any(call['aborted'] for call in calls[1:]), calls
            results['other_block_calls_nothing'] = True

            # A click on what the plugin drew runs its handler and leaves the block editor closed.
            page.locator('main .kanban', has_text='done').click()
            page.wait_for_function('window.__clicked === 1')
            assert page.locator('.lsg-live-editor').count() == 0
            results['click_in_slot_keeps_editor_closed'] = True

            # Removing a block ends the signals of its slots and its child's.
            neovim.change(None, '- one {{renderer :kanban, done}}\n- two, typed\n')
            page.wait_for_function('() => !document.querySelector("main").textContent.includes("three")')
            calls = page.evaluate(CALLS)
            assert len(calls) == 4 and calls[1]['aborted'] and calls[2]['aborted'] and not calls[3]['aborted'], calls
            results['removed_block_ends_signals'] = True
            assert not errors, errors
            browser.close()
        finally:
            neovim.stop()

        # With a version 1 plugin active, each change replaces <main>, and each slot is filled
        # once from the change, not again from the plugin's adoption.
        neovim, browser, page, errors = open_view(playwright, lsg, garden, VERSION_1)
        try:
            page.wait_for_function('window.__adoptions === 1')
            neovim.change(None, neovim.text.replace('- two', '- two, typed'))
            page.wait_for_function('window.__adoptions === 2')
            calls = page.evaluate(CALLS)
            assert [call['args'] for call in calls[3:]] == [[':kanban', 'todo'], [':other'], [':kanban', 'child']], calls
            assert all(call['aborted'] for call in calls[:3]), calls
            assert page.locator('main .kanban').count() == 2
            results['version_1_one_call_per_slot'] = True
            assert not errors, errors
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
