#!/usr/bin/env -S uv run --quiet --script
#MISE description="Verify in Chromium that Mod+O and Mod+Shift+O follow the link nearest the caret in the live web view's block editor, as Logseq does"
#USAGE flag "--binary <path>" help="lsg binary to run (default: a debug build of this checkout)"
#USAGE flag "-h --help" help="Show task help"
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright==1.60.0"]
# ///
"""Check the live web view's link keys, with `lsg lsp` and Chromium.

The script plays Neovim with the stand-in from `plugin-browser-test.py`. The checks follow the
scenarios of the requirement `Follow a link from the block editor with Logseq's keys`: a block
with no link sends nothing, a web address opens in a new tab, the typed text is saved before
the nearest tag opens and the browser tells the view about the visit, a block reference
goes to its block, and Mod+Shift+O shows the page in the right sidebar and keeps editing.
Prints one JSON line of results.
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

UUID = '6790b2f4-0000-4000-8000-000000000001'
TEXT = (f'- ## plain text\n- see https://example.com/page and #Apple\n- go\n- ref (({UUID}))\n'
        f'- target\n  id:: {UUID}\n')

EDITOR = '() => document.activeElement?.classList.contains("lsg-live-editor") && !document.activeElement.readOnly'


def line_of(text, name):
    """The line, from 1, of the block of `text` that starts with `name`."""
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip().startswith('- ' + name):
            return number
    raise AssertionError((name, text))


def open_editor(page, line, caret=None):
    """Click the block at `line` and put the editor's caret at `caret`, or at the end."""
    page.locator(f'li[data-lsg-line="{line}"]').first.click(position={'x': 40, 'y': 10})
    page.wait_for_function(f'() => document.activeElement?.closest("li")?.dataset.lsgLine === "{line}"')
    at = 'e.value.length' if caret is None else str(caret)
    page.evaluate(f'() => {{ const e = document.activeElement; e.setSelectionRange({at}, {at}); }}')


def wait_edits(page, neovim, edits):
    deadline = time.monotonic() + 10
    while neovim.edits < edits and time.monotonic() < deadline:
        page.wait_for_timeout(50)  # fixed-wait: polls the stand-in Neovim, which the page can't see
    assert neovim.edits == edits, (neovim.edits, edits, neovim.text)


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
    with sync_playwright() as playwright, tempfile.TemporaryDirectory(prefix='lsg-live-link-', dir=cache) as temp:
        garden = Path(temp)
        (garden / 'logseq').mkdir()
        (garden / 'pages').mkdir()
        (garden / 'logseq' / 'config.edn').write_text('{:file/name-format :triple-lowbar}\n')
        (garden / 'pages' / 'Outline.md').write_text(TEXT)
        (garden / 'pages' / 'Apple.md').write_text('- an apple\n')
        (garden / 'pages' / 'Pear.md').write_text('- a pear in the sidebar\n')
        uri = (garden / 'pages' / 'Outline.md').as_uri()
        neovim = Neovim(lsg, garden)
        neovim.open(uri, TEXT)
        answer = neovim.request('workspace/executeCommand', {'command': 'lsg.liveView', 'arguments': [uri]})
        try:
            browser = playwright.chromium.launch()
            context = browser.new_context(viewport={'width': 1200, 'height': 900})
            context.route('https://example.com/**', lambda route: route.fulfill(body='<title>Example</title>'))
            page = context.new_page()
            errors = []
            page.on('pageerror', lambda error: errors.append(str(error)))
            visits = []
            page.on('request', lambda request: request.url.endswith('/_lsg/live/visit')
                    and visits.append(json.loads(request.post_data or '{}')))
            url = answer['result']['url']
            page.goto(url, wait_until='load')
            page.wait_for_selector('li[data-lsg-line="1"]')

            # A heading with no link sends nothing and keeps the editor open: `##` is no tag.
            open_editor(page, 1)
            page.keyboard.press('ControlOrMeta+o')
            page.wait_for_timeout(300)  # fixed-wait: checks that the key sends nothing, which no event marks
            assert neovim.edits == 0, neovim.edits
            assert page.evaluate(EDITOR)
            page.keyboard.press('Escape')
            page.keyboard.press('Escape')
            results['no_link_sends_nothing'] = True

            # The caret inside the web address opens it in a new tab and leaves the editor open.
            open_editor(page, 2, len('see https://exa'))
            with context.expect_page() as opened:
                page.keyboard.press('ControlOrMeta+o')
            assert opened.value.url == 'https://example.com/page', opened.value.url
            opened.value.close()
            assert neovim.edits == 0, neovim.edits
            assert page.evaluate(EDITOR)
            page.keyboard.press('Escape')
            page.keyboard.press('Escape')
            results['web_address_opens_a_tab'] = True

            # Mod+Shift+O saves the typed text, shows the nearest page in the right sidebar and
            # opens the editor again at the same caret.
            go = line_of(neovim.text, 'go')
            open_editor(page, go)
            # The label `Apple` would lead a lookup by name to Apple; the link's place leads to Pear.
            page.keyboard.type(' [Apple]([[Pear]]) and [[Apple]]')
            caret = len('go [Apple]([[Pe')
            page.evaluate(f'() => document.activeElement.setSelectionRange({caret}, {caret})')
            page.keyboard.press('ControlOrMeta+Shift+o')
            wait_edits(page, neovim, 1)
            assert '- go [Apple]([[Pear]]) and [[Apple]]\n' in neovim.text, neovim.text
            page.wait_for_function('() => [...document.querySelectorAll(".lsg-right-sidebar")]'
                                   '.some(side => side.textContent.includes("a pear in the sidebar"))')
            page.wait_for_function(EDITOR + f' && document.activeElement.selectionStart === {caret}')
            assert '/Outline/' in page.url, page.url
            assert not [visit for visit in visits if 'line' not in visit], visits
            page.keyboard.press('Escape')
            page.keyboard.press('Escape')
            results['sidebar_keeps_editing'] = True

            # A block reference goes to its block, on the same page.
            open_editor(page, line_of(neovim.text, 'ref'), len('ref ((67'))
            page.keyboard.press('ControlOrMeta+o')
            page.wait_for_function(f'() => location.hash === "#block-{UUID}"')
            assert neovim.edits == 1, neovim.edits
            results['block_reference_goes_to_block'] = True

            # Mod+O on a tag saves the block, tells the view about the visit and loads the page.
            # The caret after `and` is nearer `#Apple` than the web address.
            open_editor(page, 2, len('see https://example.com/page and'))
            page.keyboard.type(' red')
            caret = len('see https://example.com/page and red')
            page.evaluate(f'() => document.activeElement.setSelectionRange({caret}, {caret})')
            with page.expect_navigation():
                page.keyboard.press('ControlOrMeta+o')
            assert '- see https://example.com/page and red #Apple\n' in neovim.text, neovim.text
            assert neovim.edits == 2, neovim.edits
            page.wait_for_selector('text=an apple')
            assert [visit.get('route', '').lower() for visit in visits if 'line' not in visit] == [
                page.evaluate('location.pathname').lower()], visits
            results['tag_saves_then_opens'] = True

            assert not errors, errors
            assert (garden / 'pages' / 'Outline.md').read_text() == TEXT, 'the file stays unsaved'
            browser.close()
        finally:
            neovim.stop()
    print(json.dumps(results))


if __name__ == '__main__':
    main()
